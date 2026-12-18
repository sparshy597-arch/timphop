//! Observes screen edges on a dedicated timer thread while auto-hide is active.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use anyhow::Result;
use timphop_core::frame::DockEdge;
use windows::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT, WPARAM},
    System::Threading::GetCurrentThreadId,
    UI::WindowsAndMessaging::{
        GetCursorPos, GetMessageW, KillTimer, MSG, PM_NOREMOVE, PeekMessageW, PostMessageW,
        PostThreadMessageW, SetTimer, WM_APP, WM_QUIT, WM_TIMER,
    },
};

pub const CHANGED: u32 = WM_APP + 26;
/// How long the pointer rests on another display's edge before the dock
/// moves there: long enough that passing by does not move it.
const DWELL: Duration = Duration::from_millis(180);
const MENU_DWELL: Duration = Duration::from_millis(150);
const EDGE_DEPTH: i32 = 2;
/// Sampling away from the edges, where nothing can be revealed yet.
const SAMPLE_MS: u32 = 80;
/// Sampling once the pointer is this close to a watched edge: every display
/// frame, so arriving there is seen at once instead of up to 80 ms late.
const NEAR_SAMPLE_MS: u32 = 16;
const NEAR: i32 = 96;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// A menu bar's top strip, by its window (one bar per display).
    MenuBar(isize),
    Dock(RECT),
}

impl Target {
    fn delay(self) -> Duration {
        match self {
            Self::MenuBar(_) => MENU_DWELL,
            Self::Dock(_) => DWELL,
        }
    }
}

pub enum Reveal {
    Idle,
    Wait(Duration),
    Ready(Target),
}

#[derive(Default)]
struct Edges {
    window: isize,
    /// The top strip of each hidden menu bar, by its window.
    tops: Vec<(isize, RECT)>,
    /// The displays a hidden dock can be revealed on, each with its own edge.
    screens: Vec<(RECT, DockEdge)>,
    pointer_screen: Option<RECT>,
    target: Option<Target>,
    entered: Option<Instant>,
}

static EDGES: Mutex<Edges> = Mutex::new(Edges {
    window: 0,
    tops: Vec::new(),
    screens: Vec::new(),
    pointer_screen: None,
    target: None,
    entered: None,
});

impl Edges {
    fn at(&self, point: POINT, entry: Option<(RECT, DockEdge)>) -> Option<Target> {
        if let Some(&(bar, _)) = self.tops.iter().find(|(_, top)| {
            (top.left..top.right).contains(&point.x)
                && (top.top..top.top + EDGE_DEPTH).contains(&point.y)
        }) {
            return Some(Target::MenuBar(bar));
        }
        // The menu bar, checked first, keeps the top corners.
        entry
            .filter(|(screen, edge)| match edge {
                DockEdge::Bottom => point.y >= screen.bottom - EDGE_DEPTH,
                DockEdge::Left => point.x < screen.left + EDGE_DEPTH,
                DockEdge::Right => point.x >= screen.right - EDGE_DEPTH,
            })
            .map(|(screen, _)| Target::Dock(screen))
    }

    /// Whether `point` is close to an edge that reveals something.
    fn near(&self, point: POINT) -> bool {
        let close = |from: i32, to: i32| (from - to).abs() < NEAR;
        self.tops
            .iter()
            .any(|(_, top)| (top.left..top.right).contains(&point.x) && close(point.y, top.top))
            || self.screens.iter().any(|(screen, edge)| {
                (screen.left..screen.right).contains(&point.x)
                    && (screen.top..screen.bottom).contains(&point.y)
                    && match edge {
                        DockEdge::Bottom => close(point.y, screen.bottom - 1),
                        DockEdge::Left => close(point.x, screen.left),
                        DockEdge::Right => close(point.x, screen.right - 1),
                    }
            })
    }

    fn observe(&mut self, point: POINT, now: Instant) -> bool {
        let entry = self.screens.iter().copied().find(|(screen, _)| {
            (screen.left..screen.right).contains(&point.x)
                && (screen.top..screen.bottom).contains(&point.y)
        });
        let screen = entry.map(|(screen, _)| screen);
        let changed_screen = self.pointer_screen != screen;
        self.pointer_screen = screen;
        let target = self.at(point, entry);
        if target == self.target {
            return changed_screen;
        }
        self.target = target;
        self.entered = target.map(|_| now);
        true
    }

    fn set_top(&mut self, bar: isize, top: Option<RECT>) {
        let old = self
            .tops
            .iter()
            .position(|(id, _)| *id == bar)
            .map(|index| self.tops.remove(index).1);
        if let Some(top) = top {
            self.tops.push((bar, top));
        }
        if old != top && self.target == Some(Target::MenuBar(bar)) {
            self.target = None;
            self.entered = None;
        }
    }

