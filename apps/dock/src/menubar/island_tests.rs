use super::*;

#[test]
#[ignore = "Native Composition objects only; no visible window, player commands or audio capture"]
fn native_music_levels_update_existing_bars_without_rebuilding() -> Result<()> {
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    for scale in [1.0, 1.25, 1.5, 2.0] {
        for light in [false, true] {
            let root = gfx.compositor.CreateContainerVisual()?;
            let layers = root.Children()?;
            let bars = island::draw_music_visualizer(
                &gfx,
                &layers,
                IslandGeometry {
                    left: 0.0,
                    top: 0.0,
                    width: 214.0 * scale,
                    scale,
                    light,
                },
                10.0,
                28.0 * scale,
                true,
            )?;
            assert_eq!(layers.Count()?, 4);
            for _ in 0..100 {
                music_visualizer::paint_levels(&bars, [0, 8, 16, 32])?;
                for (bar, expected) in bars.iter().zip([0.2, 0.4, 0.6, 1.0]) {
                    assert!((bar.Scale()?.Y - expected).abs() < 0.0001);
                }
                music_visualizer::paint_levels(&bars, [0; 4])?;
            }
            assert_eq!(layers.Count()?, 4, "level events must not add visuals");
            for bar in &bars {
                assert_eq!(bar.Scale()?.Y, 0.2);
            }
        }
    }
    Ok(())
}

use anyhow::Result;
use timphop_config::{IslandStyle, Language};
use timphop_shell::{
    accessories::{Kind as AccessoryKind, Snapshot as AccessorySnapshot},
    status::{self, Network, TaskbarButtons, Volume},
    system::{self, Battery},
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use windows::{
    UI::Composition::ContainerVisual,
    Win32::{
        Foundation::{POINT, RECT},
        UI::WindowsAndMessaging::WM_TIMER,
    },
    core::Interface,
};

use crate::{
    appearance::{self, Material},
    gfx::{Gfx, Ink},
    mascot,
    media::{self, Track},
    scene::Theme,
    strings,
    usage::{self, ActiveProviders, Provider, ProviderUsage, State},
};

use super::{
    controls::{media_time, same_volume_indicator, volume_percent, volume_popover_layout},
    island::{
        IslandGeometry, available_panel, bubble_panel_span, bubble_trigger_layout,
        draw_compact_usage, island_providers, panel_span, popup_surface, toggle_panel,
        trigger_layout,
    },
    paint::{draw_usage_row, rgba},
    window::{HitZones, hit_zones, set_hit_zones},
};

#[test]
#[ignore = "Hidden compositor fixture; reads current tray icons without invoking them"]
fn native_tray_icons_build_their_own_click_zones() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, false, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    let start = Instant::now();
    while bar
        .tray
        .as_ref()
        .is_none_or(|t| t.snapshot().icons().is_empty())
        && start.elapsed() < Duration::from_secs(8)
    {
        std::thread::sleep(Duration::from_millis(20));
    }
    let snapshot = bar.tray.as_ref().context("tray worker")?.snapshot();
    anyhow::ensure!(
        !snapshot.icons().is_empty(),
        "no Windows-visible tray icons on this desktop"
    );
    let mut look = bar.look.clone().context("initial menu bar look")?;
    look.tray = snapshot.clone();
    for light in [false, true] {
        look.light = light;
        bar.apply_look(&gfx, look.clone())?;
        for icon in snapshot.icons() {
            let zones: Vec<_> = bar
                .zones
                .iter()
                .filter(|(_, _, a)| *a == Action::TrayIcon(icon.id))
                .collect();
            assert_eq!(zones.len(), 1);
            assert!(zones[0].1 > zones[0].0);
        }
        assert!(bar.zones.iter().any(|(_, _, a)| *a == Action::HiddenIcons));
        assert!(!bar.visible);
    }
    Ok(())
}

#[test]
fn each_bar_keeps_its_own_popup_clicks() {
    let laptop = HitZones {
        bar_top: 0,
        bar_bottom: 35,
        triggers: (700, 1200),
        usage: (0, 0),
        panel: (650, 1250),
        panel_bottom: 400,
        speaker: (0, 0),
    };
    let monitor = HitZones {
        bar_top: 0,
        bar_bottom: 28,
        triggers: (2650, 3050),
        usage: (0, 0),
        panel: (2600, 3100),
        panel_bottom: 330,
        speaker: (3600, 3620),
    };
    set_hit_zones(1, Some(laptop));
    set_hit_zones(2, Some(monitor));
    let at = |x, y| POINT { x, y };
    // In each bar's island, popup or speaker; not in the other's.
    assert!(hit_zones(1).keeps(at(900, 10)));
    assert!(hit_zones(1).keeps(at(900, 200)));
    assert!(!hit_zones(1).keeps(at(2800, 10)));
    assert!(hit_zones(2).keeps(at(2800, 200)));
    assert!(hit_zones(2).keeps(at(3610, 10)));
    assert!(!hit_zones(2).keeps(at(2800, 340)));
    // Below a bar and beside its popup, the pointer goes through.
    assert!(hit_zones(2).passes(2000, 30));
    assert!(!hit_zones(2).passes(2800, 30));
    assert!(!hit_zones(1).passes(500, 30));
    set_hit_zones(2, None);
    assert!(!hit_zones(2).keeps(at(2800, 10)));
    set_hit_zones(1, None);
}

#[test]
fn progress_coordinates_clamp_outside_the_track_and_ignore_invalid_input() {
    let span = Span {
        left: 20.0,
        right: 220.0,
    };
    assert_eq!(span.fraction(20.0), Some(0.0));
    assert_eq!(span.fraction(120.0), Some(0.5));
    assert_eq!(span.fraction(220.0), Some(1.0));
    assert_eq!(span.fraction(-100.0), Some(0.0));
    assert_eq!(span.fraction(500.0), Some(1.0));
    assert_eq!(span.fraction(f32::NAN), None);
    assert_eq!(Span::default().fraction(0.0), None);
}

