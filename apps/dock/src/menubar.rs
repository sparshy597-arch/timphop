//! Minimal macOS-style menu bar across the top of the screen.
//!
//! Hiding the Windows taskbar also hides its clock and status area; this bar
//! brings them back: the name of the app in front, the battery, a control
//! center button (opens the Windows quick settings: network, volume,
//! brightness) and the date and time (opens the notification center).
//!
//! Cost while idle: one timer that fires once a minute, on the minute, to
//! redraw the clock. Everything else is event-driven.
//!
//! With auto-hide on, the bar reserves no space and stays off screen. Resting
//! the pointer briefly at the top edge reveals it.
//!
//! Status items, right to left as on a Mac: clock, control center, search,
//! network, volume, battery, then Task View and Widgets. Search, Task View and
//! Widgets appear only if the user has them on the Windows taskbar. Network
//! and volume changes arrive through separate notifications; nothing polls.

mod clock;
mod controls;
mod events;
mod island;
mod keyboard;
mod lifecycle;
mod merged;
mod music_visualizer;
mod network_panel;
mod notice;
mod paint;
mod panels;
mod render;
mod status_menu;
mod usage_capsules;
mod visibility;
mod window;

#[cfg(test)]
mod island_tests;
#[cfg(test)]
mod mascot_tests;

use anyhow::Result;
use timphop_config::{
    IslandPosition, IslandStyle, Language, MenuBarIcon, PlayerStyle, UsageGauge, UsageGrouping,
};
use timphop_shell::{
    accessories::{Kind as AccessoryKind, Snapshot as AccessorySnapshot},
    appbar::AppBar,
    status::{AudioWatch, Network, NetworkWatch, Privacy, TaskbarButtons, Volume},
    system::Battery,
    watch::RegistryWatch,
};
use std::{
    sync::{Arc, atomic::AtomicBool},
    time::{Duration, Instant},
};
use windows::{
    Foundation::TimeSpan,
    UI::Color,
    UI::Composition::{
        CompositionBrush, CompositionRoundedRectangleGeometry, CompositionScopedBatch,
        CompositionSurfaceBrush, Compositor, ContainerVisual, Desktop::DesktopWindowTarget,
        ShapeVisual, SpriteVisual, Visual,
    },
    Win32::{
        Foundation::{HWND, POINT, RECT},
        UI::WindowsAndMessaging::{HHOOK, WM_APP},
    },
    core::{Interface, h},
};
use windows_numerics::{Vector2, Vector3};

use crate::{
    accessories,
    appearance::{self, Glass, Material},
    bluetooth,
    gfx::Gfx,
    mascot,
    media::{self, Control as MediaControl, Track},
    scene::Theme,
    tray,
    usage::{ActiveProviders, Monitor as UsageMonitor, Provider, Snapshot},
};

use controls::media_time;
use island::IslandGeometry;
use network_panel::{network_panel_height, wifi_list_height};
use paint::{rgba, usage_row_height};
pub use status_menu::StatusMenu;

// Logical pixels.
const HEIGHT: f32 = 28.0;
const SIDE_MARGIN: f32 = 14.0;
const ITEM_GAP: f32 = 16.0;
/// Left margin and spacing for the system-menu icon before the app's name,
/// tuned to match macOS's Apple menu spacing (issue #177).
const ICON_MARGIN: f32 = 24.0;
const ICON_PRESSED_INSET: f32 = 9.0;
/// The hollow circle before the app's name: its size, the thickness of its
/// line and the room after it.
const CIRCLE: f32 = 12.0;
const CIRCLE_LINE: f32 = 1.5;
const CIRCLE_GAP: f32 = 17.0;
/// The other looks' sizes: Windows' squares, with the room between them, and
/// the user's picture.
const SQUARES: f32 = 13.0;
const SQUARES_GAP: f32 = 1.0;
const MACOS: f32 = 15.0;
const PICTURE: f32 = 16.0;
/// Pixels read from the user's picture, enough for any scale.
const PICTURE_PIXELS: u32 = 64;
/// How long the icon takes to open or close, and how small it gets midway.
const ICON_MS: i64 = 260;
const ICON_DIP: f32 = 0.72;
/// Extra clickable room around an item.
const HIT_SLOP: f32 = 7.0;

