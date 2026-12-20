//! Building the bar's visuals from its look, and the island (notch or
//! bubbles) on it.

use anyhow::Result;
use timphop_config::{IslandPosition, IslandStyle, MenuBarIcon, PlayerStyle, UsageGauge};
use timphop_shell::{accessories::Kind as AccessoryKind, status::Network, system};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::{
    Foundation::TimeSpan,
    UI::Composition::{
        CompositionSpriteShape, CompositionSurfaceBrush, ContainerVisual, SpriteVisual,
        VisualCollection,
    },
    Win32::Foundation::RECT,
    core::{Interface, h},
};
use windows_numerics::{Vector2, Vector3};

use crate::{
    appearance,
    gfx::{Gfx, Ink, LabelBrush},
    scene::Theme,
};

use super::{
    Action, CIRCLE_GAP, CIRCLE_LINE, HEIGHT, HIT_SLOP, ICON_DIP, ICON_MARGIN, ICON_PRESSED_INSET,
    ISLAND_EXPANDED_WIDTH, ITEM_GAP, Island, IslandAction, IslandHit, Look, MONITOR_COLUMN_GAP,
    MONITOR_FONT, MONITOR_TUCK, MenuBar, PANEL_GAP, PANEL_RADIUS, PANEL_SHADOW_MARGIN,
    PLAYER_CARD_WIDTH, SIDE_MARGIN, SQUARES_GAP, Span, animate_scale,
    controls::{volume_popover_layout, volume_span_under},
    glyph, icon_side, icon_time,
    island::{
        IslandGeometry, bubble_panel_span, bubble_surface, bubble_trigger_layout,
        draw_bubble_player, draw_bubble_usage, draw_compact_player, draw_compact_usage,
        island_providers, island_surface, move_triggers, panel_span, popup_surface,
        prepare_bubble_music, prepare_notch_music_width, track_title, trigger_layout_sized,
    },
    merged::{MergedClip, Reveal, content_span, merged_span, merged_surface},
    network_panel::network_span_under,
    paint::{add_rounded_box, add_visual, retained_rounded_box, rgba},
    pressed_fill,
    usage_capsules::{draw_groups, draw_ring_usage, groups_width, resize_usage, usage_groups},
    window::{HitZones, set_hit_zones},
};

/// How far the app's name rises above the middle of the bar, in DIPs: the
/// letters sit about this low in their line box at the bar's 13 DIP size.
const NAME_LIFT: f32 = 1.2;
/// How long the grown notch takes to open.
const OPENING: Duration = Duration::from_millis(280);

impl MenuBar {
    /// The icon before the app's name, `side` pixels square, as it is while
    /// its menu is `open` or closed; if it `moves`, it gets there from the
    /// other state. The ring fills, Windows' squares turn, and all dip.
    fn menu_icon(
        &self,
        gfx: &Gfx,
        look: &Look,
        shown: MenuBarIcon,
        side: f32,
        open: bool,
        moves: bool,
    ) -> Result<ContainerVisual> {
        let c = &gfx.compositor;
        let scale = look.scale;
        let ink = if look.light {
            rgba(0, 0, 0, 220)
        } else {
            rgba(255, 255, 255, 240)
        };
        let middle = Vector3::new(side / 2.0, side / 2.0, 0.0);
        let icon = c.CreateContainerVisual()?;
        icon.SetSize(Vector2::new(side, side))?;
        icon.SetCenterPoint(middle)?;
        let parts = icon.Children()?;
        match shown {
            MenuBarIcon::Windows => {
                let gap = (SQUARES_GAP * scale).round().max(1.0);
                let square = ((side - gap) / 2.0).floor();
                for column in 0..2u8 {
                    for row in 0..2u8 {
                        add_rounded_box(
                            c,
                            &parts,
                            f32::from(column) * (square + gap),
                            f32::from(row) * (square + gap),
                            square,
                            square,
                            0.0,
                            ink,
                            None,
                        )?;
                    }
                }
                // A quarter turn lands on the same squares.
                if moves {
                    let turn = c.CreateScalarKeyFrameAnimation()?;
                    turn.InsertKeyFrame(0.0, if open { 0.0 } else { 90.0 })?;
                    turn.InsertKeyFrame(1.0, if open { 90.0 } else { 0.0 })?;
                    turn.SetDuration(icon_time())?;
                    icon.StartAnimation(h!("RotationAngleInDegrees"), &turn)?;
                }
            }
            MenuBarIcon::Macos => {
                let brush =
                    gfx.macos_icon_brush(side, if look.light { Ink::Dark } else { Ink::Light })?;
                add_visual(c, &parts, &brush.cast()?, 0.0, 0.0, side, side)?;
            }
            MenuBarIcon::Custom => {
                if let Some((_, image)) = &self.picture {
                    let brush = gfx.icon_brush(image, side as u32)?;
                    add_visual(c, &parts, &brush.cast()?, 0.0, 0.0, side, side)?;
                }
            }
            MenuBarIcon::Ring => {
                let line = CIRCLE_LINE * scale;
                let (ring, outline) = retained_rounded_box(
                    c,