#[test]
fn accepted_seek_keeps_its_preview_until_the_player_updates_its_timeline() {
    let track = Track::test_fixture();
    let gesture = SeekGesture {
        span: Span {
            left: 0.0,
            right: 100.0,
        },
        track: track.clone(),
        fraction: 0.8,
        pending: None,
    };
    assert!(!gesture.settled(Some(&track), None, Instant::now()));
    assert!(!gesture.settled(Some(&track), Some(true), Instant::now()));
    assert!(gesture.settled(Some(&track), Some(false), Instant::now()));
    let mut confirmed = track;
    confirmed.timeline = confirmed.timeline.map(|timeline| timeline.preview(0.8));
    assert!(gesture.settled(Some(&confirmed), Some(true), Instant::now()));
}

#[test]
#[ignore = "Hidden compositor fixture; synthetic media, no player commands or capture"]
fn native_progress_gesture_previews_commits_and_cancels_without_player_io() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    bar.audio = None;
    let track = Track::test_fixture();
    bar.media = Some(media::Watch::test_snapshot(track.clone()));
    let mut look = bar.look.clone().context("look")?;
    look.panel = Some(Island::Music);
    look.track = Some(track.clone());
    bar.build(&gfx, &look)?;
    bar.look = Some(look);
    bar.panel = Some(Island::Music);
    let span = bar
        .island_hits
        .iter()
        .find_map(|hit| match hit.action {
            IslandAction::Seek(span) => Some(span),
            _ => None,
        })
        .context("seek hit area")?;
    // Inject only test state; never capture the user's mouse or contact a player.
    bar.seek_gesture = Some(SeekGesture {
        span,
        track: track.clone(),
        fraction: 0.0,
        pending: None,
    });
    bar.move_progress(span.left + span.width() / 2.0);
    bar.progress_tick(&gfx)?;
    assert_eq!(
        bar.progress_controls
            .as_ref()
            .context("progress")?
            .elapsed_seconds,
        Some(120)
    );
    assert!(bar.release_progress(Some(span.right)));
    assert!(
        bar.seek_gesture
            .as_ref()
            .is_some_and(|gesture| gesture.pending.is_some())
    );
    bar.progress_tick(&gfx)?;
    assert_eq!(
        bar.progress_controls
            .as_ref()
            .context("progress")?
            .elapsed_seconds,
        Some(240)
    );
    // A pending result cannot leave a stuck preview, including on pause/rejection.
    if let Some(gesture) = &mut bar.seek_gesture {
        gesture.pending = Some((1, Instant::now()));
    }
    bar.progress_tick(&gfx)?;
    assert!(bar.seek_gesture.is_none());
    bar.seek_gesture = Some(SeekGesture {
        span,
        track,
        fraction: 0.7,
        pending: None,
    });
    assert!(bar.release_progress(None)); // Lost capture / Escape never commits.
    assert!(bar.seek_gesture.is_none());
    assert!(bar.release_progress(Some(span.left))); // Consume late mouse-up.
    assert!(!bar.release_progress(Some(span.left)));
    bar.set_visible(false)?;
    Ok(())
}

#[test]
#[ignore = "Hidden compositor fixture; synthetic preferences, no Windows settings writes"]
fn native_status_items_follow_windows_preferences_without_overrides() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    let mut look = bar.look.clone().context("initial look")?;
    look.screen = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    look.battery = Some(Battery {
        percent: 75,
        charging: false,
        saver: false,
    });
    look.accessories = [None, None];
    look.status.bluetooth_on = false;
    let mut battery_width = [0.0; 2];
    for mask in 0..16 {
        look.status.buttons = TaskbarButtons {
            search: mask & 1 != 0,
            task_view: mask & 2 != 0,
            widgets: mask & 4 != 0,
        };
        look.status.battery_percentage = mask & 8 != 0;
        bar.apply_look(&gfx, look.clone())?;
        for (action, on) in [
            (Action::Search, look.status.buttons.search),
            (Action::TaskView, look.status.buttons.task_view),
            (Action::Widgets, look.status.buttons.widgets),
        ] {
            assert_eq!(
                bar.zones.iter().filter(|(_, _, a)| *a == action).count(),
                usize::from(on)
            );
        }
        // The battery is the one Power zone. Its percentage must add
        // label width, without introducing another clickable control.
        let mut power = bar.zones.iter().filter(|(_, _, a)| *a == Action::Power);
        let battery = power.next().context("battery zone")?;
        assert!(power.next().is_none());
        battery_width[usize::from(look.status.battery_percentage)] = battery.1 - battery.0;
    }
    assert!(battery_width[1] > battery_width[0]);
    // No phantom battery or percentage on a desktop without a battery.
    look.battery = None;
    bar.apply_look(&gfx, look)?;
    let count = |action: Action| bar.zones.iter().filter(|(_, _, a)| *a == action).count();
    // Only the control center opens all of quick settings; the network
    // icon has its own list (issue #55).
    assert_eq!(count(Action::QuickSettings), 1);
    assert_eq!(count(Action::Network), 1);
    assert_eq!(count(Action::Power), 0);

    // The native registry handler reads the real Windows values without
    // replacing the media/provider snapshot or resetting the clock timer.
    bar.registry_changed(&gfx)?;
    let current = bar.look.as_ref().context("updated look")?;
    assert!(current.status.buttons == status::taskbar_buttons());
    assert_eq!(
        current.status.battery_percentage,
        status::battery_percentage_enabled()
    );
    Ok(())
}

#[test]
#[ignore = "Hidden compositor fixture; synthetic preferences, nothing is opened"]
fn native_notification_bell_takes_the_right_end_only_when_chosen() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    let mut look = bar.look.clone().context("initial look")?;
    look.screen = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    for notifications in [false, true, false] {
        look.widgets.notifications = notifications;
        bar.apply_look(&gfx, look.clone())?;
        // Zones are pushed from the right edge inward.
        let order: Vec<Action> = bar.zones.iter().map(|(_, _, a)| *a).collect();
        let expected: &[Action] = if notifications {
            &[Action::Notifications, Action::Clock, Action::QuickSettings]
        } else {
            &[Action::Clock, Action::QuickSettings]
        };
        assert_eq!(order.get(..expected.len()), Some(expected));
        assert_eq!(
            order
                .iter()
                .filter(|a| **a == Action::Notifications)
                .count(),
            usize::from(notifications)
        );
    }
    // The clock target is not drawn: choosing one keeps the same look.
    let drawn = bar.look.clone();
    bar.set_clock_target(Some("ms-clock:"));
    assert_eq!(bar.clock_target.as_deref(), Some("ms-clock:"));
    assert!(bar.look == drawn);
    bar.set_clock_target(None);
    assert_eq!(bar.clock_target, None);
    Ok(())
}

