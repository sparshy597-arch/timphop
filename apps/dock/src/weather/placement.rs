//! A fixed, non-magnifying item at the end of the Dock, inside its glass.
use timphop_config::DockWidget;
use timphop_core::{
    frame::{DockEdge, Frame},
    layout::{ItemKind, Layout, Metrics, Rect},
};
use windows::Win32::Foundation::RECT;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placement {
    pub bounds: RECT,
    pub compact: bool,
}

#[cfg(test)]
fn length(icon: f32, edge: DockEdge) -> f32 {
    card_length(DockWidget::Weather, icon, edge, false)
}

/// How long a card runs along the Dock. `compact` shortens the weather along
/// the bottom to its degrees and sky (#198); a side Dock is always compact.
pub fn card_length(widget: DockWidget, icon: f32, edge: DockEdge, compact: bool) -> f32 {
    icon * match (widget, edge.is_vertical()) {
        (DockWidget::Weather, true) => 2.2,
        // The full card's last 104 of 48 units, and its 12-unit margin.
        (DockWidget::Weather, false) if compact => 2.4,
        (DockWidget::Weather, false) => 4.0,
        (DockWidget::Clock, true) => 1.5,
        (DockWidget::Clock, false) => 2.2,
        (DockWidget::Unknown, _) => 0.0,
    }
}

/// The space between two cards, in icons.
const CARD_GAP: f32 = 0.2;

/// Each card's start and length along the run of `cards`, from its start.
pub fn card_spans(
    cards: &[DockWidget],
    icon: f32,
    edge: DockEdge,
    compact: bool,
) -> impl Iterator<Item = (DockWidget, f32, f32)> + '_ {
    cards.iter().scan(0.0, move |at, &widget| {
        let length = card_length(widget, icon, edge, compact);
        let start = *at;
        *at += length + CARD_GAP * icon;
        Some((widget, start, length))
    })
}

/// The length of the run of `cards`, gaps included.
pub fn cards_length(cards: &[DockWidget], icon: f32, edge: DockEdge, compact: bool) -> f32 {
    card_spans(cards, icon, edge, compact)
        .last()
        .map_or(0.0, |(_, start, length)| start + length)
}

/// Reserve space before fitting/centering the Dock. No artificial app slot is
/// inserted, so previews, pinning, keyboard selection and drag IDs stay intact.
#[cfg(test)]
pub fn reserve(layout: &mut Layout, metrics: &Metrics, edge: DockEdge) {
    reserve_cards(layout, metrics, edge, &[DockWidget::Weather], false);
}

/// `reserve`, for the run of `cards` at the Dock's end.
pub fn reserve_cards(
    layout: &mut Layout,
    metrics: &Metrics,
    edge: DockEdge,
    cards: &[DockWidget],
    compact: bool,
) {
    if cards.is_empty() {
        return;
    }
    layout.width += cards_length(cards, metrics.icon, edge, compact)
        + if layout.slots.is_empty() {
            0.0
        } else {
            metrics.gap
        };
}

/// Follow the same trailing edge and slide as the retained Dock glass. This
/// leaves the whole card inside its reserved space even when nearby icons grow.
#[cfg(test)]
pub fn place(
    frame: Frame,
    layout: &Layout,
    icon: f32,
    right: f32,
    slide: f32,
) -> Option<Placement> {
    let length = length(icon, frame.edge);
    place_card(frame, layout, icon, right, slide, (length, 0.0, length))
}

