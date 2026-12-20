use super::Placement;
use crate::{
    appearance::Look,
    gfx::{Gfx, Ink, LabelBrush, WeatherGlyph},
};
use anyhow::Result;
use std::sync::OnceLock;
use windows::{
    UI::{
        Color,
        Composition::{CompositionSurfaceBrush, ContainerVisual, Desktop::DesktopWindowTarget},
    },
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{
            Dwm::{
                DWMNCRP_DISABLED, DWMWA_NCRENDERING_POLICY, DWMWA_WINDOW_CORNER_PREFERENCE,
                DWMWCP_DONOTROUND, DwmSetWindowAttribute,
            },
            Gdi::PtInRect,
        },
        System::{LibraryLoader::GetModuleHandleW, WinRT::Composition::ICompositorDesktopInterop},
        UI::{
            Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
            Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetCursorPos,
                GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, HWND_TOPMOST, IDC_ARROW,
                LoadCursorW, MA_NOACTIVATE, RegisterClassW, SM_CXDRAG, SM_CYDRAG,
                SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetCursor,
                SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, WM_CAPTURECHANGED,
                WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_RBUTTONDOWN,
                WM_RBUTTONUP, WM_SETCURSOR, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
                WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
            },
        },
    },
    core::{HSTRING, Interface, w},
};
use windows_numerics::{Vector2, Vector3};
const WM_MOUSELEAVE: u32 = 0x02A3; // Not exported by this Windows metadata version.

#[derive(Clone, Copy, PartialEq)]
pub struct Key {
    pub placement: Placement,
    pub screen: RECT,
    pub look: Look,
    pub scale: f32,
    pub revision: u64,
    pub language: timphop_config::Language,
    pub temperature_unit: timphop_config::WeatherTemperatureUnit,
}

impl Key {
    pub fn visible_bounds(self) -> Option<RECT> {
        let r = self.placement.bounds;
        let visible = RECT {
            left: r.left.max(self.screen.left),
            top: r.top.max(self.screen.top),
            right: r.right.min(self.screen.right),
            bottom: r.bottom.min(self.screen.bottom),
        };
        (visible.left < visible.right && visible.top < visible.bottom).then_some(visible)
    }
    pub fn same_surface(self, other: Self) -> bool {
        let a = self.placement.bounds;
        let b = other.placement.bounds;
        a.right - a.left == b.right - b.left
            && a.bottom - a.top == b.bottom - b.top
            && self.placement.compact == other.placement.compact
            && self.look == other.look
            && self.scale == other.scale
            && self.revision == other.revision
            && self.language == other.language
            && self.temperature_unit == other.temperature_unit
    }
}

pub struct Model {
    pub degrees: String,
    pub title: String,
    pub subtitle: String,
    pub glyph: WeatherGlyph,
}

/// What a card shows: the weather, or the clock (`super::clock::Face`).
pub trait Face {
    /// Draws into `root`, `width` by `height` pixels, already rounded.
    fn paint(&self, gfx: &Gfx, key: Key, root: &ContainerVisual, size: Vector2) -> Result<()>;
    /// What a screen reader reads for the card.
    fn caption(&self, key: Key) -> String;
}

impl Face for Model {
    fn paint(&self, gfx: &Gfx, key: Key, root: &ContainerVisual, size: Vector2) -> Result<()> {
        paint_weather(gfx, key, self, root, size.X, size.Y)
    }
    fn caption(&self, key: Key) -> String {
        format!(
            "{}{} · {} · {}",
            self.degrees.trim_end_matches('°'),
            if self.degrees == "—" {
                ""
            } else {
                key.temperature_unit.symbol()
            },
            self.title,
            self.subtitle
        )
    }
}

pub struct Card {
    hwnd: HWND,
    target: DesktopWindowTarget,
    pub key: Key,
}