#[test]
#[ignore = "Hidden compositor fixture; synthetic network states"]
fn native_network_moments_wait_out_brief_drops_and_tell_once() -> Result<()> {
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, false, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    bar.cue = None;
    bar.online = None;
    let act = |bar: &mut MenuBar| bar.cue.take().map(|(act, _)| act);
    // The first reading is only the starting point.
    bar.status.network = Network::Ethernet;
    bar.watch_network();
    assert_eq!(act(&mut bar), None);
    // A brief drop says nothing.
    bar.status.network = Network::Offline;
    bar.watch_network();
    assert_eq!(act(&mut bar), None);
    bar.status.network = Network::Ethernet;
    bar.watch_network();
    assert_eq!(act(&mut bar), None);
    // Down for the grace period: told once.
    bar.status.network = Network::Offline;
    bar.watch_network();
    bar.offline_since = Some(Instant::now() - OFFLINE_GRACE);
    bar.watch_network();
    assert_eq!(act(&mut bar), Some(mascot::Act::Offline));
    bar.watch_network();
    assert_eq!(act(&mut bar), None);
    // Back: relief, also once.
    bar.status.network = Network::Ethernet;
    bar.watch_network();
    assert_eq!(act(&mut bar), Some(mascot::Act::Online));
    bar.watch_network();
    assert_eq!(act(&mut bar), None);
    // Airplane mode has no connection either: it is offline, not online.
    bar.status.network = Network::Airplane;
    bar.watch_network();
    assert_eq!(bar.online, Some(false));
    bar.status.network = Network::Ethernet;
    bar.watch_network();
    // A hidden bar hands the moment over without a point (the dock's).
    bar.cue = Some((mascot::Act::Online, 10));
    assert!(bar.take_cue().is_some_and(|(_, point)| point.is_none()));
    Ok(())
}

#[test]
#[ignore = "Hidden compositor fixture; synthetic coverage changes"]
fn native_intelligent_bar_hides_only_while_covered_and_reserves_nothing() -> Result<()> {
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, false, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    bar.set_visible(true)?;
    assert!(bar.reserved_strip().is_some());
    bar.set_smart_hide(true)?;
    // Intelligent: shown, but maximized windows get the whole screen.
    assert!(!bar.auto_hide && bar.reserved_strip().is_none());
    bar.set_covered(&gfx, true)?;
    assert!(bar.auto_hide);
    bar.set_covered(&gfx, false)?;
    assert!(!bar.auto_hide && !bar.revealed && bar.hide_until.is_none());
    // Automatically hide wins: coverage changes nothing.
    bar.set_auto_hide(true)?;
    bar.set_covered(&gfx, true)?;
    assert!(bar.auto_hide);
    bar.set_covered(&gfx, false)?;
    assert!(bar.auto_hide);
    // Back to intelligent while covered: hidden at once.
    bar.set_covered(&gfx, true)?;
    bar.set_auto_hide(false)?;
    assert!(bar.auto_hide);
    // Always visible: reserves its strip again and shows.
    bar.set_smart_hide(false)?;
    assert!(!bar.auto_hide && bar.reserved_strip().is_some());
    bar.set_visible(false)?;
    Ok(())
}

#[test]
#[ignore = "Hidden compositor fixture; synthetic monitor readings"]
fn native_system_monitor_sits_beside_the_app_name_and_samples_only_while_shown() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let widgets = MenuBarWidgets {
        system_monitor: true,
        ..MenuBarWidgets::default()
    };
    let mut bar = MenuBar::create(&gfx, false, false, false, widgets)?;
    bar.set_visible(false)?;
    // Hidden, nothing is sampled.
    assert!(bar.monitor.is_none());
    let mut look = bar.look.clone().context("initial look")?;
    look.screen = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    look.scale = 1.0;
    look.app_name = "Explorador de Windows".into();
    let title = gfx.text_brush_fitted(
        &look.app_name,
        look.scale,
        13.0,
        true,
        if look.light { Ink::Dark } else { Ink::Light },
        220.0_f32.min(1920.0 * 0.22),
    )?;
    let app_name_end = SIDE_MARGIN + title.width;
    let lines = |cpu: &str, down: &str| {
        [
            format!("CPU {cpu}"),
            "RAM 48%".to_owned(),
            "↑ 12 KB/s".to_owned(),
            format!("↓ {down}"),
        ]
    };
    let zone = |bar: &MenuBar| {
        bar.zones
            .iter()
            .find(|(_, _, action)| *action == Action::SystemMonitor)
            .map(|(left, right, _)| (*left, *right))
    };
    look.monitor = None;
    bar.apply_look(&gfx, look.clone())?;
    assert_eq!(zone(&bar), None);
    look.monitor = Some(lines("5%", "0 KB/s"));
    bar.apply_look(&gfx, look.clone())?;
    let narrow = zone(&bar).context("monitor zone")?;
    assert!(narrow.0 > app_name_end);
    assert!(narrow.1 < 1920.0 / 2.0);
    look.monitor = Some(lines("100%", "35,5 MB/s"));
    bar.apply_look(&gfx, look.clone())?;
    let wide = zone(&bar).context("monitor zone")?;
    assert!(wide.0 == narrow.0 && wide.1 > narrow.1);
    // Narrower digits again: the columns keep their widest size, so the
    // app title and island do not shift back and forth.
    look.monitor = Some(lines("5%", "0 KB/s"));
    bar.apply_look(&gfx, look)?;
    assert_eq!(zone(&bar), Some(wide));
    Ok(())
}

