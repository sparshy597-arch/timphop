//! Win32 callbacks and popup/OLE entry points forwarding into the UI state.

use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use timphop_shell::{launcher, power, taskbar, tracker};
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
    System::Ole::DROPEFFECT,
    UI::{
        Accessibility::HWINEVENTHOOK,
        Input::KeyboardAndMouse::GetCapture,
        WindowsAndMessaging::{
            DefWindowProcW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_CREATE, EVENT_OBJECT_LOCATIONCHANGE,
            EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND, HMENU,
            KillTimer, MA_ACTIVATE, MA_NOACTIVATE, OBJID_WINDOW, PostMessageW, PostQuitMessage,
            SPI_SETDESKWALLPAPER, SetTimer, WM_CAPTURECHANGED, WM_DESTROY, WM_DISPLAYCHANGE,
            WM_DPICHANGED, WM_DWMCOLORIZATIONCOLORCHANGED, WM_INITMENUPOPUP, WM_LBUTTONDOWN,
            WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE,
            WM_RBUTTONUP, WM_SETTINGCHANGE, WM_THEMECHANGED, WM_TIMER, WM_WTSSESSION_CHANGE,
            WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
        },
    },
};

use crate::menubar::{MenuBar, StatusMenu};
use crate::{edge_watch, folder_menu, multi_window_view::MultiWindowAction};

use super::{
    APP_BADGES_CHANGED, APPBAR_CALLBACK, ASSETS_DELAY_MS, ASSETS_READY, ASSETS_TIMER, App,
    BIN_CHANGED, BIN_DELAY_MS, BIN_STATE, BIN_TIMER, BREAK_TIMER, CONFIG_CHANGED, DOCK_MOVED,
    DRAG_CANCELLED, DRAG_TIMER, DROP_RUN, EDGE_TIMER, FULLSCREEN_TIMER, HEALTH_CHECK, HIDE_TIMER,
    HSHELL_FLASH, HSHELL_LANGUAGE, HSHELL_REDRAW, HSHELL_RUDEAPPACTIVATED, HSHELL_WINDOWACTIVATED,
    HSHELL_WINDOWCREATED, HSHELL_WINDOWDESTROYED, LAST_FRONT, LEAVE_TIMER, MASCOT_TIMER,
    MENU_BAR_START, Outside, PBT_APMPOWERSTATUSCHANGE, PBT_APMRESUMEAUTOMATIC,
    PBT_POWERSETTINGCHANGE, PINS_CHANGED, PINS_DELAY_MS, PINS_TIMER, PREVIEW_TIMER,
    REFRESH_DELAY_MS, REFRESH_TIMER, SHELL_HOOK, SPI_SETWORKAREA, SPRING_TIMER, SWITCHER_TIMER,
    SYNC_DELAY_MS, SYNC_TIMER, TASKBAR_CREATED, TASKBAR_DELAY_MS, TASKBAR_PREFS_CHANGED,
    TASKBAR_TAKEN, TASKBAR_TIMER, TRIM_TIMER, UPDATE_TIMER, WELCOME_TIMER, WM_MOUSELEAVE,
    WM_POWERBROADCAST, app_busy,
    feedback::query_bin_in_background,
    lifecycle::{is_tracked, main_window},
    with_app, with_app_then,
};

const BACKDROP_REFRESH: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 11;
static BACKDROP_PENDING: AtomicBool = AtomicBool::new(false);
/// The displays or a dock window's scale changed since the dock was last
/// rebuilt. Windows then moves and rescales the dock's windows itself, and
/// until the dock is rebuilt it shows its old content at the wrong scale (a
/// smaller dock off centre on a laptop at 125 % after a monitor at 100 %),
/// even when its display and scale end up as before. Set without the app
/// state: Windows also sends these while the dock is moving its windows.
static DISPLAYS_CHANGED: AtomicBool = AtomicBool::new(false);
/// A DWM/theme/session/resume event arrived that may require recreating the
/// Dock's host-backdrop composition surface once the coalesced refresh runs.
static BACKDROP_HOST_REBUILD: AtomicBool = AtomicBool::new(false);

fn queue_backdrop_refresh(hwnd: HWND) {
    if hwnd.0.is_null() || BACKDROP_PENDING.swap(true, Ordering::Relaxed) {
        return;
    }
    // SAFETY: Only a payload-free notification is queued, never a synchronous
    // call into another app. Both dock HWNDs coalesce onto the main UI window.
    if unsafe { PostMessageW(Some(hwnd), BACKDROP_REFRESH, WPARAM(0), LPARAM(0)) }.is_err() {
        BACKDROP_PENDING.store(false, Ordering::Relaxed);
    }
}

