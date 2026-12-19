//! Optional lively mascot between events. One one-shot deadline per act;
//! none while hidden, disabled or resting in reduced motion. It lives on the
//! dock and now and then visits the menu bar (see `mascot::companion`).

use std::time::{Duration, Instant};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::{App, COMPANION_TIMER};
use crate::mascot::{
    Place,
    companion::{Companion, Entrance, Next, Poke},
};

/// The pointer came over the companion or clicked it (see
/// `mascot::companion::create_hit_window`).
pub(crate) fn companion_poke(poke: Poke) {
    super::with_app("mascota", |app| {
        app.poke_companion(poke);
        Ok(())
    });
}

#[derive(Default)]
pub(super) struct State {
    view: Option<Companion>,
    due: Option<Instant>,
    retry_after: Option<Instant>,
    locked: bool,
    /// It is visiting the menu bar.
    on_bar: bool,
    /// How it comes on screen next time it is built.
    entrance: Entrance,
    /// When it may next visit the menu bar. Kept here, not in the view: the
    /// view is rebuilt whenever the dock hides or is used.
    next_trip: Option<Instant>,
    /// The wake-up armed for that visit while nothing shows (the dock hidden).
    wake: Option<Instant>,
    /// A retained Alt+Tab view: deadlines shift by the time spent hidden.
    paused_at: Option<Instant>,
}

/// Between two visits to the menu bar.
const TRIP_EVERY: Duration = Duration::from_secs(90);

impl App {
    pub(super) fn suspend_companion(&mut self) {
        let active = self.companion.view.take().is_some()
            || self.companion.due.is_some()
            || self.companion.wake.is_some()
            || self.companion.paused_at.is_some();
        self.companion.paused_at = None;
        self.companion.wake = None;
        self.companion.due = None;
        if active {
            // SAFETY: This timer belongs to our UI window/thread.
            unsafe {
                let _ = KillTimer(Some(self.input), COMPANION_TIMER);
            }
        }
    }

    /// Just turned on in Settings: it says hello on the dock.
    pub(super) fn greet_companion(&mut self) {
        self.companion.entrance = Entrance::Greet;
        self.companion.on_bar = false;
        // Its first round shows the menu bar walk.
        self.companion.next_trip = Some(Instant::now());
        self.companion.retry_after = None;
        self.suspend_companion();
    }

    /// No system reads or visual mutations for an unchanged, visible companion.
    /// The existing render path gives immediate hide/show and geometry updates.
    pub(super) fn sync_companion(&mut self) {
        let wanted = self.config.mascot
            && self.config.mascot_always_visible
            && !self.companion.locked
            && !self.fullscreen
            && self.mascot.is_none()
            && !self.menu_open
            && self.weather.popup.is_none();
        if self.switching {
            if wanted {
                self.pause_companion();