#[test]
#[ignore = "Hidden compositor fixture; synthetic volume, no audio writes"]
fn native_volume_slider_hangs_under_the_speaker_while_there_is_an_output() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    // SAFETY: All composition objects stay on this test's STA thread.
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    bar.audio = None;
    let volume = Volume {
        muted: false,
        level: 2,
        percent: 40,
    };
    bar.status.volume = Some(volume);
    let mut look = bar.look.clone().context("initial look")?;
    look.screen = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    look.track = None;
    look.status.volume = Some(volume);
    look.panel = Some(Island::Volume);
    bar.apply_look(&gfx, look.clone())?;
    assert_eq!(bar.panel, Some(Island::Volume));
    let (speaker_left, speaker_right, _) = *bar
        .zones
        .iter()
        .find(|(_, _, action)| *action == Action::Sound)
        .context("speaker zone")?;
    // The capsule hangs centred under the speaker, with its slider and mute.
    let center = (bar.panel_span.left + bar.panel_span.right) / 2.0;
    assert!(bar.panel_span.width() > 0.0);
    assert!(center > speaker_left && center < speaker_right);
    assert!(
        bar.island_hits
            .iter()
            .any(|hit| matches!(hit.action, IslandAction::Volume(_)))
    );
    assert!(
        bar.island_hits
            .iter()
            .any(|hit| matches!(hit.action, IslandAction::Mute))
    );
    assert!(bar.volume_controls.is_some());
    // Without an output there is nothing to slide: the panel closes.
    look.status.volume = None;
    bar.apply_look(&gfx, look.clone())?;
    assert_eq!(bar.panel, None);
    assert_eq!(bar.panel_span.width(), 0.0);

    // Through a real click on the speaker: it opens, a second one closes.
    // Clicks redraw from the real screen, so lay the bar out from it too.
    bar.status.volume = Some(volume);
    bar.refresh(&gfx)?;
    let (left, right, _) = *bar
        .zones
        .iter()
        .find(|(_, _, action)| *action == Action::Sound)
        .context("speaker zone")?;
    let x = (left + right) / 2.0;
    bar.click(&gfx, x, 10.0)?;
    assert_eq!(bar.panel, Some(Island::Volume));
    assert!(bar.panel_span.width() > 0.0);
    // Windows follows a click with a move: resting on the speaker, or
    // going down to the slider, keeps it open.
    bar.pointer_moved(&gfx, x, 10.0)?;
    let below = (bar.bounds.bottom - bar.bounds.top) as f32 + 4.0;
    bar.pointer_moved(&gfx, x, below)?;
    assert_eq!(bar.panel, Some(Island::Volume));
    bar.click(&gfx, x, 10.0)?;
    assert_eq!(bar.panel, None);
    // Moving away along the bar closes it, as the island's panels close.
    bar.click(&gfx, x, 10.0)?;
    assert_eq!(bar.panel, Some(Island::Volume));
    bar.pointer_moved(&gfx, (x - 300.0).max(0.0), 10.0)?;
    assert_eq!(bar.panel, None);
    Ok(())
}

#[test]
#[ignore = "Hidden compositor fixture; synthetic Bluetooth states, no hardware changes"]
fn native_bluetooth_indicator_appears_only_for_an_enabled_system_radio() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    bar.bluetooth = None;
    let mut look = bar.look.clone().context("initial look")?;
    look.screen = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    for on in [false, true, false] {
        look.status.bluetooth_on = on;
        bar.status.bluetooth_on = on;
        bar.apply_look(&gfx, look.clone())?;
        assert_eq!(
            bar.zones
                .iter()
                .filter(|(_, _, action)| *action == Action::Bluetooth)
                .count(),
            usize::from(on)
        );
    }
    // The native event handler updates the cached Look instead of running
    // provider/process scans or re-reading unrelated Windows preferences.
    look.status.bluetooth_on = true;
    bar.apply_look(&gfx, look)?;
    bar.bluetooth_changed(&gfx)?;
    assert!(
        !bar.zones
            .iter()
            .any(|(_, _, action)| *action == Action::Bluetooth)
    );
    Ok(())
}