pub(super) unsafe extern "system" fn on_win_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    if object != OBJID_WINDOW.0 {
        return;
    }
    if event == EVENT_SYSTEM_MINIMIZESTART {
        with_app("minimizar", |app| app.on_minimize_start(hwnd.0 as isize));
    } else if event == EVENT_SYSTEM_MINIMIZEEND {
        // Restored from outside the dock (Alt+Tab, the app itself): no shell
        // hook reports it, and a window the dock still thought minimized kept
        // its thumbnail and skipped the genie on its next minimize.
        with_app("restaurar", App::sync);
    } else if event == EVENT_SYSTEM_FOREGROUND {
        launcher::follow_panel(hwnd);
        launcher::hidden_icons_lost_focus();
        if tracker::is_task_switcher(hwnd) {
            with_app("Alt+Tab", App::task_switcher_opened);
        } else if taskbar::is_hidden(hwnd)
            && !launcher::opening_hidden_icons()
            && !launcher::hidden_icons_open()
        {
            with_app("barra de tareas oculta", App::leave_hidden_taskbar);
        } else if !tracker::is_switch_transient(hwnd) {
            LAST_FRONT.store(hwnd.0 as isize, Ordering::Relaxed);
            with_app("ventana activa", App::on_foreground_changed);
        }
    } else if event == EVENT_OBJECT_LOCATIONCHANGE {
        if child == 0 {
            launcher::follow_hidden_icons(hwnd);
            launcher::follow_panel(hwnd);
            launcher::hide_hidden_icons_tooltip(hwnd);
            taskbar::hide_ghost_popup(hwnd);
            if app_busy() {
                // Delivered during one of the app's own calls: keep the move
                // for the timer's flush rather than drop it.
                super::display_apps::defer_display_app(hwnd.0 as isize);
                // SAFETY: A timer on our own window.
                unsafe { SetTimer(Some(main_window()), FULLSCREEN_TIMER, SYNC_DELAY_MS, None) };
            } else {
                with_app("pantalla de una app", |app| {
                    if app.queue_display_app(hwnd.0 as isize) {
                        unsafe {
                            SetTimer(Some(main_window()), FULLSCREEN_TIMER, SYNC_DELAY_MS, None);
                        }
                    }
                    Ok(())
                });
            }
        }
        // Only the foreground top-level window matters. Ignore child controls,
        // carets and background animations, and coalesce resize bursts using
        // the existing full-screen timer, without enumerating apps or polling.
        if child == 0 && hwnd.0 as isize == tracker::foreground_window() {
            unsafe { SetTimer(Some(main_window()), FULLSCREEN_TIMER, SYNC_DELAY_MS, None) };
        }
    } else if event == EVENT_OBJECT_CREATE || event == EVENT_OBJECT_SHOW {
        if child == 0 {
            launcher::follow_hidden_icons(hwnd);
            launcher::follow_panel(hwnd);
            launcher::hide_hidden_icons_tooltip(hwnd);
        }
    } else if event == EVENT_SYSTEM_MOVESIZEEND {
        if app_busy() {
            super::display_apps::defer_display_app(hwnd.0 as isize);
        } else {
            with_app("pantalla al terminar un movimiento", |app| {
                app.queue_display_app(hwnd.0 as isize);
                Ok(())
            });
        }
        // A window let go of after a drag, even one that did not move at the
        // end: the same re-check, which keeps its title bar out from under
        // the menu bar (issue #53). One event per drag.
        // SAFETY: A timer on our own window.
        unsafe { SetTimer(Some(main_window()), FULLSCREEN_TIMER, SYNC_DELAY_MS, None) };
    } else if event == EVENT_OBJECT_CLOAKED || event == EVENT_OBJECT_UNCLOAKED {
        // Shows the windows of the virtual desktop in front, as the Windows
        // taskbar does. A desktop switch cloaks many windows at once; the
        // timer turns the burst into one re-read.
        // SAFETY: A timer on our own window.
        unsafe {
            SetTimer(Some(main_window()), SYNC_TIMER, SYNC_DELAY_MS, None);
        }
    }
}

/// Like `with_app`, for callers that need a value back (OLE callbacks).
pub(super) fn with_app_value<T: Default>(
    what: &str,
    action: impl FnOnce(&mut App) -> Result<T>,
) -> T {
    let mut value = T::default();
    with_app(what, |app| {
        value = action(app)?;
        Ok(())
    });
    value
}

pub fn menu_bar_clicked(x: f32, y: f32) {
    with_app_then("barra superior", |app| {
        let Some(window) = app.menubar.as_ref().map(|bar| bar.window().0 as isize) else {
            return Ok(None);
        };
        press_menu_bar(app, window, x, y)
    });
}

