//! A retained, click-through companion. No frame or pointer polling: each act
//! is one compositor animation, scheduled by a one-shot timer between acts.
//!
//! On the dock it rests, lifts weights, blinks, smiles, hops and walks along the rim. Now
//! and then it hops away, walks and lifts inside the menu bar, smaller,
//! then comes back (see `App::travel_companion`). Turned on, it says hello
//! with a double hop.

use super::{
    Character, Face, Gfx, Place, create_window,
    placement::Geometry,
    pose_image, pose_image_sized, sprite,
    workout::{self, Workout},
};
use anyhow::Result;
#[path = "companion/playback.rs"]
mod playback;
use playback::Playback;
use std::{
    collections::VecDeque,
    sync::atomic::{AtomicIsize, Ordering},
    time::{Duration, Instant},
};
use windows::{
    Foundation::TimeSpan,
    UI::Composition::{
        AnimationIterationBehavior, ContainerVisual, Desktop::DesktopWindowTarget, SpriteVisual,
    },
    Win32::{
        Foundation::HWND,
        Foundation::{LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        System::WinRT::Composition::ICompositorDesktopInterop,
        UI::{
            Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, IDC_HAND, LoadCursorW,
                MA_NOACTIVATE, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE, SWP_HIDEWINDOW,
                SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetCursor,
                SetWindowPos, ShowWindow, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE,
                WM_SETCURSOR, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
                WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
            },
        },
    },
    core::{Interface, h, w},
};
use windows_numerics::{Vector2, Vector3};

/// The first act of a quiet start (after a hover or a menu, say).
const INITIAL_REST: Duration = Duration::from_secs(3);
/// The first act of a greeting or an arrival: at once.
const AT_ONCE: Duration = Duration::from_millis(60);
const BLINK: Duration = Duration::from_millis(180);
const SMILE: Duration = Duration::from_millis(1200);
const HOP: Duration = Duration::from_millis(420);
const APPEAR: Duration = Duration::from_millis(650);
const LEAVE: Duration = Duration::from_millis(600);
/// Walking speed, in logical pixels a second.
const SPEED: f32 = 55.0;
/// `WM_MOUSELEAVE`, which the bindings keep with the common controls.
const WM_MOUSELEAVE: u32 = 0x02A3;
/// A hover reacts at most this often.
const HOVER_AGAIN: Duration = Duration::from_millis(1500);

/// What the pointer did to the companion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Poke {
    /// It came over it: a smile and a hop.
    Hover,
    /// A click: love, and two hops.
    Click,
}

/// The pointer-catching window over the companion, while the pointer is on it.
static TRACKING: AtomicIsize = AtomicIsize::new(0);

/// The companion's window lets every click through. This small, invisible
/// window sits exactly over it while it stands still and takes the pointer:
/// hover and click make it react. While it walks or hops away it is hidden.
fn create_hit_window(owner: Option<HWND>) -> Result<HWND> {
    static CLASS: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let class = w!("MuelleMascotHit");
    // SAFETY: The class is registered once; the window is destroyed with
    // its companion.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        CLASS.get_or_init(|| {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(hit_proc),
                hInstance: instance.into(),
                lpszClassName: class,
                ..Default::default()
            });
        });
        Ok(CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!(""),
            WS_POPUP,
            0,
            0,
            1,
            1,
            owner,
            None,
            Some(instance.into()),
            None,
        )?)
    }
}

unsafe extern "system" fn hit_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        // Never takes the focus from the app in front.
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            // SAFETY: A shared system cursor.
            if let Ok(hand) = unsafe { LoadCursorW(None, IDC_HAND) } {
                unsafe { SetCursor(Some(hand)) };
            }
            LRESULT(1)
        }
        WM_MOUSEMOVE => {
            if TRACKING.swap(hwnd.0 as isize, Ordering::Relaxed) != hwnd.0 as isize {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: `track` describes our live window.
                let _ = unsafe { TrackMouseEvent(&mut track) };
                crate::app::companion_poke(Poke::Hover);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            TRACKING.store(0, Ordering::Relaxed);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            crate::app::companion_poke(Poke::Click);
            LRESULT(0)
        }
        // SAFETY: Default handling for our own window.
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

/// How the companion comes on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Entrance {
    /// Simply there, resting (after a hover, a menu, an event act).
    #[default]
    Quiet,
    /// Just turned on: hello, with a double hop.
    Greet,
    /// Back from (or arriving at) the menu bar: fades in with a hop.
    Arrive,
}

/// What the app does after an act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// Run the next act after this long.
    Wait(Duration),
    /// The companion left: show it at the other place (dock or menu bar).
    Travel,
}

/// Where a walk ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    /// Its resting place: right of the dock's middle; the bar's start.
    Home,
    /// The far end of its walk.
    Away,
}