#[test]
#[ignore = "Native popup layout/input regression; hidden window, no audio writes"]
fn native_popup_overflow_and_layout_changes_keep_input_in_sync() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    // SAFETY: All composition objects stay on this test's STA thread.
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    bar.audio = None;
    let mut look = bar.look.clone().context("initial look")?;
    look.screen = RECT {
        left: -1920,
        top: -768,
        right: 0,
        bottom: 0,
    };
    look.track = None;
    look.panel = Some(Island::Usage);
    look.usage_enabled = true;
    look.active_providers.0.fill(true);
    for provider in Provider::ALL {
        look.usage.providers[provider as usize] = ProviderUsage {
            state: State::Ready,
            windows: [300, 10_080]
                .into_iter()
                .map(|minutes| usage::Window {
                    label: None,
                    minutes,
                    used_percent: 30,
                    resets_at: None,
                })
                .collect(),
            fetched_at: Some(std::time::SystemTime::now()),
            local_account: None,
        };
    }
    let opencode = &mut look.usage.providers[Provider::OpenCode as usize];
    opencode.windows.push(usage::Window {
        label: None,
        minutes: 43_200,
        used_percent: 10,
        resets_at: None,
    });
    for style in [IslandStyle::Notch, IslandStyle::Bubble] {
        look.widgets.island_style = style;
        for scale in [1.0, 1.5, 2.0] {
            look.scale = scale;
            for light in [false, true] {
                look.light = light;
                bar.usage_scroll = 0.0;
                bar.build(&gfx, &look)?;
                assert!(bar.visual_height <= 769, "popup must fit a 768 px display");
                if scale == 1.0 {
                    assert!(bar.usage_viewport.is_none());
                    continue;
                }
                let viewport = bar
                    .usage_viewport
                    .as_ref()
                    .context("overflow needs a viewport")?;
                let bounds = viewport.bounds;
                let maximum = viewport.maximum;
                assert!(maximum > 0.0);
                let body = viewport.content.clone();
                let down = viewport.down.clone();
                let root = bar.surface.Children()?.First()?.Current()?;
                for _ in 0..20 {
                    assert!(bar.scroll_usage(48.0)?);
                }
                assert_eq!(bar.surface.Children()?.First()?.Current()?, root);
                assert_eq!(bar.usage_scroll, maximum);
                assert_eq!(body.Offset()?.Y, -(maximum * scale).round());
                assert_eq!(down.Opacity()?, 0.22);
                let up = bar
                    .island_hits
                    .iter()
                    .find(|hit| matches!(hit.action, IslandAction::ScrollUsage(-1)))
                    .context("scroll up button")?;
                let (left, top, right, bottom) = up.bounds;
                assert!(
                    left >= bounds.0 && top >= bounds.1 && right <= bounds.2 && bottom <= bounds.3
                );
                bar.click(&gfx, (left + right) / 2.0, (top + bottom) / 2.0)?;
                assert!(bar.usage_scroll < maximum);
                assert_eq!(bar.surface.Children()?.First()?.Current()?, root);
                assert!(bar.scroll_usage(-10_000.0)?);
                assert_eq!(bar.usage_scroll, 0.0);
            }
        }
    }
    // A busy refresh is not another active input target.
    look.usage_refreshing = true;
    bar.build(&gfx, &look)?;
    assert!(
        !bar.island_hits
            .iter()
            .any(|hit| matches!(hit.action, IslandAction::Refresh))
    );
    look.usage_refreshing = false;
    bar.scroll_usage(10_000.0)?;
    look.active_providers.0.fill(false);
    look.active_providers.0[Provider::Codex as usize] = true;
    bar.build(&gfx, &look)?;
    assert_eq!(bar.usage_scroll, 0.0); // A refresh that removes rows clamps the offset.
    assert!(bar.usage_viewport.is_none());

    look.panel = Some(Island::Music);
    look.track = Some(Track::test_fixture());
    bar.panel = look.panel;
    bar.status.volume = Some(Volume {
        level: 2,
        muted: false,
        percent: 50,
    });
    look.status = bar.status;
    bar.apply_look(&gfx, look.clone())?;
    bar.apply_volume_reading(
        &gfx,
        Some(Volume {
            level: 0,
            muted: true,
            percent: 0,
        }),
    )?;
    // Mute/glyph changes render the current snapshot; a full refresh would
    // replace this monitor and scan live processes/system status again.
    assert!(
        bar.look
            .as_ref()
            .is_some_and(|current| current.screen == look.screen
                && current.status.volume.is_some_and(|volume| volume.muted))
    );
    let span = bar
        .island_hits
        .iter()
        .find_map(|hit| match hit.action {
            IslandAction::Volume(span) => Some(span),
            _ => None,
        })
        .context("slider")?;
    bar.volume_drag = Some(span); // Never capture the user's mouse in a test.
    bar.queue_volume(span, 0.0, span.end);
    look.scale = 1.5;
    bar.apply_look(&gfx, look.clone())?;
    assert!(
        bar.volume_drag.is_none() && bar.pending_volume.is_none() && bar.volume_target.is_none()
    );
    assert!(bar.release_volume(Some((0.0, span.start)))?); // Late up must not activate another button.
    let span = bar
        .island_hits
        .iter()
        .find_map(|hit| match hit.action {
            IslandAction::Volume(span) => Some(span),
            _ => None,
        })
        .context("new slider")?;
    bar.volume_drag = Some(span);
    bar.queue_volume(span, 0.0, span.start);
    // Move the capsule by changing its anchor style, without changing the
    // monitor/DPI. A provider count can now leave the capsule in place.
    look.widgets.island_style = IslandStyle::Notch;
    bar.apply_look(&gfx, look.clone())?;
    assert!(bar.volume_drag.is_none() && bar.pending_volume.is_none());

    // A trigger that cannot fit must not leave a latent open popup.
    look.screen.right = look.screen.left + 160;
    bar.apply_look(&gfx, look.clone())?;
    assert!(bar.panel.is_none() && bar.look.as_ref().is_some_and(|look| look.panel.is_none()));
    let mut wide = bar.look.clone().context("crowded look")?;
    wide.screen.right = wide.screen.left + 1920;
    bar.apply_look(&gfx, wide)?;
    assert!(bar.panel_span.width() <= 0.0 && bar.usage_viewport.is_none());
    Ok(())
}

#[test]
fn vertical_volume_coordinates_increase_upwards_and_clamp_at_both_ends() {
    let span = VolumeTrack {
        start: 300.0,
        end: 100.0,
        across: 200.0,
        horizontal: false,
    };
    for (y, expected) in [
        (-100.0, 100),
        (100.0, 100),
        (200.0, 50),
        (299.0, 1),
        (300.0, 0),
        (500.0, 0),
        (f32::NAN, 0),
        (f32::INFINITY, 0),
    ] {
        assert_eq!(volume_percent(span, 0.0, y), expected);
    }
    assert_eq!(volume_percent(VolumeTrack::default(), 1.0, 1.0), 0);
}

#[test]
fn horizontal_volume_reads_x_left_to_right_and_ignores_y() {
    let span = VolumeTrack {
        start: 100.0,
        end: 300.0,
        across: 40.0,
        horizontal: true,
    };
    for (x, expected) in [
        (0.0, 0),
        (100.0, 0),
        (150.0, 25),
        (300.0, 100),
        (900.0, 100),
        (f32::NAN, 0),
    ] {
        assert_eq!(volume_percent(span, x, -500.0), expected);
    }
}

#[test]
fn volume_capsule_stays_beside_the_player_and_inside_each_screen_edge() {
    for scale in [1.0, 1.25, 1.5, 2.0] {
        for (left, right, width) in [
            (12.0, 372.0, 800.0),
            (428.0, 788.0, 800.0),
            (220.0, 580.0, 800.0),
            (12.0, 380.0, 392.0),
        ] {
            let (music, capsule) = volume_popover_layout(
                Span {
                    left: left * scale,
                    right: right * scale,
                },
                width * scale,
                scale,
            );
            assert!(music.left >= 0.0 && capsule.left >= 0.0);
            assert!(music.right <= width * scale && capsule.right <= width * scale);
            assert!(
                music.right < capsule.left || capsule.right < music.left,
                "never cover playback controls"
            );
            assert!(music.width() > capsule.width());
        }
    }
    let panel = Span {
        left: 428.0,
        right: 788.0,
    };
    let (music, capsule) = volume_popover_layout(panel, 800.0, 1.0);
    assert!(music == panel && capsule.right < music.left);
}