impl Card {
    pub fn new(gfx: &Gfx, key: Key, model: &dyn Face) -> Result<Self> {
        let root = surface(gfx, key, model)?;
        let visible = key
            .visible_bounds()
            .ok_or_else(|| anyhow::anyhow!("weather outside monitor"))?;
        let hwnd = create(visible)?;
        let target = unsafe {
            gfx.compositor
                .cast::<ICompositorDesktopInterop>()?
                .CreateDesktopWindowTarget(hwnd, true)
        };
        let target = match target {
            Ok(target) => target,
            Err(error) => {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
                return Err(error.into());
            }
        };
        let view = Self { hwnd, target, key };
        view.target.SetRoot(&root)?;
        view.crop(key)?;
        view.caption(key, model)?;
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        view.raise();
        Ok(view)
    }

    pub fn update(&mut self, gfx: &Gfx, key: Key, model: &dyn Face) -> Result<()> {
        if !self.key.same_surface(key) {
            let previous = self.target.Root()?.cast()?;
            self.target.SetRoot(&surface(gfx, key, model)?)?;
            super::close_tree(&previous);
            self.crop(key)?;
        }
        if self.key.revision != key.revision
            || self.key.language != key.language
            || self.key.temperature_unit != key.temperature_unit
        {
            self.caption(key, model)?;
        }
        self.reposition(key)
    }