const MEDIA_CHANGED: u32 = WM_APP + 28;
const TRAY_CHANGED: u32 = WM_APP + 52;
const TRAY_REGISTRY_CHANGED: u32 = WM_APP + 53;
const VOLUME_CAPTURE_LOST: u32 = WM_APP + 31;
const AUDIO_CHANGED: u32 = WM_APP + 32;
const AUDIO_TICK: u32 = WM_APP + 33;
const BLUETOOTH_CHANGED: u32 = WM_APP + 34;
const MUSIC_LEVELS_CHANGED: u32 = WM_APP + 54;
/// Posted by `timphop_shell::wifi` when what it knows of Wi-Fi changed.
const WIFI_CHANGED: u32 = WM_APP + 55;
const MUSIC_FOCUS_LOST: u32 = WM_APP + 35;
const VOLUME_TIMER: usize = 4;
const PROGRESS_TIMER: usize = 5;
/// The system monitor's samples (issue #64): every 2 s while it shows, and
/// a first one soon after it appears.
const MONITOR_TIMER: usize = 6;
const MONITOR_EVERY_MS: u32 = 2_000;
const MONITOR_FIRST_MS: u32 = 500;
/// Its two lines per column, smaller than the bar's text so both fit.
const MONITOR_FONT: f32 = 10.0;
/// How far each line reaches past the middle of the bar, in logical pixels.
const MONITOR_TUCK: f32 = 1.0;
const MONITOR_COLUMN_GAP: f32 = 8.0;
/// The network lost this long is worth a word from the mascot; shorter
/// drops (Wi-Fi roaming, a router restarting) say nothing.
const NETWORK_TIMER: usize = 7;
const OFFLINE_GRACE: Duration = Duration::from_secs(8);
/// A player between tracks (YouTube loading the next video, a browser tab
/// navigating) drops its media session for a second or two. The last track
/// stays shown that long, so Next and Previous keep the music popup open.
const TRACK_GAP_TIMER: usize = 8;
const TRACK_GAP: Duration = Duration::from_secs(4);
/// Brief dwell before hovering the notch/island expands its popup, so passing
/// through the top edge does not flash it open.
const ISLAND_HOVER_TIMER: usize = 9;
const ISLAND_HOVER_DELAY_MS: u32 = 150;
const PANEL_CLOSE_TIMER: usize = 10;
/// Keyboard layout switches via Alt+Shift / Win+Space do not reliably fire
/// `HSHELL_LANGUAGE` on Windows 11, and IME mode toggles ("KO:한" to "KO:A")
/// fire no layout event at all. While the bar is visible and shows a language
/// indicator, re-check on this timer and redraw only on change.
const INPUT_TIMER: usize = 11;
/// Rereads the Claude Code notices while one shows.
const NOTICE_TIMER: usize = 12;
const INPUT_EVERY_MS: u32 = 250;
/// Redraws the clock each second while Windows shows seconds in the taskbar
/// clock; the minute tick still does the rest.
const SECONDS_TIMER: usize = 13;
const PANEL_CLOSE_MS: u32 = 140;
const PANEL_CLOSE_FALLBACK_MS: u32 = PANEL_CLOSE_MS + 140;
const PANEL_CLOSE_DONE: u32 = WM_APP + 36;
const ACCESSORIES_CHANGED: u32 = WM_APP + 30;