#[test]
fn playback_timestamps_include_hours_without_affecting_short_tracks() {
    for (seconds, expected) in [
        (0, "0:00"),
        (65, "1:05"),
        (3599, "59:59"),
        (3600, "1:00:00"),
        (3661, "1:01:01"),
    ] {
        assert_eq!(media_time(seconds), expected);
    }
}

#[test]
fn percentage_changes_keep_the_same_indicator_but_mute_and_device_changes_do_not() {
    let volume = Volume {
        level: 2,
        muted: false,
        percent: 40,
    };
    assert!(same_volume_indicator(
        Some(volume),
        Some(Volume {
            percent: 60,
            ..volume
        })
    ));
    assert!(!same_volume_indicator(
        Some(volume),
        Some(Volume {
            muted: true,
            ..volume
        })
    ));
    assert!(!same_volume_indicator(
        Some(volume),
        Some(Volume { level: 3, ..volume })
    ));
    assert!(!same_volume_indicator(Some(volume), None));
    assert!(!same_volume_indicator(None, Some(volume)));
}

#[test]
#[ignore = "Native compositor coverage; hidden test window, no audio writes"]
fn native_music_artwork_and_volume_fit_both_styles_and_release_drag_state() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    bar.audio = None; // This fixture can never change the user's audio.
    bar.status.volume = Some(Volume {
        level: 2,
        muted: false,
        percent: 42,
    });
    let mut look = bar.look.clone().context("initial look")?;
    look.status = bar.status;
    look.panel = Some(Island::Music);
    look.track = Some(Track::test_fixture());
    let track = look.track.as_mut().context("player selector fixture")?;
    track.player = 1;
    track.players = vec![
        media::Player {
            id: 1,
            name: "A very long player name · مشغل الموسيقى".into(),
            playing: true,
        },
        media::Player {
            id: 2,
            name: "Browser".into(),
            playing: false,
        },
        media::Player {
            id: 3,
            name: "Video".into(),
            playing: true,
        },
    ];
    for style in [IslandStyle::Notch, IslandStyle::Bubble] {
        look.widgets.island_style = style;
        for scale in [1.0, 1.25, 1.5, 2.0] {
            look.scale = scale;
            for (material, light, glass) in Material::ALL.into_iter().flat_map(|material| {
                [true, false].into_iter().flat_map(move |light| {
                    Glass::ALL
                        .into_iter()
                        .map(move |glass| (material, light, glass))
                })
            }) {
                look.material = material;
                look.light = light;
                look.glass = glass;
                bar.build(&gfx, &look)?;
                let selector: Vec<_> = bar
                    .island_hits
                    .iter()
                    .filter_map(|hit| {
                        if let IslandAction::Player(id) = hit.action {
                            Some((id, hit.bounds))
                        } else {
                            None
                        }
                    })
                    .collect();
                assert_eq!(
                    selector.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                    [3, 2]
                );
                for (_, (left, top, right, bottom)) in selector {
                    assert!(left >= bar.panel_span.left && right <= bar.panel_span.right);
                    assert!(
                        top >= (HEIGHT + PANEL_GAP) * scale
                            && bottom < (HEIGHT + PANEL_GAP + 46.0) * scale
                    );
                    assert!(!bar.island_hits.iter().any(|hit| {
                        matches!(hit.action, IslandAction::Media(_))
                            && hit.at((left + right) / 2.0, (top + bottom) / 2.0)
                    }));
                }
                assert!(bar.cover.is_some());
                assert!(bar.progress_controls.is_some());
                let transport: Vec<_> = bar
                    .island_hits
                    .iter()
                    .filter_map(|hit| match hit.action {
                        IslandAction::Media(control) => Some((control, hit.bounds)),
                        _ => None,
                    })
                    .collect();
                assert_eq!(
                    transport
                        .iter()
                        .map(|(control, _)| *control)
                        .collect::<Vec<_>>(),
                    [
                        MediaControl::Shuffle,
                        MediaControl::Previous,
                        MediaControl::PlayPause,
                        MediaControl::Next,
                        MediaControl::Repeat,
                    ]
                );
                for pair in transport.windows(2) {
                    assert!(pair[0].1.2 < pair[1].1.0);
                }
                let capsule = bar
                    .volume_controls
                    .as_ref()
                    .context("volume capsule should be visible with the player")?
                    .geometry;
                let progress = bar.progress_controls.as_ref().context("progress")?;
                assert_eq!(
                    progress.width,
                    progress.geometry.width - progress.geometry.px(52.0),
                    "the progress track keeps only a balanced right inset"
                );
                assert!(
                    progress.geometry.left + progress.geometry.width <= capsule.left
                        || progress.geometry.left >= capsule.left + capsule.width,
                    "the volume capsule stays beside the player"
                );
                let brush = bar.cover.as_ref().context("missing cover")?.1.clone();
                bar.build(&gfx, &look)?;
                assert_eq!(bar.cover.as_ref().context("cached cover")?.1, brush);
                let volume = bar
                    .island_hits
                    .iter()
                    .find(|hit| matches!(hit.action, IslandAction::Volume(_)))
                    .context("missing volume hit")?;
                let (left, top, right, bottom) = volume.bounds;
                assert!(left >= bar.panel_span.left && right <= bar.panel_span.right);
                assert!(
                    top >= HEIGHT * scale
                        && bottom <= (HEIGHT + PANEL_GAP + look.panel_height()) * scale + 1.0
                );
                let geometry = bar
                    .volume_controls
                    .as_ref()
                    .context("volume controls")?
                    .geometry;
                // Click the visible speaker's centre, not merely somewhere
                // inside an independently specified hit rectangle.
                let speaker = bar
                    .island_hits
                    .iter()
                    .find(|hit| {
                        hit.at(
                            geometry.left + geometry.width / 2.0,
                            geometry.top + geometry.px(155.0),
                        )
                    })
                    .context("speaker has no hit target")?;
                assert!(matches!(speaker.action, IslandAction::Mute));
                let slider = bar
                    .island_hits
                    .iter()
                    .find(|hit| hit.at((left + right) / 2.0, geometry.top + geometry.px(82.0)))
                    .context("slider has no hit target")?;
                assert!(matches!(slider.action, IslandAction::Volume(_)));
            }
        }
    }
    // Commit the synthetic player to input/cache state after the layout
    // matrix. build() alone does not update the open panel or cached Look.
    bar.apply_look(&gfx, look.clone())?;
    let image = Arc::new(timphop_shell::icons::IconImage {
        width: 8,
        height: 8,
        bgra: [20, 40, 80, 255].repeat(64),
    });
    look.track.as_mut().context("track")?.artwork = Some(image.clone());
    bar.build(&gfx, &look)?;
    assert!(bar.cover.as_ref().is_some_and(|(source, _)| match source {
        CoverKey::Artwork(source) => Arc::ptr_eq(source, &image),
        CoverKey::Gradient { .. } => false,
    }));
    // Compare the old full redraw path with retained updates without ever
    // writing the real audio endpoint. Tree identity is the regression
    // assertion; timings are informational, not a flaky speed threshold.
    let started = Instant::now();
    for step in 0..64 {
        bar.status.volume = Some(Volume {
            level: 2,
            muted: false,
            percent: 40 + step % 20,
        });
        look.status = bar.status;
        bar.build(&gfx, &look)?;
    }
    let full_redraw = started.elapsed();
    bar.look = Some(look.clone());
    let root = bar.surface.Children()?.First()?.Current()?;
    let mut update = look.track.clone().context("track for progress update")?;
    update.timeline = Track::test_fixture().timeline;
    bar.media = Some(media::Watch::test_snapshot(update));
    bar.media_changed(&gfx)?;
    assert_eq!(
        bar.surface.Children()?.First()?.Current()?,
        root,
        "position events retain the visual tree"
    );
    bar.visible = true; // The native window stays hidden throughout the fixture.
    bar.revealed = true;
    bar.sync_progress_watch();
    assert!(bar.progress_timer);
    bar.visible = false;
    bar.sync_progress_watch();
    assert!(
        !bar.progress_timer,
        "hidden popups must have no progress timer"
    );
    let started = Instant::now();
    for step in 0..64 {
        bar.apply_volume_reading(
            &gfx,
            Some(Volume {
                level: 2,
                muted: false,
                percent: 40 + step % 20,
            }),
        )?;
        assert_eq!(bar.surface.Children()?.First()?.Current()?, root);
        assert_eq!(
            bar.volume_controls
                .as_ref()
                .context("retained volume")?
                .label_percent,
            40 + step % 20
        );
    }
    eprintln!(
        "64 volume updates: full redraw {:?}, retained {:?} (no audio writes)",
        full_redraw,
        started.elapsed()
    );
    let span = VolumeTrack {
        start: 300.0,
        end: 100.0,
        across: 200.0,
        horizontal: false,
    };
    bar.volume_drag = Some(span); // No SetCapture in a test.
    bar.queue_volume(span, 0.0, 260.0);
    bar.pointer_moved(&gfx, 999.0, 140.0)?;
    let player = bar.surface.Children()?.First()?.Current()?;
    bar.refresh_backdrops(&gfx)?;
    assert_eq!(bar.surface.Children()?.First()?.Current()?, player);
    assert!(bar.volume_drag.is_some());
    assert_eq!(bar.pending_volume, Some(80));
    assert_eq!(
        bar.volume_controls
            .as_ref()
            .context("immediate percentage")?
            .label_percent,
        80
    );
    assert_eq!(
        bar.volume_controls
            .as_ref()
            .context("immediate fill")?
            .position_percent,
        Some(80)
    );
    let controls = bar.volume_controls.as_ref().context("vertical fill")?;
    assert!((controls.fill.Size()?.Y - controls.length * 0.8).abs() < 0.01);
    assert!(
        (controls.fill.Offset()?.Y + controls.fill.Size()?.Y - controls.length).abs() < 0.01,
        "fill stays attached to the bottom"
    );
    let value = controls.value.as_ref().context("capsule percentage")?;
    let label = value.Size()?;
    assert!((value.Offset()?.X + label.X / 2.0 - controls.geometry.width / 2.0).abs() < 0.01);
    // An endpoint acknowledgement must not drag the fill backwards while
    // a newer pointer target is still waiting for its coalesced write.
    bar.apply_volume_reading(
        &gfx,
        Some(Volume {
            level: 2,
            muted: false,
            percent: 50,
        }),
    )?;
    assert_eq!(
        bar.volume_controls
            .as_ref()
            .context("optimistic fill")?
            .position_percent,
        Some(80)
    );
    assert_eq!(bar.surface.Children()?.First()?.Current()?, root);
    assert!(bar.release_volume(Some((0.0, 300.0)))?);
    assert!(bar.pending_volume.is_none() && bar.volume_drag.is_none());
    assert!(!bar.release_volume(None)?);
    assert!(bar.release_volume(Some((0.0, 200.0)))?); // Late up after capture loss/timer.
    assert!(!bar.release_volume(Some((0.0, 200.0)))?);
    bar.status.volume = None;
    look.status = bar.status;
    // Wallpaper/DWM changes renew only the host sample. Cached content and
    // the open music popup remain intact when the theme itself is unchanged.
    bar.look = Some(look.clone());
    let previous_material = bar.surface.Children()?.First()?.Current()?;
    bar.refresh_backdrops(&gfx)?;
    assert!(bar.look.as_ref() == Some(&look));
    bar.apply_look(&gfx, look.clone())?;
    assert_eq!(
        bar.surface.Children()?.First()?.Current()?,
        previous_material
    );
    bar.build(&gfx, &look)?;
    assert!(
        !bar.island_hits
            .iter()
            .any(|hit| matches!(hit.action, IslandAction::Volume(_) | IslandAction::Mute))
    );
    let track = look.track.as_mut().context("track")?;
    track.timeline = None;
    track.players.truncate(1);
    bar.apply_look(&gfx, look)?;
    assert!(bar.progress_controls.is_none() && !bar.progress_timer);
    assert!(
        !bar.island_hits
            .iter()
            .any(|hit| matches!(hit.action, IslandAction::Player(_)))
    );
    Ok(())
}