    fn set_screens(&mut self, screens: Vec<(RECT, DockEdge)>) {
        if let Some(Target::Dock(screen)) = self.target {
            let old_edge = self
                .screens
                .iter()
                .find(|(s, _)| *s == screen)
                .map(|(_, e)| *e);
            let new_edge = screens.iter().find(|(s, _)| *s == screen).map(|(_, e)| *e);
            if new_edge.is_none() || new_edge != old_edge {
                self.target = None;
                self.entered = None;
            }
        }
        self.screens = screens;
    }

    fn dwell(&mut self, point: POINT, now: Instant) -> Reveal {
        self.observe(point, now);
        let (Some(entered), Some(target)) = (self.entered, self.target) else {
            return Reveal::Idle;
        };
        let elapsed = now.saturating_duration_since(entered);
        let delay = target.delay();
        if elapsed < delay {
            return Reveal::Wait(delay - elapsed);
        }
        self.entered = None;
        Reveal::Ready(target)
    }
}

fn lock() -> MutexGuard<'static, Edges> {
    EDGES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The top strip that reveals the hidden menu bar `bar`, or none while it
/// shows or is gone.
pub fn set_menu_bar(bar: HWND, top: Option<RECT>) {
    lock().set_top(bar.0 as isize, top);
}

/// The displays a hidden dock can come out on, each with its own edge.
pub fn set_dock_monitors(screens: Vec<(RECT, DockEdge)>) {
    lock().set_screens(screens);
}

pub fn poll(point: POINT) -> Reveal {
    lock().dwell(point, Instant::now())
}

/// Dwell is owned by the UI thread while observations arrive from the watcher.
pub fn pending() -> (Option<Target>, Option<Duration>) {
    let edges = lock();
    (
        edges.target,
        edges
            .entered
            .zip(edges.target)
            .map(|(entered, target)| target.delay().saturating_sub(entered.elapsed())),
    )
}

pub fn retry_on_move(target: Target) {
    let mut edges = lock();
    if edges.target == Some(target) {
        edges.target = None;
        edges.entered = None;
    }
}

pub struct EdgeWatch {
    thread: u32,
    join: Option<JoinHandle<()>>,
}

impl EdgeWatch {
    pub fn start(window: HWND) -> Result<Self> {
        let (sender, receiver) = std::sync::mpsc::channel();
        let join = thread::Builder::new()
            .name("muelle-edge".into())
            .spawn(move || {
                // SAFETY: This thread owns the message queue and timer.
                unsafe {
                    let mut msg = MSG::default();
                    let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
                    let timer = SetTimer(None, 0, SAMPLE_MS, None);
                    if timer == 0 {
                        let _ = sender.send(Err(windows::core::Error::from_thread()));
                        return;
                    }
                    let _ = sender.send(Ok(GetCurrentThreadId()));
                    let mut every = SAMPLE_MS;
                    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                        if msg.message == WM_TIMER {
                            let wanted = if sample_cursor() {
                                NEAR_SAMPLE_MS
                            } else {
                                SAMPLE_MS
                            };
                            if wanted != every {
                                every = wanted;
                                // The same id replaces this thread's timer.
                                SetTimer(None, timer, every, None);
                            }
                        }
                    }
                    let _ = KillTimer(None, timer);
                }
            })?;
        match receiver.recv() {
            Ok(Ok(thread)) => {
                lock().window = window.0 as isize;
                Ok(Self {
                    thread,
                    join: Some(join),
                })
            }
            result => {
                let _ = join.join();
                Err(anyhow::anyhow!("no se pudo observar el borde: {result:?}"))
            }
        }
    }
}

impl Drop for EdgeWatch {
    fn drop(&mut self) {
        {
            let mut edges = lock();
            edges.window = 0;
            edges.pointer_screen = None;
            edges.target = None;
            edges.entered = None;
        }
        // SAFETY: Posting to the queue created before the thread reported ready.
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// Reads the pointer; returns whether it is near a watched edge.
fn sample_cursor() -> bool {
    let mut point = POINT::default();
    // SAFETY: The output is live and this thread only reads cursor position.
    if unsafe { GetCursorPos(&mut point) }.is_err() {
        return false;
    }
    let mut near = false;
    let window = EDGES.try_lock().ok().and_then(|mut edges| {
        near = edges.near(point);
        (edges.window != 0 && edges.observe(point, Instant::now())).then_some(edges.window)
    });
    if let Some(window) = window {
        // SAFETY: Post a scalar notification without waiting for the UI.
