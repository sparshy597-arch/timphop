//! Weather lifecycle: event-driven OS state, one deadline, one bounded worker.
//! Render only keys retained visuals/arms work; it never performs HTTP or parses.
use super::{
    App, HIDE_DELAY_MS, HIDE_TIMER, MAIN_WINDOW, MenuItem, MenuRequest, MenuTarget, Outside,
};
use crate::{
    gfx::WeatherGlyph,
    menu,
    weather::{self, Card, Key, Model, glyph},
};
use anyhow::Result;
use timphop_config::{WeatherCity, WeatherLocation, WeatherLocationMode};
use timphop_shell::{power, status};
use timphop_weather::{Coordinates, Demand, Forecast, Refresh, Ticket};
use std::{
    cell::Cell,
    sync::{Arc, Mutex, atomic::Ordering},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, POINT, WPARAM},
    UI::WindowsAndMessaging::{KillTimer, PostMessageW, SetTimer, WM_APP},
};

pub(super) const READY: u32 = WM_APP + 110;
pub(super) const EVENT: u32 = WM_APP + 111;
pub(super) const NETWORK: u32 = WM_APP + 112;
pub(super) const POPUP_EVENT: u32 = WM_APP + 113;
pub(super) const TIMER: usize = super::WEATHER_TIMER;
const SOURCE: u32 = 1;
const SETTINGS: u32 = 2;
const DISABLE: u32 = 3;
const MET_SOURCE: u32 = 4;

fn windows_weather_timezone() -> Option<String> {
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
    // SAFETY: Initialize only this worker's apartment and balance success on
    // every path. The Calendar never leaves the worker or accesses location.
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED).ok()?;
    }
    let zone = windows::Globalization::Calendar::new()
        .and_then(|c| c.GetTimeZone())
        .ok()
        .map(|z| z.to_string());
    unsafe {
        RoUninitialize();
    }
    zone
}

fn disable_weather(path: &std::path::Path) -> Result<()> {
    timphop_config::update_preferences(
        path,
        serde_json::Map::from_iter([("weather".to_owned(), serde_json::Value::Bool(false))]),
    )?;
    Ok(())
}
type Mailbox = Arc<Mutex<Option<(Ticket, std::result::Result<Forecast, timphop_weather::Error>)>>>;
struct Pending {
    ticket: Ticket,
    deadline: Option<Instant>,
}

#[derive(Default)]
pub(super) struct State {
    service: Refresh,
    configured: Option<(
        bool,
        WeatherLocationMode,
        Option<WeatherLocation>,
        Option<WeatherCity>,
    )>,
    mailbox: Mailbox,
    // Lazy circuit/cache survives toggles; only the single bounded
    // worker locks it. Rendering never waits on network or disk.
    router: Arc<Mutex<Option<timphop_weather::Router>>>,
    pub(super) card: Option<Card>,
    pub(super) popup: Option<weather::popup::Popup>,
    network: Option<status::NetworkWatch>,
    online: bool,
    network_known: bool,
    hovering: bool,
    locked: bool,
    sleeping: bool,
    failed: bool,
    revision: u64,
    due: Option<Instant>,
    view_retry: Option<Instant>,
    pending: Option<Pending>,
    network_retry: Option<Instant>,
    popup_hour: Option<(u64, Instant)>,
    drawings_dirty: Cell<bool>,
}

pub(crate) fn signal(source: HWND, event: usize) {
    // Post rather than re-enter App from CreateWindow/SetWindowPos callbacks.
    unsafe {
        let _ = PostMessageW(
            Some(HWND(MAIN_WINDOW.load(Ordering::Relaxed) as *mut _)),
            EVENT,
            WPARAM(event),
            LPARAM(source.0 as isize),
        );
    }
}

pub(crate) fn popup_signal(source: HWND, action: isize) {
    unsafe {
        let _ = PostMessageW(
            Some(HWND(MAIN_WINDOW.load(Ordering::Relaxed) as *mut _)),
            POPUP_EVENT,
            WPARAM(source.0 as usize),
            LPARAM(action),
        );
    }
}