const CLOCK_TIMER: usize = 1;
const POINTER_TIMER: usize = 2;
const POINTER_CHECK_MS: u32 = 100;
const HIDE_ANIMATION_TIMER: usize = 3;
const REVEAL_MS: u32 = 180;
const HIDE_MS: u32 = 130;
// Recovery only; normal completion comes from the compositor, not this timer.
const HIDE_FALLBACK_MS: u32 = HIDE_MS + 250;
const HIDE_ANIMATION_DONE: u32 = WM_APP + 29;
const ISLAND_SINGLE_WIDTH: f32 = 145.0;
const ISLAND_EXPANDED_WIDTH: f32 = 440.0;
const ISLAND_ROW_HEIGHT: f32 = 118.0;
const BUBBLE_VERTICAL_INSET: f32 = 2.5;
const BUBBLE_MUSIC_WIDTH: f32 = 164.0;
const BUBBLE_PROVIDER_WIDTH: f32 = 62.0;
const BUBBLE_USAGE_PADDING: f32 = 16.0;
const PANEL_GAP: f32 = 5.0;
/// The window's height at 100 % scale, whether a popup is open or not.
const WINDOW_HEIGHT: f32 = 620.0;
/// The card's first row: artwork, track, progress and transport.
const PLAYER_CARD_ROW: f32 = 84.0;
/// The whole card: that row, then the library, volume, shuffle and repeat.
const PLAYER_CARD_HEIGHT: f32 = 124.0;
const PLAYER_CARD_WIDTH: f32 = 430.0;
/// What the music library adds under either player while it is open.
const LIBRARY_HEIGHT: f32 = 248.0;
const NOTICE_WIDTH: f32 = 380.0;
const NOTICE_HEIGHT: f32 = 46.0;
/// Row the card adds to switch between players, when there are several.
const PLAYER_SOURCE_HEIGHT: f32 = 28.0;
const PANEL_RADIUS: f32 = 18.0;
const PANEL_SHADOW_MARGIN: f32 = 20.0;
const WM_POWERBROADCAST: u32 = 0x0218;
const WM_MOUSELEAVE: u32 = 0x02A3;
/// AppBar notifications need a message id; the bar ignores them.
const APPBAR_CALLBACK: u32 = WM_APP + 20;
/// Posted by the network watch; audio uses its own coalesced notification.
const STATUS_CHANGED: u32 = WM_APP + 21;
/// Posted by the bar to itself to update from the message loop.
const TICK: u32 = WM_APP + 22;
const USAGE_CHANGED: u32 = WM_APP + 23;
const DISMISS_ISLAND: u32 = WM_APP + 24;
/// Privacy activity or the user's taskbar preferences changed.
const REGISTRY_CHANGED: u32 = WM_APP + 25;
/// `wParam` of WM_SETTINGCHANGE when the work area changes, which every
/// AppBar reservation (the dock's, this bar's) causes.
const SPI_SETWORKAREA: usize = 0x002F;
/// A `TICK` is already posted.
static TICK_PENDING: AtomicBool = AtomicBool::new(false);
static AUDIO_TICK_PENDING: AtomicBool = AtomicBool::new(false);
/// Segoe Fluent Icons code points.
pub(crate) mod glyph {
    pub const ETHERNET: char = '\u{E839}';
    pub const OFFLINE: char = '\u{F384}';
    pub const AIRPLANE: char = '\u{E709}';
    pub const VOLUME: [char; 4] = ['\u{E992}', '\u{E993}', '\u{E994}', '\u{E995}'];
    pub const MUTE: char = '\u{E74F}';
    pub const SEARCH: char = '\u{E721}';
    pub const TASK_VIEW: char = '\u{E7C4}';
    pub const WIDGETS: char = '\u{F246}';
    /// The taskbar's "show hidden icons" arrow, pointing down: the icons open
    /// below a bar at the top of the screen.
    pub const HIDDEN_ICONS: char = '\u{E70D}';
    pub const MICROPHONE: char = '\u{E720}';
    pub const CAMERA: char = '\u{E722}';
    pub const MOUSE: char = '\u{E962}';
    pub const HEADSET: char = '\u{E95B}';
    pub const BLUETOOTH: char = '\u{E702}';
    /// The bell of the Windows 11 notification center ("Ringer").
    pub const NOTIFICATIONS: char = '\u{EA8F}';
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    /// The circle at the left end: the menu like macOS's Apple menu.
    SystemMenu,
    AccessoryIndicator,
    QuickSettings,
    Notifications,
    /// The clock: the user's own target, or the notification center.
    Clock,
    /// The battery: power settings.
    Power,
    /// The Wi-Fi, Ethernet or offline icon: the list of networks.
    Network,
    Sound,
    Search,
    TaskView,
    Widgets,
    HiddenIcons,
    TrayIcon(u64),
    InputLanguage,
    Microphone,
    Camera,
    Bluetooth,
    /// The system monitor: Task Manager, which lists what uses each.
    SystemMonitor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuBarWidgets {
    pub island_style: IslandStyle,
    /// Expand the music or AI usage island on hover (`Config::menu_bar_island_hover_expand`).
    pub island_hover_expand: bool,
    /// Recent output levels in the compact music trigger (`Config::menu_bar_music_visualizer`).
    pub music_visualizer: bool,
    /// The notification bell at the right end (`Config::menu_bar_notifications`).
    pub notifications: bool,
    /// CPU, memory and network speed (`Config::menu_bar_system_monitor`).
    pub system_monitor: bool,
    /// A circle before the app's name (`Config::menu_bar_circle`).
    pub circle: bool,
    /// The circle opens a menu (`Config::menu_bar_circle_menu`).
    pub circle_menu: bool,
    /// What it looks like (`Config::menu_bar_icon`).
    pub icon: MenuBarIcon,
    /// Takes the colour of the maximized window (`Config::menu_bar_window_tint`).
    pub window_tint: bool,
    /// Whether the island shows (`Config::menu_bar_island`).
    pub island: bool,
    pub island_position: IslandPosition,
    /// AI usage apart from the island (`Config::menu_bar_usage_separate`).
    pub usage_separate: bool,
    pub usage_position: IslandPosition,
    pub usage_grouping: UsageGrouping,
    pub usage_gauge: UsageGauge,
    /// `(between AIs, inside one)` set by hand; `None` lays them out alone.
    pub usage_spacing: Option<(u8, u8)>,
    pub player_style: PlayerStyle,
    /// Claude Code notices under the island.
    pub claude_notices: bool,
    pub island_merged: bool,
}

impl Default for MenuBarWidgets {
    fn default() -> Self {
        Self {
            island_style: IslandStyle::Notch,
            island_hover_expand: false,
            music_visualizer: false,
            notifications: false,
            system_monitor: false,
            circle: true,
            circle_menu: true,
            icon: MenuBarIcon::Ring,
            window_tint: false,
            island: true,
            island_position: IslandPosition::Auto,
            usage_separate: false,
            usage_position: IslandPosition::Auto,
            usage_grouping: UsageGrouping::Together,
            usage_gauge: UsageGauge::Classic,
            usage_spacing: None,
            player_style: PlayerStyle::Classic,
            claude_notices: false,
            island_merged: false,
        }
    }
}

/// Network, volume and taskbar buttons, read only when Windows reports a change.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Status {
    bluetooth_on: bool,
    network: Network,
    volume: Option<Volume>,
    buttons: TaskbarButtons,
    privacy: Privacy,
    battery_percentage: bool,
    clock_seconds: bool,
}

