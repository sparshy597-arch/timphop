//! Creating and destroying the bar, its copies on other displays, and the
//! settings that turn its parts on and off.

use anyhow::Result;
use timphop_shell::{
    appbar::AppBar,
    status::{self, AudioWatch, Network, NetworkWatch, Privacy, TaskbarButtons},
    system,
    watch::RegistryWatch,
};
use std::{
    sync::atomic::Ordering,
    time::{Duration, Instant},
};
use windows::{
    Foundation::TimeSpan,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        System::{LibraryLoader::GetModuleHandleW, WinRT::Composition::ICompositorDesktopInterop},
        UI::{
            Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent},
            WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, GetCursorPos, IDC_ARROW, LoadCursorW,
                RegisterClassW, UnhookWindowsHookEx, WNDCLASSW, WS_EX_NOACTIVATE,
                WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
            },
        },
    },
    core::{Interface, h, w},
};
use windows_numerics::Vector3;

/// How see-through the bar of a display not in use is (`set_dimmed`).
const DIMMED_OPACITY: f32 = 0.55;
/// How long the bar takes to dim or brighten.
const DIM_MS: i64 = 150;

use crate::{
    accessories, bluetooth, edge_watch, gfx::Gfx, media, tray, usage::Monitor as UsageMonitor,
};

use super::{
    ACCESSORIES_CHANGED, APPBAR_CALLBACK, AUDIO_CHANGED, AUDIO_TICK_PENDING, BLUETOOTH_CHANGED,
    HEIGHT, Island, Look, MEDIA_CHANGED, MenuBar, MenuBarWidgets, Mirror, REGISTRY_CHANGED,
    STATUS_CHANGED, Span, Status, TRAY_CHANGED, TRAY_REGISTRY_CHANGED, USAGE_CHANGED, keyboard,
    window::{ISLAND_HOOK_WINDOW, bar_proc, mirror_proc, set_hit_zones},
};

impl MenuBar {
    pub fn create(
        gfx: &Gfx,
        usage_enabled: bool,
        media_enabled: bool,
        auto_hide: bool,
        widgets: MenuBarWidgets,
    ) -> Result<Self> {
        Self::new(gfx, usage_enabled, media_enabled, auto_hide, widgets, None)
    }

    /// A copy of the bar for `display`: its own window and reserved strip,
    /// drawn from the primary bar (see `follow`), with no watchers.
    pub(super) fn create_mirror(
        gfx: &Gfx,
        display: RECT,
        auto_hide: bool,
        widgets: MenuBarWidgets,
    ) -> Result<Self> {
        let mirror = Mirror {
            display,
            source: None,
        };
        Self::new(gfx, false, false, auto_hide, widgets, Some(mirror))
    }

    pub(super) fn new(
        gfx: &Gfx,
        usage_enabled: bool,
        _media_enabled: bool,
        auto_hide: bool,
        widgets: MenuBarWidgets,
        mirror: Option<Mirror>,
    ) -> Result<Self> {
        let media_enabled = false;
        let primary = mirror.is_none();
        let (class, procedure) = if primary {
            (
                w!("TimphopMenuBar"),
                bar_proc as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
            )
        } else {
            (
                w!("TimphopMenuBarMirror"),
                mirror_proc as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
            )
        };
        // SAFETY: Standard class registration and window creation on the UI
        // thread; the window is destroyed in `Drop`.
        let hwnd = unsafe {
            let instance = GetModuleHandleW(None)?;
            // Registering an existing class fails harmlessly.
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: class,
                ..Default::default()
            });
            let hwnd = CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                w!("Muelle"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            // Without this, the system backdrop brush appears black.
            let _ = system::enable_host_backdrop(hwnd.0 as isize);
            hwnd
        };
        let target = unsafe {
            // SAFETY: `hwnd` is the live window created above.
            gfx.compositor
                .cast::<ICompositorDesktopInterop>()?
                .CreateDesktopWindowTarget(hwnd, true)?
        };
        // Our compositor owns the transition; do not combine it with DWM's
        // native show/hide effect, which can present a cached opaque frame.
        system::set_window_transitions(hwnd.0 as isize, false);
        let dimmer = gfx.compositor.CreateContainerVisual()?;
        let surface = gfx.compositor.CreateContainerVisual()?;
        dimmer.Children()?.InsertAtTop(&surface)?;
        target.SetRoot(&dimmer)?;
        let mut bar = Self {
            accessories: None,
            accessories_enabled: false,
            accessory_retry_at: Instant::now() + Duration::from_secs(60),
            monitor: None,
            monitor_reading: timphop_shell::monitor::Reading::default(),
            monitor_widths: (0.0, [0.0; 2]),
            hwnd,
            _target: target,
            surface,
            dimmer,
            dimmed: false,
            appbar: AppBar::register(hwnd, APPBAR_CALLBACK),
            app_name: String::new(),
            window_source: 0,
            window_color: None,
            look: None,
            zones: Vec::new(),
            visible: true,
            auto_hide,
            hide_setting: auto_hide,
            smart: false,
            covered: false,
            revealed: false,
            hide_until: None,
            animation_epoch: 0,
            exit_animation: None,
            bounds: RECT::default(),
            status: Status {
                bluetooth_on: false,
                network: Network::Offline,
                volume: None,
                buttons: TaskbarButtons::default(),
                privacy: Privacy::default(),
                battery_percentage: false,
                clock_seconds: false,
            },
            widgets,
            clock_target: None,
            usage: usage_enabled.then(|| UsageMonitor::new(hwnd.0 as isize, USAGE_CHANGED)),
            usage_anchors: Vec::new(),
            cue: None,
            online: None,
            offline_since: None,
            track_gone_since: None,
            offline_told: false,
            media: media_enabled
                .then(|| media::Watch::start(hwnd, MEDIA_CHANGED))
                .flatten(),
            media_enabled,
            local_music_enabled: false,
            local_music_folder: None,
            library_open: false,
            library_search: timphop_search::textfield::TextField::default(),
            library_typing: timphop_search::input::Typing::default(),
            library_search_focused: false,
            library_search_hit: None,
            library_search_drag: false,
            suppress_search_release: false,
            last_search_click: None,
            library_selected: None,
            library_scroll: 0.0,
            library_viewport: None,
            library_drag: None,
            suppress_library_release: false,
            library_list_hit: None,
            library_covers: (0, std::array::from_fn(|_| None)),
            music_bars: Vec::new(),
            music_meter: None,
            cover: None,
            popup_cover: None,
            volume_drag: None,
            seek_gesture: None,
            suppress_seek_release: false,
            pending_volume: None,
            volume_target: None,
            volume_controls: None,
            progress_controls: None,