impl App {
    pub(super) fn weather_holds_open(&self) -> bool {
        self.weather.hovering || self.weather.popup.is_some()
    }
    pub(super) fn weather_locked(&mut self, locked: bool) {
        self.weather.locked = locked;
        self.sync_weather();
    }
    pub(super) fn suspend_weather_view(&mut self) {
        let released = self.weather.card.is_some() || self.weather.popup.is_some();
        self.weather.popup = None;
        self.weather.popup_hour = None;
        let hovered = std::mem::take(&mut self.weather.hovering);
        self.weather.card = None;
        if released {
            self.queue_weather_graphics_trim();
        }
        self.arm_weather(None);
        if hovered && self.config.hides_automatically() {
            unsafe {
                SetTimer(Some(self.input), HIDE_TIMER, HIDE_DELAY_MS, None);
            }
        }
    }
    fn weather_visible(&self) -> bool {
        self.config.weather && self.cards_allowed()
    }
    /// Whether the Dock's cards may show at all, whichever is on.
    pub(super) fn cards_allowed(&self) -> bool {
        !self.weather.locked
            && !self.weather.sleeping
            && !self.fullscreen
            && self.moving_since.is_none()
            && self.slide.value < 1.0
    }
    fn weather_demand(&self) -> Demand {
        Demand {
            // Transient interactions, including Alt+Tab, retain the permanent
            // card. Pause network demand, avoiding empty slots and rebuilds.
            visible: self.weather_visible()
                && self.weather.card.is_some()
                && !self.switching
                && !self.menu_open
                && self.preview.is_none()
                && self.group_view.is_none()
                && self.folder_stack.is_none()
                && self.drag.is_none()
                && !self.drag_over,
            online: self.weather.online,
            energy_saver: self.power_seen.is_some_and(|(_, saver)| saver),
        }
    }

    pub(super) fn sync_weather(&mut self) {
        // The clock card shows and hides at the same moments.
        self.sync_clock();
        // Compare borrowed labels on the render path; clone only on a setting change.
        let changed = self
            .weather
            .configured
            .as_ref()
            .is_none_or(|(enabled, mode, fix, city)| {
                *enabled != self.config.weather
                    || *mode != self.config.weather_location_mode
                    || *fix != self.config.weather_location
                    || city.as_ref() != self.config.display_weather_city()
            });
        if changed {
            let coordinates = self.config.weather_coordinates().and_then(|(lat, lon)| {
                Coordinates::new(f64::from(lat) / 100.0, f64::from(lon) / 100.0).ok()
            });
            self.weather
                .service
                .configure(self.config.weather, coordinates);
            self.weather.configured = Some((
                self.config.weather,
                self.config.weather_location_mode,
                self.config.weather_location,
                self.config.display_weather_city().cloned(),
            ));
            self.weather.failed = false;
            self.weather.view_retry = None;
            self.weather.revision = self.weather.revision.wrapping_add(1);
            let needs_network = self.config.weather && coordinates.is_some();
            if needs_network && self.weather.network.is_none() {
                self.subscribe_weather_network();
                unsafe {
                    let _ = PostMessageW(Some(self.input), NETWORK, WPARAM(0), LPARAM(0));
                }
            } else if !needs_network {
                self.weather.network = None;
                self.weather.online = false;
                self.weather.network_known = false;
                self.weather.network_retry = None;
            }
        }
        if !self.weather_visible() || self.stage.is_none() {
            self.suspend_weather_view();
            return;
        }
        let Some(stage) = self.stage.as_ref() else {
            self.suspend_weather_view();
            return;
        };
        let Some(placement) = stage.weather_place else {
            self.suspend_weather_view();
            return;
        };
        let now = Instant::now();
        let cached = self.weather.service.cached(now);
        let cache_kind = cached.as_ref().map_or(0, |c| if c.stale { 2 } else { 1 });
        let key = Key {
            placement,
            screen: stage.key.screen,
            look: stage.key.look,
            scale: stage.scale,
            revision: self
                .weather
                .revision
                .wrapping_mul(4)
                .wrapping_add(cache_kind),
            language: crate::strings::language(),
            temperature_unit: self.config.weather_temperature_unit,
        };
        if key.visible_bounds().is_none() {
            self.suspend_weather_view();
            return;
        }
        // Position-only spring/magnification frames do not format strings,
        // rasterize art or replace the Composition root.
        if let Some(view) = &mut self.weather.card
            && view.key.same_surface(key)
            && let Err(error) = view.reposition(key)
