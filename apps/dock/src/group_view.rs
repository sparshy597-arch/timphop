//! A dock group unfolded above its icon when it is clicked, as macOS fans
//! out a Dock stack: a fan of icons with their names going up from the
//! group or, when they do not fit, a grid on a panel. Clicking an app opens
//! it as its own dock icon would; dragging one away takes it out of the
//! group, and the dock carries on with the drag (see `App::start_group_drag`).

use std::time::Instant;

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
        System::{
            LibraryLoader::GetModuleHandleW,
            Ole::{IDropTarget, RegisterDragDrop, RevokeDragDrop},
            WinRT::Composition::ICompositorDesktopInterop,
        },
        UI::{
            Input::KeyboardAndMouse::{
                GetAsyncKeyState, GetCapture, ReleaseCapture, SetCapture, VK_ESCAPE, VK_LBUTTON,
                VK_MBUTTON, VK_RBUTTON,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetSystemMetrics,
                HWND_TOPMOST, IDC_ARROW, KillTimer, LoadCursorW, MA_NOACTIVATE, PostMessageW,
                RegisterClassW, SM_CXDRAG, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetTimer, SetWindowPos,
                WM_APP, WM_CAPTURECHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE,
                WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
                WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
                WS_POPUP, WindowFromPoint,
            },
        },
    },
    core::{Interface, w},
};
use windows_numerics::{Vector2, Vector3};

use crate::{
    app,
    gfx::{Gfx, Ink},
    scene::{AttentionBadge, Theme},
};

const TIMER: usize = 1;
/// Posted to itself when the window loses the mouse it held for a press.
const PRESS_LOST: u32 = WM_APP + 1;
// Dimensions are in logical pixels and are multiplied by the display scale.
/// Room between the group's icon and what unfolds above it.
const LIFT: f32 = 12.0;
const MARGIN: f32 = 12.0;
/// Fan: room between two apps, widest name, and room between name and icon.
const FAN_SPACING: f32 = 14.0;
const FAN_LABEL_MAX: f32 = 220.0;
const FAN_LABEL_GAP: f32 = 10.0;
/// How far right the top of the fan bends, in icons.
const FAN_CURVE: f32 = 0.6;
/// More apps than this unfold as a grid, as a crowded macOS stack does.
const FAN_MAX: usize = 10;
const GRID_PADDING: f32 = 16.0;
const GRID_CELL_MIN: f32 = 92.0;
const GRID_ICON_TOP: f32 = 8.0;
const GRID_TEXT: f32 = 20.0;
const GRID_FONT: f32 = 12.0;
/// Room right of an icon for the dot of an open app.
const DOT_ROOM: f32 = 10.0;
const DOT_SIZE: f32 = 5.0;
/// The hover highlight reaches this far around an icon.
const GLOW: f32 = 6.0;
const OPEN_SECONDS: f32 = 0.22;
/// Each app sets off a little after the one below it.
const STAGGER_SECONDS: f32 = 0.025;

/// One app of the group, as the dock knows it.
pub struct GroupItem {
    pub id: String,
    pub name: String,
    pub icon: Option<CompositionSurfaceBrush>,
    pub running: bool,
}

/// Where and how a group unfolds.
pub struct Placement {
    /// The group's icon on screen.
    pub anchor: RECT,
    pub screen: RECT,
    /// The screen edge the dock is on: the group opens away from it.
    pub edge: DockEdge,
    pub scale: f32,
    /// Side of the apps' icons, in pixels.
    pub icon: f32,
    pub theme: Theme,
    /// The dock's input window: a press there is the dock's business.
    pub dock: HWND,
}

/// What releasing the mouse on the view means.
pub enum Released {
    /// The app pressed and released on.
    Item(String),
    /// A click on the view's empty space: it closes.
    Dismiss,
    Nothing,
}

/// Pure layout, shared by drawing and hit testing. Rectangles are in the
/// window's coordinates; `bounds` is the window on screen.
struct GroupLayout {
    bounds: RECT,
    fan: bool,
    icons: Vec<RECT>,
    /// Grid only: each app's cell, its icon above its name.
    cells: Vec<RECT>,
}

impl GroupLayout {
    fn new(
        screen: RECT,
        anchor: RECT,
        edge: DockEdge,
        scale: f32,
        icon: f32,
        count: usize,
    ) -> Self {
        if edge.is_vertical() {
            return Self::beside(screen, anchor, edge, scale, icon, count);
        }
        let center = (anchor.left + anchor.right) as f32 / 2.0;
        let bottom = anchor.top as f32 - LIFT * scale;
        let pitch = icon + FAN_SPACING * scale;
        let room = bottom - screen.top as f32 - MARGIN * scale - icon;
        let fits = ((room / pitch).floor().max(-1.0) + 1.0) as usize;
        if count <= FAN_MAX.min(fits) {
            Self::fan(screen, center, bottom, scale, icon, count)
        } else {
            Self::grid(screen, center, bottom, scale, icon, count)
        }
    }