/// A click at `x`, `y` on the menu bar, or its copy on another display, whose
/// window is `window`.
fn press_menu_bar(app: &mut App, window: isize, x: f32, y: f32) -> Result<Option<Outside>> {
    // What is under the pointer on that bar.
    fn on<T>(
        app: &mut App,
        window: isize,
        find: impl FnOnce(&mut MenuBar) -> Option<T>,
    ) -> Option<T> {
        app.menubar
            .as_mut()
            .and_then(|bar| bar.bar_mut(window))
            .and_then(find)
    }
    if let Some(button) = on(app, window, |bar| bar.system_menu_button(x, y)) {
        return app.system_menu(button);
    }
    let gfx = app.gfx.clone();
    let Some(primary) = &mut app.menubar else {
        return Ok(None);
    };
    let outside = primary.with_bar(&gfx, window, |bar| {
        if let Some(anchor) = bar.input_switcher_anchor(x, y) {
            bar.dismiss_island(&gfx)?;
            return Ok(Some(Outside::InputMenu {
                gfx: gfx.clone(),
                anchor,
                look: crate::appearance::menu_bar(),
            }));
        }
        // The battery's power modes, as macOS's battery menu.
        if let Some((kind @ StatusMenu::Power, anchor)) = bar.status_menu_at(x, y)
            && super::status_menus::battery_has_menu()
        {
            bar.dismiss_island(&gfx)?;
            return Ok(Some(Outside::StatusMenu {
                gfx: gfx.clone(),
                anchor,
                look: crate::appearance::menu_bar(),
                kind,
            }));
        }
        bar.click(&gfx, x, y)?;
        Ok(None)
    })?;
    Ok(outside.flatten())
}

pub fn menu_bar_tray_changed(registry: bool) {
    with_app("iconos de bandeja", |app| {
        if let Some(bar) = &mut app.menubar {
            bar.tray_changed(&app.gfx, registry)?;
        }
        Ok(())
    });
}
pub fn menu_bar_tray_context(x: f32, y: f32) {
    with_app_then("menú de la barra superior", |app| {
        let Some(window) = app.menubar.as_ref().map(|bar| bar.window().0 as isize) else {
            return Ok(None);
        };
        context_menu_bar(app, window, x, y)
    });
}

/// A right click at `x`, `y` on the menu bar, or its copy on another display
/// whose window is `window`: the island's menu over the player or AI usage,
/// the icon's own menu over a tray icon.
fn context_menu_bar(app: &mut App, window: isize, x: f32, y: f32) -> Result<Option<Outside>> {
    let gfx = app.gfx.clone();
    let Some(primary) = &mut app.menubar else {
        return Ok(None);
    };
    let outside = primary.with_bar(&gfx, window, |bar| {
        if let Some((section, anchor)) = bar.island_section_at(x, y) {
            bar.dismiss_island(&gfx)?;
            return Ok(Some(Outside::IslandMenu {
                gfx: gfx.clone(),
                anchor,
                look: crate::appearance::menu_bar(),
                section,
            }));
        }
        // The speaker's devices, and the battery's power modes.
        if let Some((kind, anchor)) = bar.status_menu_at(x, y)
            && (kind == StatusMenu::Sound || super::status_menus::battery_has_menu())
        {
            bar.dismiss_island(&gfx)?;
            return Ok(Some(Outside::StatusMenu {
                gfx: gfx.clone(),
                anchor,
                look: crate::appearance::menu_bar(),
                kind,
            }));
        }
        bar.tray_context(x, y);
        Ok(None)
    })?;
    Ok(outside.flatten())
}

/// The pointer or a timer on a copy of the menu bar on another display: the
/// same handling as the primary bar's. Returns whether a scroll was used.
pub fn menu_bar_mirror_event(hwnd: HWND, event: crate::menubar::MirrorEvent) -> bool {
    use crate::menubar::MirrorEvent;
    let mut used = false;
    with_app_then("barra superior en otra pantalla", |app| {
        let menu_open = app.menu_open;
        let gfx = app.gfx.clone();
        let Some(primary) = app.menubar.as_mut() else {
            return Ok(None);
        };
        // A click is handled as on the primary bar, once the gesture is over.
        let mut click = None;
        let mut context = None;
        primary.with_bar(&gfx, hwnd.0 as isize, |bar| {
            match event {
                MirrorEvent::Context(x, y) => context = Some((x, y)),
                MirrorEvent::Press(x, y) => {
                    if !bar.press_progress(&gfx, x, y)?
                        && !bar.press_library_search(&gfx, x, y)?
                        && !bar.press_library_scroll(&gfx, x, y)?
                    {
                        bar.press_volume(&gfx, x, y)?;
                    }
                }
                MirrorEvent::Release(x, y) => {
                    let seek = bar.release_progress(Some(x));
                    let search = bar.release_library_search(&gfx, Some(x))?;
                    let library = bar.release_library_scroll(&gfx, Some(y))?;
                    let volume = bar.release_volume(Some((x, y)))?;
                    if seek {
                        bar.progress_tick(&gfx)?;
                    }
                    if !seek && !search && !library && !volume {
                        click = Some((x, y));
                    }
                }
                MirrorEvent::CaptureLost => {
