//! Hover-only window picker. DWM owns the live previews; the dock draws cards
//! and titles without capturing or retaining the contents of other windows.

mod peek;

use std::time::{Duration, Instant};

use anyhow::Result;
use timphop_core::frame::DockEdge;
use timphop_shell::{system::animations_enabled, tracker};
use windows::{
    UI::{
        Color,
        Composition::{
            CompositionSurfaceBrush, ContainerVisual, Desktop::DesktopWindowTarget, SpriteVisual,
        },
    },
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        System::{LibraryLoader::GetModuleHandleW, WinRT::Composition::ICompositorDesktopInterop},
        UI::{
            Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, HWND_TOPMOST,
                IDC_ARROW, KillTimer, LoadCursorW, MA_NOACTIVATE, RegisterClassW, SWP_NOACTIVATE,
                SWP_SHOWWINDOW, SetTimer, SetWindowPos, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONUP,
                WM_MOUSEACTIVATE, WM_MOUSEWHEEL, WM_RBUTTONUP, WM_TIMER, WNDCLASSW,
                WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
                WS_POPUP,
            },
        },
    },
    core::{Interface, w},
};
use windows_numerics::{Vector2, Vector3};

use crate::{
    app,
    gfx::{Gfx, Ink},
    scene::Theme,
    strings::text,
    thumbnails::Thumbnails,
};

const TIMER: usize = 1;
const PADDING: f32 = 6.0;
const GAP: f32 = 6.0;
const CARD_WIDTH: f32 = 216.0;
const CARD_HEIGHT: f32 = 152.0;
const HEADER: f32 = 24.0;
const CAPTION_HEIGHT: f32 = 30.0;
const CAPTION_INSET: f32 = 8.0;
const PREVIEW_INSET: f32 = 4.0;
const CLOSE_BUTTON_GAP: f32 = 4.0;
const OPEN_SECONDS: f32 = 0.2;
const LEAVE_DELAY: Duration = Duration::from_millis(400);

/// Pure layout shared by rendering and hit testing, including negative-origin
/// monitors. Overflow is paged instead of shrinking previews to unreadable sizes.
struct MultiWindowLayout {
    screen: RECT,
    bounds: RECT,
    cards: Vec<RECT>,
    per_page: usize,
    /// The screen edge the dock is on: the view opens away from it.
    edge: DockEdge,
}

impl MultiWindowLayout {
    fn new(screen: RECT, anchor: RECT, edge: DockEdge, scale: f32, count: usize) -> Self {
        let gap = (10.0 * scale) as i32;
        // On a side dock the row of previews sits beside the icon, in the
        // width left between the dock and the far side of the screen.
        let room = match edge {
            DockEdge::Bottom => screen.right - screen.left,
            DockEdge::Left => screen.right - anchor.right - gap,
            DockEdge::Right => anchor.left - gap - screen.left,
        };
        let available = (room as f32 - 32.0 * scale).max(1.0);
        let per_page = (((available - 2.0 * PADDING * scale + GAP * scale)
            / ((CARD_WIDTH + GAP) * scale)) as usize)
            .clamp(1, 5);
        let shown = count.min(per_page);
        let header = if count > per_page { HEADER } else { 0.0 };
        let card_width = (CARD_WIDTH * scale).min((available - 2.0 * PADDING * scale).max(1.0));
        let width = (2.0 * PADDING * scale
            + shown as f32 * card_width
            + shown.saturating_sub(1) as f32 * GAP * scale)
            .ceil() as i32;
        let height = ((2.0 * PADDING + header + CARD_HEIGHT) * scale).ceil() as i32;
        let middle_y = (anchor.top + (anchor.bottom - anchor.top) / 2) - height / 2;
        let beside_top = middle_y.clamp(screen.top, (screen.bottom - height).max(screen.top));
        let (left, top) = match edge {
            DockEdge::Bottom => (
                ((anchor.left + (anchor.right - anchor.left) / 2) - width / 2)
                    .clamp(screen.left, (screen.right - width).max(screen.left)),
                (anchor.top - height - gap).max(screen.top),
            ),
            DockEdge::Left => ((anchor.right + gap).min(screen.right - width), beside_top),
            DockEdge::Right => ((anchor.left - gap - width).max(screen.left), beside_top),
        };
        let cards = (0..shown)
            .map(|index| {
                let x = PADDING * scale + index as f32 * (card_width + GAP * scale);
                let y = (PADDING + header) * scale;
                RECT {
                    left: x.round() as i32,
                    top: y.round() as i32,
                    right: (x + card_width).round() as i32,
                    bottom: (y + CARD_HEIGHT * scale).round() as i32,
                }
            })
            .collect();
        Self {
            screen,
            bounds: RECT {
                left,
                top,
                right: left + width,
                bottom: top + height,
            },
            cards,
            per_page,
            edge,
        }
    }