    /// The first app sits right above the group; the others go up, the
    /// column bending right, with their names on the left.
    fn fan(screen: RECT, center: f32, bottom: f32, scale: f32, icon: f32, count: usize) -> Self {
        let pitch = icon + FAN_SPACING * scale;
        let curve = FAN_CURVE * icon;
        let margin = MARGIN * scale;
        let left = center - icon / 2.0 - (FAN_LABEL_GAP + FAN_LABEL_MAX) * scale - margin;
        let right = center + curve + icon / 2.0 + DOT_ROOM * scale + margin;
        let top = bottom - count.saturating_sub(1) as f32 * pitch - icon - margin;
        let width = (right - left).ceil();
        // Near a screen edge the whole fan moves over, names and icons alike.
        let fitted = left.round().clamp(
            screen.left as f32,
            (screen.right as f32 - width).max(screen.left as f32),
        );
        let center = center + (fitted - left);
        let left = fitted;
        let top = top.round().max(screen.top as f32);
        let bounds = RECT {
            left: left as i32,
            top: top as i32,
            right: (left + width) as i32,
            bottom: bottom.ceil() as i32,
        };
        let icons = (0..count)
            .map(|index| {
                let along = if count > 1 {
                    index as f32 / (count - 1) as f32
                } else {
                    0.0
                };
                let x = center + curve * along * along - icon / 2.0 - left;
                let y = bottom - index as f32 * pitch - icon - top;
                rect(x, y, icon, icon)
            })
            .collect();
        Self {
            bounds,
            fan: true,
            icons,
            cells: Vec::new(),
        }
    }

    /// Rows of cells on a panel centered over the group. Apps that would
    /// not fit on the screen are left out (it takes a hundred or so).
    fn grid(screen: RECT, center: f32, bottom: f32, scale: f32, icon: f32, count: usize) -> Self {
        let usable = (
            (screen.right - screen.left) as f32 - 2.0 * MARGIN * scale,
            bottom - screen.top as f32 - MARGIN * scale,
        );
        Self::grid_in(scale, icon, count, usable, |width, height| {
            let left = (center - width / 2.0).round().clamp(
                screen.left as f32,
                (screen.right as f32 - width).max(screen.left as f32),
            );
            (left, (bottom - height).round().max(screen.top as f32))
        })
    }

    /// On a side dock, the same grid beside the group, centred on it and
    /// away from the screen edge (a fan is a column: it has no side).
    fn beside(
        screen: RECT,
        anchor: RECT,
        edge: DockEdge,
        scale: f32,
        icon: f32,
        count: usize,
    ) -> Self {
        let gap = LIFT * scale;
        let margin = MARGIN * scale;
        let middle = (anchor.top + anchor.bottom) as f32 / 2.0;
        let (start, end) = if edge == DockEdge::Left {
            (anchor.right as f32 + gap, screen.right as f32 - margin)
        } else {
            (screen.left as f32 + margin, anchor.left as f32 - gap)
        };
        let usable = (
            end - start,
            (screen.bottom - screen.top) as f32 - 2.0 * margin,
        );
        Self::grid_in(scale, icon, count, usable, |width, height| {
            let left = if edge == DockEdge::Left {
                start
            } else {
                end - width
            };
            let top = (middle - height / 2.0).round().clamp(
                screen.top as f32,
                (screen.bottom as f32 - height).max(screen.top as f32),
            );
            (left.round(), top)
        })
    }

    /// The grid's cells for `count` apps within `usable` (width, height),
    /// the panel placed where `place` (its size) says.
    fn grid_in(
        scale: f32,
        icon: f32,
        count: usize,
        usable: (f32, f32),
        place: impl Fn(f32, f32) -> (f32, f32),
    ) -> Self {
        let pad = GRID_PADDING * scale;
        let cell_width = (icon * 1.8).max(GRID_CELL_MIN * scale).round();
        let cell_height = (icon + (2.0 * GRID_ICON_TOP + GRID_TEXT) * scale).round();
        let (usable_width, usable_height) = usable;
        let max_columns = (((usable_width - 2.0 * pad) / cell_width).floor() as usize).max(1);
        let max_rows = (((usable_height - 2.0 * pad) / cell_height).floor() as usize).max(1);
        let columns = ((count as f32).sqrt().ceil() as usize)
            .max(count.div_ceil(max_rows))
            .clamp(1, max_columns);
        let shown = count.min(columns * max_rows);
        let rows = shown.div_ceil(columns).max(1);
        let width = 2.0 * pad + columns as f32 * cell_width;
        let height = 2.0 * pad + rows as f32 * cell_height;
        let (left, top) = place(width, height);
        let bounds = RECT {
            left: left as i32,
            top: top as i32,
            right: (left + width).round() as i32,
            bottom: (top + height).round() as i32,
        };
        let cells: Vec<RECT> = (0..shown)
            .map(|index| {
                rect(
                    pad + (index % columns) as f32 * cell_width,
                    pad + (index / columns) as f32 * cell_height,
                    cell_width,
                    cell_height,
                )
            })
            .collect();
        let icons = cells
            .iter()
            .map(|cell| {
                rect(
                    cell.left as f32 + (cell_width - icon) / 2.0,
                    cell.top as f32 + GRID_ICON_TOP * scale,
                    icon,
                    icon,
                )
            })
            .collect();
        Self {
            bounds,
            fan: false,
            icons,
            cells,
        }
    }
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> RECT {
    RECT {
        left: x.round() as i32,
        top: y.round() as i32,
        right: (x + width).round() as i32,
        bottom: (y + height).round() as i32,
    }
}

fn contains(rect: RECT, point: POINT) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

f