#[test]
#[ignore = "Requires Windows composition; hidden window and no provider requests"]
fn opencode_only_measured_go_appears_in_both_island_styles() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    // SAFETY: The dispatcher and hidden composition objects belong to this thread.
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, false, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    let mut look = bar.look.clone().context("initial look")?;
    look.track = None;
    look.active_providers = ActiveProviders::default();
    look.active_providers.0[Provider::OpenCode as usize] = true;
    // Yesterday's saved quota is not evidence that Codex is running now.
    look.usage.providers[Provider::Codex as usize] = ProviderUsage {
        state: State::Ready,
        windows: vec![usage::Window {
            label: None,
            minutes: 300,
            used_percent: 42,
            resets_at: None,
        }],
        fetched_at: Some(std::time::SystemTime::now() - Duration::from_secs(24 * 60 * 60)),    label: None,
            minutes,
            used_percent: 15,
            resets_at: Some(chrono::Utc::now() + chrono::Duration::hours(2)),
        })
        .collect();
    for style in [IslandStyle::Notch, IslandStyle::Bubble] {
        look.widgets.island_style = style;
        for scale in [1.0, 1.25, 1.5, 2.0] {
            look.scale = scale;
            for (light, glass) in [true, false]
                .into_iter()
                .flat_map(|light| Glass::ALL.into_iter().map(move |glass| (light, glass)))
            {
                look.light = light;
                look.glass = glass;
                look.panel = Some(Island::Usage);
                look.usage_enabled = true;
                look.usage.providers[Provider::OpenCode as usize] = ProviderUsage::default();
                bar.apply_look(&gfx, look.clone())?;
                assert!(bar.island_hits.is_empty() && bar.panel.is_none());
                assert_eq!(bar.triggers_span.width(), 0.0);
                look.usage.providers[Provider::OpenCode as usize] = ProviderUsage {
                    state: State::Ready,
                    windows: quota.clone(),
                    fetched_at: Some(std::time::SystemTime::now()),
                    local_account: None,
                };
                bar.apply_look(&gfx, look.clone())?;
                let current = bar.look.as_ref().context("rendered Go")?;
                let providers = island_providers(current);
                assert_eq!(providers.len(), 1);
                assert!(providers.iter().all(|entry| entry.0 == Provider::OpenCode));
                assert_eq!(
                    current.panel_content_height(),
                    74.0 + ISLAND_ROW_HEIGHT + 26.0
                );
                assert!(bar.panel_span.width() > 0.0);
                assert!(
                    bar.island_hits
                        .iter()
                        .any(|hit| matches!(hit.action, IslandAction::Toggle(Island::Usage)))
                );
                assert!(
                    bar.island_hits
                        .iter()
                        .any(|hit| matches!(hit.action, IslandAction::Refresh))
                );
            }
        }
    }
    // Removing Go credentials/quota closes its open popup and removes the trigger.
    look.usage.providers[Provider::OpenCode as usize] = ProviderUsage {
        state: State::SignIn,
        ..ProviderUsage::default()
    };
    bar.apply_look(&gfx, look)?;
    assert!(bar.panel.is_none() && bar.panel_span.width() == 0.0);
    assert!(bar.island_hits.is_empty() && bar.usage_viewport.is_none());
    Ok(())
}

