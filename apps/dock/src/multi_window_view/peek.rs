//! Full-size DWM stand-in. Only our HWND changes; the source is never restored,
//! activated, moved or messaged. DWM maintains its pixels without capture loops.
use super::*;
use windows::Win32::{
    Graphics::{
        Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
        Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    },
    UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongW, GetWindowPlacement, HTTRANSPARENT, IsIconic, IsWindow,
        IsWindowVisible, LWA_ALPHA, SetLayeredWindowAttributes, WINDOWPLACEMENT, WM_NCHITTEST,
        WPF_RESTORETOMAXIMIZED, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    },
};

const DWELL: Duration = Duration::from_millis(250);

#[derive(Default)]
pub(super) struct Dwell {
    target: Option<isize>,
    entered: Option<Instant>,
    attempted: bool,
}

impl Dwell {
    pub fn target(&mut self, target: Option<isize>, now: Instant) -> bool {
        if self.target == target {
            return false;
        }
        self.target = target;
        self.entered = target.map(|_| now);
        self.attempted = false;
        true
    }

    /// One attempt per uninterrupted hover, including failures. No retry loop.
    pub fn due(&mut self, now: Instant) -> Option<isize> {
        if self.attempted || now.saturating_duration_since(self.entered?) < DWELL {
            return None;
        }
        self.attempted = true;
        self.target
    }
}

fn workspace_rect(rect: RECT, info: MONITORINFO, tool: bool) -> RECT {
    let (dx, dy) = if tool {
        (0, 0)
    } else {
        (
            info.rcWork.left - info.rcMonitor.left,
            info.rcWork.top - info.rcMonitor.top,
        )
    };
    RECT {
        left: rect.left + dx,
        top: rect.top + dy,
        right: rect.right + dx,
        bottom: rect.bottom + dy,
    }
}

fn bounds(source: HWND, remembered: Option<RECT>) -> Result<RECT> {
    // These queries do not send synchronous messages to the source's UI thread.
    anyhow::ensure!(
        unsafe { IsWindow(Some(source)) }.as_bool() && unsafe { IsWindowVisible(source) }.as_bool(),
        "preview source disappeared"
    );
    let mut cloak = 0u32;
    let cloaked = unsafe {
        DwmGetWindowAttribute(
            source,