    /// Only translate the retained window during the Dock's existing animation.
    pub fn reposition(&mut self, key: Key) -> Result<()> {
        if self.key.placement != key.placement || self.key.screen != key.screen {
            let r = key
                .visible_bounds()
                .ok_or_else(|| anyhow::anyhow!("weather outside monitor"))?;
            // Crop the actual HWND too: no transparent input area or pixels
            // may slide onto a different monitor across this screen's edge.
            self.crop(key)?;
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOACTIVATE,
                )?;
            }
        }
        self.key = key;
        Ok(())
    }
    fn crop(&self, key: Key) -> Result<()> {
        let visible = key
            .visible_bounds()
            .ok_or_else(|| anyhow::anyhow!("weather outside monitor"))?;
        let full = key.placement.bounds;
        self.target.Root()?.SetOffset(Vector3::new(
            (full.left - visible.left) as f32,
            (full.top - visible.top) as f32,
            0.0,
        ))?;
        Ok(())
    }
    fn caption(&self, key: Key, model: &dyn Face) -> Result<()> {
        unsafe {
            SetWindowTextW(self.hwnd, &HSTRING::from(model.caption(key)))?;
        }
        Ok(())
    }
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
    pub fn track_after_menu(&self, inside: bool) -> bool {
        // A modal menu held capture. Re-arm leave tracking once after it closes,
        // so a stationary pointer does not either hide or pin the Dock forever.
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            if inside {
                let mut tracking = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: self.hwnd,
                    dwHoverTime: 0,
                };
                if TrackMouseEvent(&mut tracking).is_ok() {
                    SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 1);
                    return true;
                }
            }
        }
        false
    }
    pub fn raise(&self) {
        // The Dock's larger invisible magnification window must not sit over
        // this card's input. Only called with existing Dock placement work.
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
            );
        }
    }
    pub fn refresh_backdrops(&self, gfx: &Gfx) -> Result<()> {
        if let Ok(root) = self.target.Root() {
            gfx.refresh_window_backdrops(self.hwnd, &root.cast()?)?;
        }
        Ok(())
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        let previous = self
            .target
            .Root()
            .and_then(|v| v.cast::<ContainerVisual>())
            .ok();
        let _ = self
            .target
            .SetRoot(None::<&windows::UI::Composition::Visual>);
        let _ = self.target.Close();
        if let Some(root) = previous {
            super::close_tree(&root);
        }
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

pub(super) fn add(
    gfx: &Gfx,
    root: &ContainerVisual,
    brush: &CompositionSurfaceBrush,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Result<()> {
    let sprite = gfx.compositor.CreateSpriteVisual()?;
    sprite.SetBrush(brush)?;
    sprite.SetSize(Vector2::new(w, h))?;
    sprite.SetOffset(Vector3::new(x, y, 0.0))?;
    root.Children()?.InsertAtTop(&sprite)?;
    Ok(())
}
pub(crate) fn label(
    gfx: &Gfx,
    root: &ContainerVisual,
    brush: LabelBrush,
    x: f32,
    y: f32,
    opacity: f32,
) -> Result<()> {
    let sprite = gfx.compositor.CreateSpriteVisual()?;
    sprite.SetBrush(&brush.brush)?;
    sprite.SetSize(Vector2::new(brush.width, brush.height))?;
    sprite.SetOffset(Vector3::new(x, y, 0.0))?;
    sprite.SetOpacity(opacity)?;
    root.Children()?.InsertAtTop(&sprite)?;
    Ok(())
}

fn surface(gfx: &Gfx, key: Key, model: &dyn Face) -> Result<ContainerVisual> {
    let r = key.placement.bounds;
    let (width, height) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
    let root = gfx.compositor.CreateContainerVisual()?;
    root.SetSize(Vector2::new(width, height))?;
    let radius = (height.min(width) * 0.28).min(18.0 * key.scale);
    let round = gfx.compositor.CreateRoundedRectangleGeometry()?;
    round.SetSize(Vector2::new(width, height))?;
    round.SetCornerRadius(Vector2::new(radius, radius))?;
    root.SetClip(&gfx.compositor.CreateGeometricClipWithGeometry(&round)?)?;
    model.paint(gfx, key, &root, Vector2::new(width, height))?;
    Ok(root)
}

fn paint_weather(
    gfx: &Gfx,
    key: Key,
    model: &Model,
    root: &ContainerVisual,
    width: f32,
    height: f32,
) -> Result<()> {
    // A deliberate opaque blue weather tile inside the Dock's chosen glass:
    // one static gradient, no extra backdrop, capture, shaders or animation.
    let tint = gfx.compositor.CreateLinearGradientBrush()?;
    tint.SetStartPoint(Vector2::new(0.0, 0.0))?;
    tint.SetEndPoint(Vector2::new(1.0, 1.0))?;
    let night = matches!(model.glyph, WeatherGlyph::Moon | WeatherGlyph::NightCloud);
    let colors = if night {
        [(0.0, (54, 105, 174)), (1.0, (28, 53, 112))]
    } else {
        [(0.0, (81, 174, 233)), (1.0, (39, 112, 211))]
    };
    for (at, (red, green, blue)) in colors {
        tint.ColorStops()?
            .Append(&gfx.compositor.CreateColorGradientStopWithOffsetAndColor(
                at,
                Color {
                    A: 255,
                    R: red,
                    G: green,
                    B: blue,
                },
            )?)?;
    }
    let sky = gfx.compositor.CreateSpriteVisual()?;
    sky.SetSize(Vector2::new(width, height))?;
    sky.SetBrush(&tint)?;
    root.Children()?.InsertAtTop(&sky)?;
    if key.placement.compact && height > width {
        // A side Dock remains narrow: upright degrees above an illustration,
        // rather than rotated text or an external floating weather window.
        let u = width / 48.0;
        let degrees = gfx.text_brush_fitted(
            &model.degrees,
            u,
            24.0,
            false,
            Ink::Light,
            (width - 8.0 * u).max(1.0),
        )?;
        let x = ((width - degrees.width) / 2.0).max(0.0);
        label(gfx, root, degrees, x, 6.0 * u, 1.0)?;
        let side = width * 1.1;
        let icon = gfx.weather_icon(model.glyph, side / 40.0)?;
        add(
            gfx,
            root,
            &icon,
            (width - side) / 2.0,
            (height - side - 3.0 * u).max(0.0),
            side,
            side,
        )?;
    } else {
        let u = height / 48.0;
        let degrees_x = (width - 104.0 * u).max(10.0 * u);
        // Compact along the bottom (#198): the same degrees and sky, without
        // the place and the conditions before them.
        if !key.placement.compact {
            let text_width = (degrees_x - 18.0 * u).max(1.0);
            label(
                gfx,
                root,
                gfx.text_brush_fitted(&model.title, u, 11.5, true, Ink::Light, text_width)?,
                12.0 * u,
                7.0 * u,
                1.0,
            )?;
            label(
                gfx,
                root,
                gfx.text_brush_fitted(&model.subtitle, u, 10.5, false, Ink::Light, text_width)?,
                12.0 * u,
                27.0 * u,
                0.82,
            )?;
        }
        let font = match model.degrees.chars().count() {
            5.. => 23.0,
            4 => 29.0,
            _ => 36.0,
        };
        let degrees =
            gfx.text_brush_fitted(&model.degrees, u, font, false, Ink::Light, 63.0 * u)?;
        let y = ((height - degrees.height) / 2.0).max(0.0);
        label(gfx, root, degrees, degrees_x, y, 1.0)?;
        // Art can bleed into the rounded right edge, as in the reference.
        // It is clipped by the tile, never by the neighboring app's bounds.
        let side = height * 1.22;
        let icon = gfx.weather_icon(model.glyph, side / 40.0)?;
        add(
            gfx,
            root,
            &icon,
            width - side * 0.82,
            (height - side) * 0.5,
            side,
            side,
        )?;
    }
    Ok(())
}

fn create(r: RECT) -> Result<HWND> {
    static CLASS: OnceLock<()> = OnceLock::new();
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = w!("MuelleWeather");
        CLASS.get_or_init(|| {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance.into(),
                lpszClassName: class,
                ..Default::default()
            });
        });
        let hwnd = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class,
            w!("Weather"),
            WS_POPUP,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        crate::menu::apply_popup_frame(hwnd);
        // No frame from Windows: the tile rounds itself (see `surface`).
        // Rounded by Windows, the window also casts a shadow, which shows
        // through a translucent tile as a dark rim along its edge.
        let square = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const square).cast(),
            size_of_val(&square) as u32,
        );
        let disabled = DWMNCRP_DISABLED;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY,
            (&raw const disabled).cast(),
            size_of_val(&disabled) as u32,
        );
        Ok(hwnd)
    }
}