#[test]
#[ignore = "Requires Windows desktop composition; keeps the bar hidden"]
fn accessory_opt_out_blocks_startup_resume_and_retry() -> Result<()> {
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?
    };
    let gfx = Gfx::new()?;
    let mut bar = MenuBar::create(&gfx, false, true, true, MenuBarWidgets::default())?;
    bar.set_visible(false)?;
    assert!(!bar.accessories_enabled && bar.accessories.is_none());
    bar.restart_accessories(&gfx)?;
    bar.tick(&gfx)?;
    assert!(bar.accessories.is_none());
    bar.set_accessories_enabled(&gfx, true)?;
    assert!(bar.accessories.is_some());
    bar.set_accessories_enabled(&gfx, false)?;
    bar.accessory_retry_at = Instant::now() - Duration::from_secs(1);
    bar.restart_accessories(&gfx)?;
    bar.tick(&gfx)?;
    assert!(!bar.accessories_enabled && bar.accessories.is_none());
    assert!(
        bar.look
            .as_ref()
            .is_some_and(|look| look.accessories == [None, None])
    );
    Ok(())
}

#[test]
fn accessory_status_ignores_hidden_metadata_and_hides_incomplete_readings() {
    use timphop_shell::accessories::{Device, State};
    let mut snapshot = AccessorySnapshot {
        state: State::Ready,
        ..Default::default()
    };
    assert_eq!(accessory_readings(&snapshot), [None, None]);
    snapshot.devices = vec![
        Device {
            id: "mouse".into(),
            name: "Mouse".into(),
            kind: AccessoryKind::Mouse,
            percent: Some(0),
            conflicting: false,
            active_audio: false,
        },
        Device {
            id: "headset".into(),
            name: "Headset".into(),
            kind: AccessoryKind::Headset,
            percent: None,
            conflicting: false,
            active_audio: true,
        },
    ];
    let before = accessory_readings(&snapshot);
    assert!(before[0].is_some_and(|reading| reading.percent == Some(0)));
    assert!(before[1].is_some_and(|reading| reading.percent.is_none()));
    snapshot.devices[0].name = "New name".into();
    assert!(accessory_readings(&snapshot) == before);
    for state in [State::Loading, State::Unavailable] {
        snapshot.state = state;
        assert_eq!(accessory_readings(&snapshot), [None, None]);
    }
}

#[test]
#[ignore = "Requires Windows desktop composition; keeps the test bar hidden"]
fn accessory_indicators_render_without_controls_or_popups() -> Result<()> {
    use anyhow::Context;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    let _queue = unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
