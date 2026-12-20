//! The notch grown into its popup: one shape from the screen edge down,
//! styled with the menu bar's chosen theme.

use anyhow::Result;
use windows::{
    Foundation::TimeSpan,
    UI::Composition::{
        CompositionEasingFunction, CompositionRoundedRectangleGeometry, ContainerVisual,
        VisualCollection,
    },
    core::{Interface, h},
};
use windows_numerics::{Vector2, Vector3};

use crate::{gfx::Gfx, scene::Theme};

use super::{
    Look, Span,
    island::{IslandGeometry, island_shadow},
    paint::add_visual,
};

/// The curved shoulder at each side of the notch, which content stays out of.
const SHOULDER: f32 = 12.0;

/// As wide as the island or what the popup needs, whichever is more, centred
/// on the island and kept on the screen.
pub(super) fn merged_span(island: Span, content: f32, width: f32, scale: f32) -> Span {
    let wide = (content.max(island.width()) + 2.0 * (SHOULDER * scale).round()).min(width);
    let left = ((island.left + island.right - wide) / 2.0)
        .clamp(0.0, width - wide)
        .round();
    Span {
        left,
        right: left + wide.round(),
    }
