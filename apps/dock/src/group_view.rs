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