/// What the bar was last drawn for.
#[derive(Clone, PartialEq)]
struct Look {
    tray: tray::Snapshot,
    accessories: [Option<AccessoryReading>; 2],
    /// The system monitor's lines (see `MenuBar::monitor_lines`) while on.
    monitor: Option<[String; 4]>,
    language: Language,
    screen: RECT,
    scale: f32,
    /// The theme's material; `light` and `glass` are its other two halves
    /// (see `appearance::Look`).
    material: Material,
    light: bool,
    /// See `appearance::Look::glass`.
    glass: Glass,
    app_name: String,
    /// The colour of the maximized window under the bar, while tinting.
    tint: Option<[u8; 3]>,
    /// The app in front is on another display: its name shows dimmed here,
    /// as macOS does on the menu bars of the other displays.
    dim_app: bool,
    clock: String,
    /// The input language indicator, when more than one is installed.
    input: Option<String>,
    battery: Option<Battery>,
    status: Status,
    widgets: MenuBarWidgets,
    usage: Snapshot,
    usage_enabled: bool,
    active_providers: ActiveProviders,
    panel: Option<Island>,
    notice: Option<crate::claude::Notice>,
    usage_refreshing: bool,
    track: Option<Track>,
    library: media::LibrarySnapshot,
    library_open: bool,
    library_search: timphop_search::textfield::TextField,
    library_search_focused: bool,
    library_selected: Option<usize>,
    /// The button whose panel is open: it shows pressed.
    held: Option<Action>,
    /// The file of the user's picture, while one is loaded.
    picture: Option<String>,
    /// Wi-Fi, while the network menu shows its list of networks.
    wifi: Option<timphop_shell::wifi::Snapshot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AccessoryReading {
    kind: AccessoryKind,
    percent: Option<u8>,
}

/// How large each look of the icon is, in logical pixels.
const fn icon_side(icon: MenuBarIcon) -> f32 {
    match icon {
        MenuBarIcon::Ring => CIRCLE,
        MenuBarIcon::Windows => SQUARES,
        MenuBarIcon::Macos => MACOS,
        MenuBarIcon::Custom => PICTURE,
    }
}

const fn icon_time() -> TimeSpan {
    TimeSpan {
        Duration: ICON_MS * 10_000,
    }
}

/// Scales `visual` through `keys`: how far along, and how large.
fn animate_scale(c: &Compositor, visual: &Visual, keys: &[(f32, f32)]) -> Result<()> {
    let animation = c.CreateVector3KeyFrameAnimation()?;
    for &(at, scale) in keys {
        animation.InsertKeyFrame(at, Vector3::new(scale, scale, 1.0))?;
    }
    animation.SetDuration(icon_time())?;
    visual.StartAnimation(h!("Scale"), &animation)?;
    Ok(())
}

/// Behind a button whose panel is open.
fn pressed_fill(light: bool) -> Color {
    if light {
        rgba(0, 0, 0, 30)
    } else {
        rgba(255, 255, 255, 50)
    }
}

// Compare only visible readings: unrelated names/devices do not redraw the bar.
fn accessory_readings(snapshot: &AccessorySnapshot) -> [Option<AccessoryReading>; 2] {
    snapshot.compact().map(|device| {
        device.map(|device| AccessoryReading {
            kind: device.kind,
            percent: device.percent,
        })
    })
}

impl Look {
    fn popup_theme(&self) -> Theme {
        Theme::for_popup_look(appearance::Look {
            material: self.material,
            light: self.light,
            glass: self.glass,
        })
    }
    fn player_height(&self) -> f32 {
        match self.widgets.player_style {
            PlayerStyle::Card => {
                let several = self.track.as_ref().is_some_and(|t| t.players.len() > 1);
                PLAYER_CARD_HEIGHT + if several { PLAYER_SOURCE_HEIGHT } else { 0.0 }
            }
            PlayerStyle::Classic => 180.0,
        }
    }

    fn usage_content_height(&self) -> f32 {
        74.0 + Provider::ALL
            .into_iter()
            .filter(|provider| self.active_providers.has(*provider))
            .map(|provide