    fn hit(&self, point: POINT) -> Option<usize> {
        self.cards.iter().position(|rect| contains(*rect, point))
    }

    fn hit_close(&self, point: POINT, scale: f32) -> Option<usize> {
        self.cards.iter().position(|rect| {
            let card_rect = timphop_core::layout::Rect {
                x: rect.left as f32,
                y: rect.top as f32,
                width: (rect.right - rect.left) as f32,
                height: (rect.bottom - rect.top) as f32,
            };
            let bounds = timphop_core::preview::close_button_bounds(card_rect, scale);
            timphop_core::preview::contains(
                bounds.hit,
                timphop_core::preview::Point {
                    x: point.x as f32,
                    y: point.y as f32,
                },
            )
        })
    }

    fn keeps_open(&self, anchor: RECT, point: POINT) -> bool {
        if contains(self.bounds, point) || contains(anchor, point) {
            return true;
        }
        // Widen towards the whole picker: a diagonal path to an outer card
        // must stay connected, even when the picker is clamped to a screen edge.
        // The narrow end still belongs only to the source icon.
        match self.edge {
            DockEdge::Bottom => in_handoff(
                (point.x, point.y),
                (anchor.left, anchor.right),
                (self.bounds.left, self.bounds.right),
                (anchor.top, self.bounds.bottom),
            ),
            DockEdge::Left => in_handoff(
                (point.y, point.x),
                (anchor.top, anchor.bottom),
                (self.bounds.top, self.bounds.bottom),
                (anchor.right, self.bounds.left),
            ),
            DockEdge::Right => in_handoff(
                (point.y, point.x),
                (anchor.top, anchor.bottom),
                (self.bounds.top, self.bounds.bottom),
                (anchor.left, self.bounds.right),
            ),
        }
    }
}

fn in_handoff(
    point: (i32, i32),
    source: (i32, i32),
    picker: (i32, i32),
    faces: (i32, i32),
) -> bool {
    let distance = f64::from(faces.1) - f64::from(faces.0);
    if distance == 0.0 {
        return false;
    }
    let t = (f64::from(point.1) - f64::from(faces.0)) / distance;
    if !(0.0..=1.0).contains(&t) {
        return false;
    }
    let left = f64::from(source.0) + (f64::from(picker.0) - f64::from(source.0)) * t;
    let right = f64::from(source.1) + (f64::from(picker.1) - f64::from(source.1)) * t;
    f64::from(point.0) >= left && f64::from(point.0) < right
}

fn contains(rect: RECT, point: POINT) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