/// What the card's window tells the app, as `crate::app::weather_signal`'s
/// event: the pointer left or entered it, it was clicked or right-clicked,
/// or it is being dragged along the Dock to another place among the cards.
pub mod event {
    pub const LEAVE: usize = 0;
    pub const ENTER: usize = 1;
    pub const CLICK: usize = 2;
    pub const MENU: usize = 3;
    pub const DRAG_START: usize = 4;
    pub const DRAG_MOVE: usize = 5;
    pub const DROP: usize = 6;
    pub const DRAG_CANCEL: usize = 7;
}

// The window's flags (`GWLP_USERDATA`).
const TRACKING: isize = 1;
const LEFT_DOWN: isize = 2;
const RIGHT_DOWN: isize = 4;
const DRAGGING: isize = 8;

thread_local! {
    /// Where the left button went down on a card, until it is released.
    static PRESS: std::cell::Cell<POINT> = const { std::cell::Cell::new(POINT { x: 0, y: 0 }) };
}

fn cursor() -> POINT {
    let mut point = POINT::default();
    // SAFETY: Writes only the local point.
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    point
}

/// Whether the pointer moved far enough from the press to start a drag, by
/// the system's own drag threshold.
fn moved_to_drag(from: POINT, to: POINT) -> bool {
    // SAFETY: Plain metric queries.
    let (dx, dy) = unsafe { (GetSystemMetrics(SM_CXDRAG), GetSystemMetrics(SM_CYDRAG)) };
    (to.x - from.x).abs() > dx.max(1) || (to.y - from.y).abs() > dy.max(1)
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let flags = || unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    let set = |value: isize| unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, value);
    };
    let signal = |event: usize| crate::app::weather_signal(hwnd, event);
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => {
            if flags() & TRACKING == 0 {
                let mut tracked = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: Tracks our own window.
                if unsafe { TrackMouseEvent(&mut tracked) }.is_ok() {
                    set(flags() | TRACKING);
                    signal(event::ENTER);
                }
            }
            let state = flags();