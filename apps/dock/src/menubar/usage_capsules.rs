//! AI usage in capsules apart from the island, and the other ways to show
//! each plan's percentage.

use anyhow::Result;
use timphop_config::{IslandPosition, UsageGauge, UsageGrouping};
use timphop_shell::system;
use windows::{
    UI::{
        Color,
        Composition::{CompositionBrush, ContainerVisual, VisualCollection},
    },
    core::Interface,
};
use windows_numerics::Vector2;

use crate::{
    gfx::{Gfx, Ink},
    usage::{self, Provider},
};

use super::{
    BUBBLE_PROVIDER_WIDTH, BUBBLE_USAGE_PADDING, ISLAND_EXPANDED_WIDTH, Island, IslandAction,
    IslandHit, Look, MenuBar, PANEL_GAP, PANEL_RADIUS, Span,
    island::{
        IslandGeometry, IslandProvider, bubble_surface, draw_bubble_usage, island_providers,
        panel_span, popup_surface,
    },
    paint::{add_visual, rgba},
    render::animate_island_enter,
};

/// Space between two capsules, and between them and the island.
const CAPSULE_GAP: f32 = 6.0;

/// Where something `width` wide goes within `room`: at `ideal`, or beside
/// `taken`, on whichever side is closer to it. `None` if it does not fit.
fn place_beside(width: f32, room: Span, ideal: f32, taken: Option<Span>, gap: f32) -> Option<f32> {
    let last = room.right - width;
    if last < room.left {
        return None;
    }
    let ideal = ideal.clamp(room.left, last).round();
    let Some(taken) = taken else {
        return Some(ideal);
    };
    if ideal >= taken.right + gap || ideal + width <= taken.left - gap {
        return Some(ideal);
    }
    [taken.left - gap - width, taken.right + gap]
        .into_iter()
        .filter(|left| *left >= room.left && *left <= last)
        .min_by(|a, b| (a - ideal).abs().total_cmp(&(b - ideal).abs()))
        .map(f32::round)
}