/// The thumbnail starts below the shared title/close-button row.
fn thumbnail_top_inset(scale: f32) -> f32 {
    let close = timphop_core::preview::close_button_bounds(
        timphop_core::layout::Rect {
            x: 0.0,
            y: 0.0,
            width: CARD_WIDTH,
            height: CARD_HEIGHT,
        },
        scale,
    );
    (CAPTION_HEIGHT * scale)
        .max(close.visual.y + close.visual.height + CLOSE_BUTTON_GAP * scale.max(0.5))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultiWindowAction {
    Activate(isize),
    Close(isize),
}

struct Card {
    root: ContainerVisual,
    highlight: SpriteVisual,
    close_btn: SpriteVisual,
    close_normal_brush: CompositionSurfaceBrush,
    close_hover_brush: CompositionSurfaceBrush,
}

pub struct MultiWindowView {
    pub app_id: String,
    hwnd: HWND,
    target: Option<DesktopWindowTarget>,
    thumbnails: Thumbnails,
    windows: Vec<isize>,
    layout: MultiWindowLayout,
    anchor: RECT,
    scale: f32,
    theme: Theme,
    page: usize,
    cards: Vec<Card>,
    opened: Instant,
    animated: bool,
    left_at: Option<Instant>,
    pressed: Option<usize>,
    close_hovered: Option<usize>,
    close_pressed: Option<usize>,
    mouse_was_down: bool,
    foreground: isize,
    peek_dwell: peek::Dwell,
    peek: Option<peek::Preview>,
    /// The card lit when the opened view was last drawn. Once open, only that
    /// changes what it shows, so a tick that finds it the same touches
    /// nothing: no composition batch and no DWM work while the view rests.
    drawn: Option<Option<usize>>,
}

/// Where the view opens: the app's icon and display, and the screen edge
/// the dock is on.
pub struct Anchor {
    pub icon: RECT,
    pub screen: RECT,
    pub edge: DockEdge,
}

impl MultiWindowView {
    pub fn refresh_backdrops(&self, gfx: &Gfx) -> Result<()> {
        if let Some(target) = &self.target {
            gfx.refresh_window_backdrops(self.hwnd, &target.Root()?.cast()?)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        gfx: &Gfx,
        app_id: String,
        windows: Vec<isize>,
        at: &Anchor,
        scale: f32,
        theme: Theme,
    ) -> Result<Self> {
        // SAFETY: Class and window belong to this UI thread. Once created,
        // `view` owns the HWND even if subsequent graphics setup fails.
        let hwnd = unsafe {
            let instance = GetModuleHandleW(None)?;
            let class = w!("MuelleMultiWindowView");
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(multi_window_view_proc),
                hInstance: instance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: class,
                ..Default::default()
            });
            CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                w!("Muelle window previews"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            )?
        };
        let mut view = Self {
            app_id,
            hwnd,
            target: None,
            thumbnails: Thumbnails::new(hwnd),
            layout: MultiWindowLayout::new(at.screen, at.icon, at.edge, scale, windows.len()),
            windows,
            anchor: at.icon,
            scale,
            theme,
            page: 0,
            cards: Vec::new(),
            opened: Instant::now(),
            drawn: None,
            animated: animations_enabled(),
            left_at: None,
            pressed: None,
            close_hovered: None,
            close_pressed: None,
            mouse_was_down: false,
            foreground: tracker::foreground_window(),
            peek_dwell: peek::Dwell::default(),
            peek: None,
        };
        // Match the dock's native backdrop setup. Unsupported Windows versions
        // fall back to an opaque tint.
        let _ = timphop_shell::system::enable_host_backdrop(hwnd.0 as isize);
        // SAFETY: This process owns the top-level destination window.
        view.target = Some(unsafe {
            gfx.compositor
                .cast::<ICompositorDesktopInterop>()?
                .CreateDesktopWindowTarget(hwnd, true)?
        });
        view.rebuild(gfx)?;
        let bounds = view.layout.bounds;
        // SAFETY: Show our window without stealing focus from the active app.
        unsafe {
            SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                bounds.left,
                bounds.top,
                bounds.right - bounds.left,
                bounds.bottom - bounds.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )?;
            SetTimer(Some(hwnd), TIMER, 16, None);
        }
        view.update()?;
        Ok(view)
    }

    pub fn matches(&self, windows: &[isize]) -> bool {
        self.windows.len() == windows.len()
            && self.windows.iter().all(|hwnd| windows.contains(hwnd))
    }

    fn local_cursor(&self) -> Result<POINT> {
        let mut point = POINT::default();
        // SAFETY: Valid output buffer for a read-only query.
        unsafe {
            GetCursorPos(&mut point)?;
        }
        point.x -= self.layout.bounds.left;
        point.y -= self.layout.bounds.top;
        Ok(point)
    }

    fn rebuild(&mut self, gfx: &Gfx) -> Result<()> {
        self.clear_peek();
        // A page or window-list change invalidates card indices. A release
        // after that change must not activate/close a different session.
        self.pressed = None;
        self.close_pressed = None;
        self.close_hovered = None;
        let c = &gfx.compositor;
        let root = c.CreateContainerVisual()?;
        let layers = root.Children()?;
        let width = (self.layout.bounds.right - self.layout.bounds.left) as f32;
        let height = (self.layout.bounds.bottom - self.layout.bounds.top) as f32;
        let panel = self.theme.panel(
            gfx,
            Vector2 {
                X: width,
                Y: height,
            },
            18.0 * self.scale,
            self.scale,
        )?;
        layers.InsertAtTop(&panel)?;
        let ink = if self.theme.light {
            Ink::Dark
        } else {
            Ink::Light
        };
        if self.windows.len() > self.layout.per_page {
            let heading = format!(
                "{}–{} / {}",
                self.page + 1,
                (self.page + self.layout.per_page).min(self.windows.len()),
                self.windows.len()
            );
            let label = gfx.text_brush(&heading, self.scale, true, ink)?;
            let header = c.CreateSpriteVisual()?;
            header.SetBrush(&label.brush)?;
            header.SetSize(Vector2 {
                X: label.width.min(width - 2.0 * PADDING * self.scale),
                Y: label.height,
            })?;
            header.SetOffset(Vector3 {
                X: PADDING * self.scale,
                Y: PADDING * self.scale,
                Z: 0.0,
            })?;
            layers.InsertAtTop(&header)?;
        }
        self.cards.clear();
        let shown =
            &self.windows[self.page..(self.page + self.layout.per_page).min(self.windows.len())];
        self.thumbnails.sync(shown);
        for (&hwnd, rect) in shown.iter().zip(&self.layout.cards) {
            let card = c.CreateContainerVisual()?;
            let size = Vector2 {
                X: (rect.right - rect.left) as f32,
                Y: (rect.bottom - rect.top) as f32,
            };
            card.SetSize(size)?;
            let shape = c.CreateRoundedRectangleGeometry()?;
            shape.SetSize(size)?;
            shape.SetCornerRadius(Vector2 {
                X: timphop_core::preview::PREVIEW_CARD_CORNER_RADIUS * self.scale,
                Y: timphop_core::preview::PREVIEW_CARD_CORNER_RADIUS * self.scale,
            })?;
            card.SetClip(&c.CreateGeometricClipWithGeometry(&shape)?)?;
            let background = c.CreateSpriteVisual()?;
            background.SetSize(size)?;
            background.SetBrush(&c.CreateColorBrushWithColor(if self.theme.light {
                Color {
                    A: 56,
                    R: 241,
                    G: 241,
                    B: 244,
                }
            } else {
                Color {
                    A: 40,
                    R: 38,
                    G: 38,
                    B: 43,
                }
            })?)?;
            card.Children()?.InsertAtTop(&background)?;
            let highlight = c.CreateSpriteVisual()?;
            highlight.SetSize(size)?;
            highlight.SetBrush(&c.CreateColorBrushWithColor(Color {
                A: 75,
                R: 80,
                G: 150,
                B: 255,
            })?)?;
            highlight.SetOpacity(0.0)?;
            card.Children()?.InsertAtTop(&highlight)?;
            let title = tracker::title(hwnd);
            let title = if title.is_empty() {
                text().new_window.replace('&', "")
            } else {
                title
            };
            let close_bounds = timphop_core::preview::close_button_bounds(
                timphop_core::layout::Rect {
                    x: 0.0,
                    y: 0.0,
                    width: size.X,
                    height: size.Y,
                },
                self.scale,
            );
            let label = gfx.text_brush_fitted(
                &title,
                self.scale,
                13.0,
                false,
                ink,
                (close_bounds.hit.x - (CAPTION_INSET + CLOSE_BUTTON_GAP) * self.scale).max(1.0),
            )?;
            let caption = c.CreateSpriteVisual()?;
            caption.SetBrush(&label.brush)?;
            caption.SetSize(Vector2 {
                X: label.width,
                Y: label.height,
            })?;
            caption.SetOffset(Vector3 {
                X: CAPTION_INSET * self.scale,
                Y: ((CAPTION_HEIGHT * self.scale - label.height) / 2.0).round(),
                Z: 0.0,
            })?;
            card.Children()?.InsertAtTop(&caption)?;

            let (close_btn, close_normal_brush, close_hover_brush) = {
                let card_rect = timphop_core::layout::Rect {
                    x: 0.0,
                    y: 0.0,
                    width: size.X,
                    height: size.Y,
                };
                let btn_bounds = timphop_core::preview::close_button_bounds(card_rect, self.scale);
                let btn_side = btn_bounds.visual.width as u32;
                let normal_brush = gfx.close_button_brush(btn_side, false, self.theme.light)?;
                let hover_brush = gfx.close_button_brush(btn_side, true, self.theme.light)?;

                let btn_visual = c.CreateSpriteVisual()?;
                btn_visual.SetBrush(&normal_brush)?;
                btn_visual.SetSize(Vector2 {
                    X: btn_bounds.visual.width,
                    Y: btn_bounds.visual.height,
                })?;
                btn_visual.SetOffset(Vector3 {
                    X: btn_bounds.visual.x,
                    Y: btn_bounds.visual.y,
                    Z: 0.0,
                })?;
                btn_visual.SetOpacity(0.0)?;
                card.Children()?.InsertAtTop(&btn_visual)?;

                (btn_visual, normal_brush, hover_brush)
            };

            layers.InsertAtTop(&card)?;
            self.cards.push(Card {
                root: card,
                highlight,
                close_btn,
                close_normal_brush,
                close_hover_brush,
            });
        }
        if let Some(target) = &self.target {
            target.SetRoot(&root)?;
        }
        self.opened = Instant::now();
        self.drawn = None;
        Ok(())
    }

    fn update(&mut self) -> Result<()> {
        self.update_at(self.local_cursor()?)
    }

    fn update_at(&mut self, cursor: POINT) -> Result<()> {
        let elapsed = self.opened.elapsed().as_secs_f32();
        let progress = if self.animated {
            (elapsed / OPEN_SECONDS).min(1.0)
        } else {
            1.0
        };
        let eased = 1.0 - (1.0 - progress).powi(3);
        let hovered = self.layout.hit(cursor);
        let close_hovered = self.layout.hit_close(cursor, self.scale);
        if progress >= 1.0 && self.drawn == Some(hovered) && self.close_hovered == close_hovered {
            return Ok(());
        }
        self.close_hovered = close_hovered;
        let center = (self.anchor.left + (self.anchor.right - self.anchor.left) / 2
            - self.layout.bounds.left) as f32;
        let travel = (1.0 - eased) * 36.0 * self.scale;
        for (index, (card, rect)) in self.cards.iter().zip(&self.layout.cards).enumerate() {
            let width = (rect.right - rect.left) as f32;
            // Above a bottom dock the cards fan out of the icon and rise; beside
            // a side dock they slide out of it.
            let (x, y) = match self.layout.edge {
                DockEdge::Bottom => {
                    let start_x = center - width / 2.0;
                    (
                        start_x + (rect.left as f32 - start_x) * eased,
                        rect.top as f32 + travel,
                    )
                }
                DockEdge::Left => (rect.left as f32 - travel, rect.top as f32),
                DockEdge::Right => (rect.left as f32 + travel, rect.top as f32),
            };
            card.root.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
            card.root.SetOpacity(eased)?;
            card.highlight
                .SetOpacity(if hovered == Some(index) { 1.0 } else { 0.0 })?;
            card.close_btn.SetBrush(if close_hovered == Some(index) {
                &card.close_hover_brush
            } else {
                &card.close_normal_brush
            })?;
            card.close_btn
                .SetOpacity(if hovered == Some(index) { 1.0 } else { 0.0 })?;
            if let Some(&hwnd) = self.windows.get(self.page + index) {
                self.thumbnails.place_preview(
                    hwnd,
                    RECT {
                        left: (x + PREVIEW_INSET * self.scale).round() as i32,
                        top: (y + thumbnail_top_inset(self.scale)).round() as i32,
                        right: (x + width - PREVIEW_INSET * self.scale).round() as i32,
                        bottom: (y + (CARD_HEIGHT - PREVIEW_INSET) * self.scale).round() as i32,
                    },
                    (255.0 * eased) as u8,
                );
            }
        }
        self.drawn = (progress >= 1.0).then_some(hovered);
        // Run quickly only during the opening view animation. Nothing is polled
        // when the popup is closed, and thumbnail pixels are maintained by DWM.
        unsafe {
            SetTimer(
                Some(self.hwnd),
                TIMER,
                if progress < 1.0 { 16 } else { 60 },
                None,
            );
        }
        Ok(())
    }

    /// Returns false after Escape, an outside click, or leaving the view/icon bridge.
    pub fn tick(&mut self, remembered: &std::collections::HashMap<isize, RECT>) -> Result<bool> {
        let foreground = tracker::foreground_window();
        let mut point = POINT::default();
        // SAFETY: Read-only pointer/key state queries; no global input hook.
        let (escape, mouse_down) = unsafe {
            if let Err(error) = GetCursorPos(&mut point) {
                self.clear_peek();
                return Err(error.into());
            }
            (
                GetAsyncKeyState(i32::from(VK_ESCAPE.0)) < 0,
                app::primary_button_down(),
            )
        };
        let now = Instant::now();
        match self.tick_at(point, foreground, escape, mouse_down, now) {
            Ok(true) => {}
            result => {
                self.clear_peek();
                return result;
            }
        }
        self.sync_peek_at(point, now, remembered);
        Ok(true)
    }

    fn clear_peek(&mut self) {
        self.peek = None;
        self.peek_dwell = peek::Dwell::default();
    }

    fn sync_peek_at(
        &mut self,
        point: POINT,
        now: Instant,
        remembered: &std::collections::HashMap<isize, RECT>,
    ) {
        let local = POINT {
            x: point.x - self.layout.bounds.left,
            y: point.y - self.layout.bounds.top,
        };
        let settled = !self.animated || self.opened.elapsed().as_secs_f32() >= OPEN_SECONDS;
        let target =
            (settled && !self.mouse_was_down && self.layout.hit_close(local, self.scale).is_none())
                .then(|| self.layout.hit(local))
                .flatten()
                .and_then(|index| self.windows.get(self.page + index).copied());
        if self.peek_dwell.target(target, now) {
            self.peek = None;
        }
        if let Some(source) = self.peek_dwell.due(now) {
            // This optional visual must not close the picker on unsupported or
            // protected windows. A failed source is retried only after re-entry.
            self.peek =
                peek::Preview::show(source, self.hwnd, remembered.get(&source).copied()).ok();
        }
    }

    fn tick_at(
        &mut self,
        point: POINT,
        foreground: isize,
        escape: bool,
        mouse_down: bool,
        now: Instant,
    ) -> Result<bool> {
        if foreground != self.foreground {
            self.clear_peek();
            return Ok(false);
        }
        let inside = self.layout.keeps_open(self.anchor, point);
        if escape || (mouse_down && !self.mouse_was_down && !inside) {
            self.clear_peek();
            return Ok(false);
        }
        self.mouse_was_down = mouse_down;
        if inside {
            self.left_at = None;
        } else if now.saturating_duration_since(*self.left_at.get_or_insert(now)) >= LEAVE_DELAY {
            self.clear_peek();
            return Ok(false);
        }
        self.update_at(POINT {
            x: point.x - self.layout.bounds.left,
            y: point.y - self.layout.bounds.top,
        })?;
        Ok(true)
    }

    pub fn press(&mut self) -> Result<()> {
        self.press_at(self.local_cursor()?);
        Ok(())
    }

    fn press_at(&mut self, point: POINT) {
        self.clear_peek();
        // Do not select a card while it is still moving past another card.
        if !self.animated || self.opened.elapsed().as_secs_f32() >= OPEN_SECONDS {
            if let Some(index) = self.layout.hit_close(point, self.scale) {
                self.close_pressed = Some(index);
                self.pressed = None;
                return;
            }
            self.close_pressed = None;
            self.pressed = self.layout.hit(point);
        } else {
            self.close_pressed = None;
            self.pressed = None;
        }
    }

    pub fn release(&mut self) -> Result<Option<MultiWindowAction>> {
        Ok(self.release_at(self.local_cursor()?))
    }

    fn release_at(&mut self, point: POINT) -> Option<MultiWindowAction> {
        if let Some(pressed_close) = self.close_pressed.take()
            && self.layout.hit_close(point, self.scale) == Some(pressed_close)
        {
            return self
                .windows
                .get(self.page + pressed_close)
                .copied()
                .map(MultiWindowAction::Close);
        }
        let hit = self.layout.hit(point);
        self.pressed
            .take()
            .filter(|pressed| Some(*pressed) == hit)
            .and_then(|index| self.windows.get(self.page + index).copied())
            .map(MultiWindowAction::Activate)
    }

    pub fn middle_click(&mut self) -> Result<Option<isize>> {
        self.clear_peek();
        let point = self.local_cursor()?;
        let hit = self.layout.hit(point);
        Ok(hit.and_then(|index| self.windows.get(self.page + index).copied()))
    }

    pub fn sync_windows(&mut self, gfx: &Gfx, windows: Vec<isize>) -> Result<bool> {
        self.clear_peek();
        self.windows = windows;
        if self.windows.is_empty() {
            return Ok(false);
        }
        if self.page >= self.windows.len() {
            self.page = self.page.saturating_sub(self.layout.per_page);
        }
        self.layout = MultiWindowLayout::new(
            self.layout.screen,
            self.anchor,
            self.layout.edge,
            self.scale,
            self.windows.len(),
        );
        let bounds = self.layout.bounds;
        unsafe {
            SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                bounds.left,
                bounds.top,
                bounds.right - bounds.left,
                bounds.bottom - bounds.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )?;
        }
        self.rebuild(gfx)?;
        self.update()?;
        Ok(true)
    }

    pub fn remove_window(&mut self, gfx: &Gfx, hwnd: isize) -> Result<bool> {
        let mut windows = self.windows.clone();
        windows.retain(|&h| h != hwnd);
        self.sync_windows(gfx, windows)
    }

    pub fn scroll(&mut self, gfx: &Gfx, previous: bool) -> Result<()> {
        let page = if previous {
            self.page.saturating_sub(self.layout.per_page)
        } else {
            (self.page + self.layout.per_page).min(
                self.windows.len().saturating_sub(1) / self.layout.per_page * self.layout.per_page,
            )
        };
        if page != self.page {