/// `place`, for one card of a run at the Dock's end: `(run, start, length)`
/// are the run's whole length, and where along it the card starts and how
/// long it is (`card_spans`).
pub fn place_card(
    frame: Frame,
    layout: &Layout,
    icon: f32,
    right: f32,
    slide: f32,
    (run, start, length): (f32, f32, f32),
) -> Option<Placement> {
    if !icon.is_finite()
        || icon < 1.0
        || !right.is_finite()
        || !slide.is_finite()
        || !start.is_finite()
        || length < 1.0
    {
        return None;
    }
    // Align with the app icon row and trailing end padding even when the
    // screen-edge side reserves extra room for running-app indicators.
    let padding = layout
        .slots
        .iter()
        .find(|slot| slot.kind == ItemKind::Icon)
        .map_or((layout.height - icon) / 2.0, |slot| slot.rect.y);
    let rect = frame.rect(Rect {
        x: right - padding - run + start,
        y: padding,
        width: length,
        height: icon,
    });
    let (dx, dy) = frame.outward(slide);
    Some(Placement {
        bounds: RECT {
            left: (rect.x + dx).round() as i32,
            top: (rect.y + dy).round() as i32,
            // Stable size through fractional spring positions: rounding each
            // end separately can cause a one-pixel rerasterization every frame.
            right: (rect.x + dx).round() as i32 + rect.width.round() as i32,
            bottom: (rect.y + dy).round() as i32 + rect.height.round() as i32,
        },
        compact: frame.edge.is_vertical(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timphop_core::{
        layout::{ItemKind, layout},
        magnify::{Magnifier, magnify},
    };

    #[test]
    fn compact_weather_is_shorter_only_along_the_bottom() {
        let icon = 48.0;
        let weather = |edge, compact| card_length(DockWidget::Weather, icon, edge, compact);
        assert!(weather(DockEdge::Bottom, true) < weather(DockEdge::Bottom, false) * 0.7);
        for edge in [DockEdge::Left, DockEdge::Right] {
            assert_eq!(weather(edge, true), weather(edge, false));
        }
        for edge in [DockEdge::Bottom, DockEdge::Left] {
            assert_eq!(
                card_length(DockWidget::Clock, icon, edge, true),
                card_length(DockWidget::Clock, icon, edge, false)
            );
        }
    }

    #[test]
    fn weather_only_dock_has_no_phantom_magnification() {
        let metrics = Metrics::DEFAULT;
        let mut dock = layout(&[], &metrics);
        reserve(&mut dock, &metrics, DockEdge::Bottom);
        for cursor in [0.0, dock.width / 2.0, dock.width] {
            let state = magnify(
                &dock,
                cursor,
                1.0,
                &Magnifier {
                    range: 210.0,
                    max_scale: 1.6,
                },
            );
            assert_eq!((state.left, state.right), (0.0, dock.width));
        }
    }
    #[test]
    fn weather_stays_inside_glass_without_overlapping_magnified_icons() -> Result<(), &'static str>
    {
        for scale in [0.6, 1.0, 1.25, 1.5, 2.0, 3.0] {
            for edge in [DockEdge::Bottom, DockEdge::Left, DockEdge::Right] {
                let metrics = Metrics::DEFAULT.scaled(scale);
                let mut dock = layout(&[ItemKind::Icon; 12], &metrics);
                let apps = dock.clone();
                reserve(&mut dock, &metrics, edge);
                assert_eq!(dock.elastic_width, apps.width);
                let frame = Frame::new(edge, (-2400.0, -1000.0), dock.height);
                let mag = Magnifier {
                    range: 210.0 * scale,
                    max_scale: 1.6,
                };
                for cursor in (0..dock.width as usize).step_by(11) {
                    let state = magnify(&dock, cursor as f32, 1.0, &mag);
                    let app_state = magnify(&apps, cursor as f32, 1.0, &mag);
                    assert_eq!(
                        state.rects, app_state.rects,
                        "a fixed card cannot stretch empty space or change app geometry"
                    );
                    assert_eq!(state.left, app_state.left);
                    assert!(
                        (state.right - app_state.right - (dock.width - apps.width)).abs() < 0.01
                    );
                    let tile_start = state.right - metrics.padding - length(metrics.icon, edge);
                    for rect in &state.rects {
                        assert!(rect.x + rect.width <= tile_start + 0.1);
                    }
                    let card = place(frame, &dock, metrics.icon, state.right, 0.0)
                        .ok_or("weather placement missing")?;
                    let resting = place(frame, &dock, metrics.icon, dock.width, 0.0)
                        .ok_or("resting weather placement missing")?;
                    assert_eq!(
                        card.bounds.right - card.bounds.left,
                        resting.bounds.right - resting.bounds.left
                    );
                    assert_eq!(
                        card.bounds.bottom - card.bounds.top,
                        resting.bounds.bottom - resting.bounds.top
