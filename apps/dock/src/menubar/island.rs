//! Geometry and drawing of the island's triggers and popups, shared by the
//! bar and its copies.

use anyhow::Result;
use windows::{
    UI::{
        Color,
        Composition::{
            CompositionBrush, CompositionSurfaceBrush, Compositor, ShapeVisual, SpriteVisual,
            VisualCollection,
        },
    },
    core::Interface,
};
use windows_numerics::{Vector2, Vector3};

use crate::{
    gfx::{Gfx, Ink, LabelBrush},
    mascot,
    media::Track,
    scene::Theme,
    strings,
    usage::{self, ActiveProviders, Provider, ProviderUsage, State},
};

use super::{
    BUBBLE_MUSIC_WIDTH, BUBBLE_PROVIDER_WIDTH, BUBBLE_USAGE_PADDING, BUBBLE_VERTICAL_INSET,
    ISLAND_SINGLE_WIDTH, Island, IslandAction, IslandHit, Look, Span,
    paint::{add_rounded_box, add_visual, rgba},
};

#[derive(Clone, Copy)]
pub(super) struct IslandGeometry {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) scale: f32,
    pub(super) light: bool,
}

impl IslandGeometry {
    pub(super) fn new(span: Span, top: f32, look: &Look) -> Self {
        Self {
            left: span.left,
            top,
            width: span.width(),
            scale: look.scale,
            light: look.light,
        }
    }

    pub(super) fn hit(
        self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        action: IslandAction,
    ) -> IslandHit {
        let left = self.left + x;
        let top = self.top + y;
        IslandHit {
            bounds: (left, top, left + width, top + height),
            action,
        }
    }

    pub(super) fn px(self, logical: f32) -> f32 {
        (logical * self.scale).round()
    }
    pub(super) fn ink(self) -> Ink {
        if self.light { Ink::Dark } else { Ink::Light }
    }
    pub(super) fn control_fill(self) -> Color {
        if self.light {
            rgba(0, 0, 0, 18)
        } else {
            rgba(255, 255, 255, 27)
        }
    }
    pub(super) fn border(self) -> Color {
        if self.light {
            rgba(35, 57, 83, 31)
        } else {
            rgba(223, 237, 255, 37)
        }
    }
}

pub(super) fn toggle_panel(open: Option<Island>, clicked: Island) -> Option<Island> {
    (open != Some(clicked)).then_some(clicked)
}

pub(super) fn available_panel(
    open: Option<Island>,
    music: bool,
    usage: bool,
    volume: bool,
) -> Option<Island> {
    open.filter(|island| match island {
        Island::Music => music,
        Island::Usage => usage,
        Island::Volume => volume,
        Island::Notice | Island::Network => true,
    })
}

#[cfg(test)]
pub(super) fn trigger_layout(
    bounds: Span,
    center: f32,
    scale: f32,
    music: bool,
    providers: usize,
) -> [(Island, Option<Span>); 2] {
    let px = |v: f32| (v * scale).round();
    trigger_layout_sized(bounds, center, scale, music.then(|| px(214.0)), providers)
}

pub(super) fn trigger_layout_sized(
    bounds: Span,
    center: f32,
    scale: f32,
    music_desired: Option<f32>,
    providers: usize,
) -> [(Island, Option<Span>); 2] {
    let px = |v: f32| (v * scale).round();
    let mut result = [(Island::Music, None), (Island::Usage, None)];
    let music = music_desired.is_some();
    let gap = if music && providers > 0 { px(8.0) } else { 0.0 };
    let music_width = music_desired
        .map(|w| w.clamp(px(92.0), px(214.0)))
        .unwrap_or(0.0);
    let usage_width = match providers {
        0 => 0.0,
        1 => px(ISLAND_SINGLE_WIDTH),
        count => px(134.0 * count as f32),
    };
    let total = music_width + usage_width;
    let available = (bounds.width() - gap).min(total);
    if total == 0.0 || available < px(if gap > 0.0 { 85.0 } else { 42.0 }) {
        return result;
    }
    let music_width = if gap > 0.0 {