/// Each plan's ring and percentage, without logos: the ring's colour says
/// which one it is.
pub(super) fn draw_ring_usage(
    gfx: &Gfx,
    content: &VisualCollection,
    geometry: IslandGeometry,
    height: f32,
    providers: &[IslandProvider<'_>],
) -> Result<Vec<(Provider, f32)>> {
    let px = |v| geometry.px(v);
    let inset = px(8.0);
    let gap = px(4.0);
    let slot = (geometry.width - 2.0 * inset) / providers.len().max(1) as f32;
    let mut anchors = Vec::with_capacity(providers.len());
    for (index, (provider, usage, accent)) in providers.iter().enumerate() {
        let slot_left = inset + index as f32 * slot;
        anchors.push((*provider, slot_left + slot / 2.0));
        let percent = usage.main_window().map(|window| window.used_percent);
        let ring = gfx.usage_ring(percent, geometry.scale, *accent)?;
        let label = gfx.text_brush_sized(
            &usage.compact_text(),
            geometry.scale,
            11.5,
            true,
            geometry.ink(),
        )?;
        let label = (ring.width + gap + label.width <= slot).then_some(label);
        let group = ring.width + label.as_ref().map_or(0.0, |text| gap + text.width);
        let start = (slot_left + ((slot - group) / 2.0).max(0.0)).round();
        add_visual(
            &gfx.compositor,
            content,
            &ring.brush.cast()?,
            start,
            ((height - ring.height) / 2.0).round(),
            ring.width,
            ring.height,
        )?;
        if let Some(label) = label {
            add_visual(
                &gfx.compositor,
                content,
                &label.brush.cast()?,
                start + ring.width + gap,
                ((height - label.height) / 2.0).round(),
                label.width,
                label.height,
            )?;
        }
    }
    Ok(anchors)
}

/// One piece of an AI's usage, with the space before it.
struct Part {
    brush: CompositionBrush,
    width: f32,
    height: f32,
    lead: f32,
}

/// Everything one AI shows, to be spaced by hand.
pub(super) struct UsageGroup {
    provider: Provider,
    parts: Vec<Part>,
}

impl UsageGroup {
    fn width(&self) -> f32 {
        self.parts.iter().map(|part| part.lead + part.width).sum()
    }
}

/// The pieces of each AI: its ring and percentage, or its logo and percentage,
/// followed by the ring in the notch. `inner` separates ring and percentage
/// (logo and percentage where there is no ring).
pub(super) fn usage_groups(
    gfx: &Gfx,
    look: &Look,
    providers: &[IslandProvider<'_>],
    notch: bool,
    inner: f32,
) -> Result<Vec<UsageGroup>> {
    let c = &gfx.compositor;
    let scale = look.scale;
    let px = |v: f32| (v * scale).round();
    let ink = if look.light { Ink::Dark } else { Ink::Light };
    let gauge = look.widgets.usage_gauge;
    let mut groups = Vec::with_capacity(providers.len());
    for (provider, usage, accent) in providers {
        let percent = usage.main_window().map(|window| window.used_percent);
        let ring = |lead: f32| -> Result<Part> {
            let ring = gfx.usage_ring(percent, scale, *accent)?;
            Ok(Part {
                brush: ring.brush.cast()?,
                width: ring.width,
                height: ring.height,
                lead,
            })
        };
        let mut parts = Vec::with_capacity(3);
        let mut lead = 0.0;
        if gauge == UsageGauge::Ring {
            parts.push(ring(0.0)?);
            lead = inner;
        } else if let Some(image) = usage::logo(*provider) {
            let size = px(if notch { 18.0 } else { 15.0 });
            let image = gfx.icon_brush(image, size as u32)?;
            let brush: CompositionBrush =
                if !matches!(provider, Provider::Claude | Provider::Gemini) && look.light {
                    let tinted = c.CreateMaskBrush()?;
                    tinted.SetMask(&image)?;
                    tinted.SetSource(&c.CreateColorBrushWithColor(rgba(27, 34, 45, 255))?)?;
                    tinted.cast()?
                } else {
                    image.cast()?
                };
            parts.push(Part {
                brush,
                width: size,
                height: size,
                lead: 0.0,
            });
            lead = if notch { px(7.0) } else { inner };
        }
        let label = gfx.text_brush_sized(&usage.compact_text(), scale, 11.5, true, ink)?;
        parts.push(Part {
            brush: label.brush.cast()?,
            width: label.width,
            height: label.height,
            lead,
        });
        if notch && gauge != UsageGauge::Ring && percent.is_some() {
            parts.push(ring(inner)?);
        }
        groups.push(UsageGroup {
            provider: *provider,
            parts,
        });
    }
    Ok(groups)
}

/// Width of the groups side by side, `between` apart.
pub(super) fn groups_width(groups: &[UsageGroup], between: f32) -> f32 {
    groups.iter().map(UsageGroup::width).sum::<f32>()
        + between * groups.len().saturating_sub(1) as f32
}

/// Draws the groups centred, closing the space between them if the bar has no
/// room for all of it.
pub(super) fn draw_groups(
    gfx: &Gfx,
    content: &VisualCollection,
    width: f32,
    height: f32,
    groups: &[UsageGroup],
    between: f32,
) -> Result<Vec<(Provider, f32)>> {
    let spaces = groups.len().saturating_sub(1) as f32;
    let spare = width - groups_width(groups, 0.0);
    let between = if spaces > 0.0 {
        between.min((spare / spaces).max(0.0))
    } else {
        0.0
    };
    let mut x = ((width - groups_width(groups, between)) / 2.0)
        .max(0.0)
        .round();
    let mut anchors = Vec::with_capacity(groups.len());
    for group in groups {
        anchors.push((group.provider, x + group.width() / 2.0));
        for part in &group.parts {
            x += part.lead;
            add_visual(
                &gfx.compositor,
                content,
                &part.brush,
                x.round(),
                ((height - part.height) / 2.0).round(),
                part.width,
                part.height,
            )?;
            x += part.width;
        }
        x += between;
    }
    Ok(anchors)
}

/// The same triggers with the usage `width` wide, capped so the island stays
/// within `max_total` and `draw_groups` can close the spacing instead of
/// overflowing the bar.
pub(super) fn resize_usage(
    mut triggers: [(Island, Option<Span>); 2],
    width: f32,
    max_total: f32,
) -> [(Island, Option<Span>); 2] {
    let prefix = match triggers {
        [(_, Some(music)), (_, Some(usage))] => (usage.left - music.left).max(0.0),
        _ => 0.0,
    };
    let clamped = width.min((max_total - prefix).max(0.0)).round();
    for (island, span) in &mut triggers {
        if *island == Island::Usage
            && let Some(span) = span
        {
            span.right = span.left + clamped;
        }
    }
    triggers
}

/// An outline just outside a capsule: a faint track, and over it the share
/// of the plan used, in its colour.
fn draw_border_gauge(
    gfx: &Gfx,
    content: &VisualCollection,
    geometry: IslandGeometry,
    height: f32,
    percent: Option<u8>,
    accent: Color,
) -> Result<()> {
    let c = &gfx.compositor;
    let stroke = (1.8 * geometry.scale).max(1.0);
    let size = Vector2::new(geometry.width + stroke, height + stroke);
    let visual = c.CreateShapeVisual()?;
    visual.SetSize(Vector2::new(size.X + stroke, size.Y + stroke))?;
    visual.SetOffset(windows_numerics::Vector3::new(-stroke, -stroke, 0.0))?;
    let outline = |color: Color, share: f32| -> Result<()> {
        let path = c.CreateRoundedRectangleGeometry()?;
        path.SetOffset(Vector2::new(stroke / 2.0, stroke / 2.0))?;
        path.SetSize(size)?;
        path.SetCornerRadius(Vector2::new(size.Y / 2.0, size.Y / 2.0))?;
        path.SetTrimEnd(share)?;
        let shape = c.CreateSpriteShapeWithGeometry(&path)?;
        shape.SetStrokeBrush(&c.CreateColorBrushWithColor(color)?)?;
        shape.SetStrokeThickness(stroke)?;
        visual.Shapes()?.Append(&shape)?;
        Ok(())
    };
    outline(geometry.border(), 1.0)?;
    if let Some(percent) = percent {
        outline(accent, f32::from(percent.min(100)) / 100.0)?;
    }
    content.InsertAtTop(&visual)?;
    Ok(())
}

impl MenuBar {
    /// The AI capsules, placed in `room` clear of the island, and their popup.
    pub(super) fn draw_separate_usage(
        &mut self,
        gfx: &Gfx,
        look: &Look,
        layers: &VisualCollection,
        width: f32,
        bar_height: f32,
        room: Span,
    ) -> Result<()> {
        let px = |logical: f32| (logical * look.scale).round();
        let providers = island_providers(look);
        if providers.is_empty() {
            return Ok(());
        }
        let each = look.widgets.usage_grouping == UsageGrouping::Capsules;
        let per_capsule = if each { 1 } else { providers.len() };
        let (between, groups) = match look.widgets.usage_spacing {
            Some((between, inner)) => {
                let inner = px(inner.into());
                let groups = usage_groups(gfx, look, &providers, false, inner)?;
                (Some(px(between.into())), groups)
            }
            None => (None, Vec::new()),
        };
        let widths: Vec<f32> = providers
            .chunks(per_capsule)
            .enumerate()
            .map(|(index, chunk)| match between {
                Some(between) => {
                    let first = index * per_capsule;
