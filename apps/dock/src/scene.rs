//! Dock visual tree: shadow, glass, specular border, dividers, icons, indicators,
//! and labels. It is built once per configuration; only its elements move per frame.

#[cfg(test)]
#[path = "scene/material_tests.rs"]
mod material_tests;

use std::{cell::Cell, rc::Rc};

use anyhow::Result;
use timphop_core::{
    frame::{DockEdge, Frame as DockFrame},
    layout::{ItemKind, Layout, Rect},
    magnify::Magnified,
};
use windows::{
    Foundation::TimeSpan,
    UI::{
        Color,
        Composition::{
            AnimationIterationBehavior, CompositionBrush, CompositionColorSpace,
            CompositionRoundedRectangleGeometry, CompositionStretch, CompositionSurfaceBrush,
            ContainerVisual, ShapeVisual, SpriteVisual, Visual,
        },
    },
    core::{Interface, h},
};
use windows_numerics::{Vector2, Vector3};

use crate::{
    appearance::{Glass, Look, Material},
    gfx::{Gfx, LabelBrush},
};
use timphop_shell::{
    app_badges::Badge,
    icons::IconImage,
    taskband::{Progress, ProgressState},
};

#[derive(Clone, Copy, PartialEq)]
pub struct Theme {
    pub light: bool,
    /// Native DWM blur, translucent alpha without a host backdrop, or opaque.
    glass: Glass,
    tint: Color,
    /// A neutral, static optical coating; no capture, shader or animation loop.
    lens: bool,
    /// Shared text-panel tint over the native blurred backdrop,
    /// with a denser frosted preset and a lighter clear/liquid coating.
    panel_tint: Color,
    /// Top of the light that falls on the glass, fading by the middle.
    sheen: u8,
    /// The rim's brightness at its corners and sides (see `GlassSurface`).
    rim: [u8; 4],
    separator: Color,
    shadow: Color,
    indicator: Color,
}

/// Highlights at opposing edges and a quiet centre approximate curved glass.
/// These compositor stops are allocated only when a surface is built.
const LENS_COATING: [(f32, Color); 5] = [
    (0.0, rgba(255, 255, 255, 76)),
    (0.22, rgba(255, 255, 255, 12)),
    (0.48, rgba(255, 255, 255, 0)),
    (0.76, rgba(0, 0, 0, 24)),
    (1.0, rgba(255, 255, 255, 48)),
];

impl Theme {
    pub fn group_style(self) -> crate::gfx::GroupStyle {
        crate::gfx::GroupStyle {
            fill: self.tint,
            sheen: rgba(255, 255, 255, self.sheen),
            rim_top: rgba(255, 255, 255, self.rim[0]),
            rim_bottom: if self.light {
                rgba(0, 0, 0, 38)
            } else {
                rgba(255, 255, 255, self.rim[2])
            },
            slot: if self.light {
                rgba(0, 0, 0, 20)
            } else {
                rgba(255, 255, 255, 22)
            },
            ink: if self.light {
                rgba(20, 24, 30, 235)
            } else {
                rgba(245, 248, 252, 245)
            },
        }
    }
    /// With `Glass::Solid` (`Appearance::Auto` while Windows transparency is
    /// off or energy saver is on) the material is opaque. With
    /// `Glass::Translucent` (explicit themes without DWM host backdrop) it
    /// keeps its translucent finish without attaching a host backdrop brush.
    pub fn new(look: Look) -> Self {
        let Look {
            material,
            light,
            glass,
        } = look;
        let translucent = glass.is_translucent();
        let pick = |clear: Color, solid: Color| if translucent { clear } else { solid };
        let tint = match (material, light) {
            (Material::Standard, true) => pick(rgba(255, 255, 255, 46), rgba(226, 226, 228, 255)),
            (Material::Standard, false) => pick(rgba(28, 28, 30, 82), rgba(44, 44, 46, 255)),
            (Material::Frosted, true) => pick(rgba(250, 251, 253, 104), rgba(236, 238, 242, 255)),
            (Material::Frosted, false) => pick(rgba(34, 38, 46, 144), rgba(40, 44, 52, 255)),
            (Material::Clear, _) => pick(rgba(255, 255, 255, 14), rgba(38, 40, 46, 255)),
            (Material::LiquidGlass, true) => {
                pick(rgba(245, 249, 255, 36), rgba(230, 234, 240, 255))
            }
            (Material::LiquidGlass, false) => pick(rgba(22, 28, 38, 68), rgba(34, 40, 50, 255)),
        };
        let (sheen, rim) = match (material, light) {
            (Material::Standard, _) => (38, [150, 40, 30, 105]),
            (Material::Frosted, true) => (46, [190, 60, 50, 135]),
            (Material::Frosted, false) => (30, [115, 35, 28, 90]),
            // All the light is on the edge, like a lens.
            (Material::Clear, _) => (56, [235, 80, 60, 190]),
            (Material::LiquidGlass, _) if !translucent => (0, [100, 30, 25, 70]),
            (Material::LiquidGlass, true) => (76, [245, 95, 25, 220]),
            (Material::LiquidGlass, false) => (60, [220, 70, 20, 185]),
        };
        let panel_tint = match (material, light) {
            // A single translucent coating over the native blur. Do not add
            // another luminosity/tint layer: it makes these panels look solid.
            (Material::Standard, true) => pick(rgba(246, 246, 248, 140), tint),
            (Material::Standard, false) => pick(rgba(40, 40, 44, 128), tint),
            (Material::Frosted, true) => pick(rgba(246, 248, 252, 160), tint),
            (Material::Frosted, false) => pick(rgba(38, 42, 50, 148), tint),
            (Material::Clear, _) => pick(rgba(24, 24, 28, 112), tint),
            (Material::LiquidGlass, true) => pick(rgba(245, 249, 255, 132), tint),
            (Material::LiquidGlass, false) => pick(rgba(26, 32, 42, 120), tint),
        };
        Self {
            light,
            glass,
            tint,
            lens: material == Material::LiquidGlass && translucent,
            panel_tint,
            sheen,
            rim,
            separator: if light {
                rgba(0, 0, 0, 56)
            } else {
                rgba(255, 255, 255, 64)
            },
            shadow: if light {
                rgba(0, 0, 0, 56)
            } else {
                rgba(0, 0, 0, 96)
            },
            indicator: if light {
                rgba(0, 0, 0, 170)
            } else {
                rgba(255, 255, 255, 215)
            },
        }
    }

    /// The menu bar: the same material, a little denser so that the clock
    /// and the status items stay readable over any wallpaper.
    pub(crate) fn for_bar(look: Look) -> Self {
        let pick = |clear: Color, solid: Color| {
            if look.glass.is_translucent() {
                clear
            } else {
                solid
            }
        };
        let tint = match (look.material, look.light) {
            (Material::Standard, true) => pick(rgba(255, 255, 255, 110), rgba(236, 236, 238, 255)),
            (Material::Standard, false) => pick(rgba(24, 24, 26, 120), rgba(36, 36, 38, 255)),
            (Material::Frosted, true) => pick(rgba(250, 251, 253, 136), rgba(238, 240, 244, 255)),
            (Material::Frosted, false) => pick(rgba(28, 32, 40, 184), rgba(38, 42, 50, 255)),
            (Material::Clear, _) => pick(rgba(0, 0, 0, 38), rgba(30, 32, 38, 255)),
            (Material::LiquidGlass, true) => {
                pick(rgba(245, 249, 255, 112), rgba(236, 240, 246, 255))
            }
            (Material::LiquidGlass, false) => pick(rgba(22, 28, 38, 136), rgba(30, 36, 46, 255)),
        };
        Self {
            tint,
            ..Self::new(look)
        }
    }

    /// The bar in exactly the colour of the window under it: opaque and
    /// without coating, so the wallpaper cannot shade it unevenly.
    pub(crate) fn tinted(self, [r, g, b]: [u8; 3]) -> Self {
        Self {
            tint: rgba(r, g, b, 255),
            lens: false,
            ..self
        }
    }

    /// Brushes that fill a surface of this theme, bottom first: what is
    /// behind it (with glass), the tint, and an optional lens coating.
    pub(crate) fn fills(&self, gfx: &Gfx) -> Result<Vec<CompositionBrush>> {
        self.fills_on(gfx, DockEdge::Bottom)
    }

    fn fills_on(&self, gfx: &Gfx, edge: DockEdge) -> Result<Vec<CompositionBrush>> {
        let c = &gfx.compositor;
        // Leave room for GlassSurface's sheen too, so building it never grows
        // the buffer after adding the optional coating.
        let mut fills = Vec::with_capacity(4);
        if self.glass.has_backdrop() {
            fills.push(c.CreateHostBackdropBrush()?.cast()?);
        }
        fills.push(c.CreateColorBrushWithColor(self.tint)?.cast()?);
        if self.lens {
            let coating = c.CreateLinearGradientBrush()?;
            let (start, end) = reflection_axis(edge);
            coating.SetStartPoint(start)?;
            coating.SetEndPoint(end)?;
            let stops = coating.ColorStops()?;
            for (at, color) in LENS_COATING {
                stops.Append(&c.CreateColorGradientStopWithOffsetAndColor(at, color)?)?;
            }
            fills.push(coating.cast()?);
        }
        Ok(fills)
    }

    /// Inside the frame around the icon a dragged app would join.
    fn merge_fill(&self) -> Color {
        if self.light {
            rgba(255, 255, 255, 120)
        } else {
            rgba(255, 255, 255, 46)
        }
    }

    pub(crate) fn popup_fill(&self) -> Color {
        self.panel_tint
    }

    pub(crate) fn popup_border(&self) -> Color {
        if self.light {
            rgba(0, 0, 0, 34)
        } else {
            rgba(255, 255, 255, self.rim[1].max(36))
        }
    }

    pub(crate) fn has_backdrop(&self) -> bool {
        self.glass.has_backdrop()
    }

    pub(crate) fn lens_coating(&self, gfx: &Gfx) -> Result<Option<CompositionBrush>> {
        if !self.lens {
            return Ok(None);
        }
        let c = &gfx.compositor;
        let coating = c.CreateLinearGradientBrush()?;
        let (start, end) = reflection_axis(DockEdge::Bottom);
        coating.SetStartPoint(start)?;
        coating.SetEndPoint(end)?;
        let stops = coating.ColorStops()?;
        for (at, color) in LENS_COATING {
            stops.Append(&c.CreateColorGradientStopWithOffsetAndColor(at, color)?)?;
        }
        Ok(Some(coating.cast()?))
    }

    /// All custom popups share the owner's material and text-panel translucency.
    /// No second context-menu palette; Windows' solid fallback is preserved.
    pub(crate) fn for_popup_look(look: Look) -> Self {
        let theme = Self::new(look);
        Self {
            tint: theme.panel_tint,
            ..theme
        }
    }

    /// A fixed-size blurred panel using the owner's tint, coating and rim.
    pub fn panel(
        &self,
        gfx: &Gfx,
        size: Vector2,
        radius: f32,
        scale: f32,
    ) -> Result<ContainerVisual> {
        let stroke = scale.max(1.0);
        let panel = Self {
            tint: self.panel_tint,
            // Keep the native blur visible without a second milky coating.
            sheen: if self.lens { self.sheen } else { 0 },
            ..*self
        };
        let material = GlassSurface::build(gfx, panel, radius, stroke, DockEdge::Bottom)?;
        material.glass.SetSize(size)?;
        material.outline.SetSize(size)?;
        material.rim.SetSize(size)?;
        material
            .rim_geometry
            .SetSize(v2(size.X - stroke, size.Y - stroke))?;
        let root = gfx.compositor.CreateContainerVisual()?;
        root.SetSize(size)?;
        root.Children()?.InsertAtTop(&material.glass)?;
        root.Children()?.InsertAtTop(&material.rim)?;
        Ok(root)
    }
}

/// The material is shared so dock and preview panels follow the same theme
/// and opaque fallback when Windows transparency is disabled.
struct GlassSurface {
    glass: ContainerVisual,
    outline: CompositionRoundedRectangleGeometry,
    rim: ShapeVisual,
    rim_geometry: CompositionRoundedRectangleGeometry,
}

impl GlassSurface {
    fn build(gfx: &Gfx, theme: Theme, radius: f32, stroke: f32, edge: DockEdge) -> Result<Self> {
        let c = &gfx.compositor;
        let glass = c.CreateContainerVisual()?;
        let outline = c.CreateRoundedRectangleGeometry()?;
        outline.SetCornerRadius(v2(radius, radius))?;
        glass.SetClip(&c.CreateGeometricClipWithGeometry(&outline)?)?;

        let mut fills = theme.fills_on(gfx, edge)?;
        if theme.sheen > 0 {
            let sheen = c.CreateLinearGradientBrush()?;
            let (start, end) = reflection_axis(if theme.lens { edge } else { DockEdge::Bottom });
            sheen.SetStartPoint(start)?;
            sheen.SetEndPoint(end)?;
            let stops = sheen.ColorStops()?;
            stops.Append(&c.CreateColorGradientStopWithOffsetAndColor(
                0.0,
                rgba(255, 255, 255, theme.sheen),
            )?)?;
            let falloff = if theme.lens { 0.22 } else { 0.55 };
            stops.Append(
                &c.CreateColorGradientStopWithOffsetAndColor(falloff, rgba(255, 255, 255, 0))?,
            )?;
            fills.push(sheen.cast()?);
        }
        for brush in &fills {
            let fill = c.CreateSpriteVisual()?;
            fill.SetRelativeSizeAdjustment(v2(1.0, 1.0))?;
            fill.SetBrush(brush)?;
            glass.Children()?.InsertAtTop(&fill)?;
        }

        let rim_brush = c.CreateLinearGradientBrush()?;
        rim_brush.SetStartPoint(v2(0.0, 0.0))?;
        rim_brush.SetEndPoint(v2(1.0, 1.0))?;
        rim_brush.SetInterpolationSpace(CompositionColorSpace::RgbLinear)?;
        let stops = rim_brush.ColorStops()?;
        for (at, alpha) in [0.0, 0.35, 0.65, 1.0].into_iter().zip(theme.rim) {
            stops.Append(
                &c.CreateColorGradientStopWithOffsetAndColor(at, rgba(255, 255, 255, alpha))?,
            )?;
        }
        let rim_geometry = c.CreateRoundedRectangleGeometry()?;
        rim_geometry.SetOffset(v2(stroke / 2.0, stroke / 2.0))?;
        rim_geometry.SetCornerRadius(v2(radius - stroke / 2.0, radius - stroke / 2.0))?;
        let rim_shape = c.CreateSpriteShapeWithGeometry(&rim_geometry)?;
        rim_shape.SetStrokeBrush(&rim_brush)?;
        rim_shape.SetStrokeThickness(stroke)?;
        let rim = c.CreateShapeVisual()?;
        rim.Shapes()?.Append(&rim_shape)?;
        Ok(Self {
            glass,
            outline,
            rim,
            rim_geometry,
        })
    }
}

/// Outline of the icon a dragged app would join in a group.
const MERGE_ACCENT: Color = rgba(80, 150, 255, 230);

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color {
        A: a,
        R: r,
        G: g,
        B: b,
    }
}

fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

fn v3(x: f32, y: f32) -> Vector3 {
    Vector3 { X: x, Y: y, Z: 0.0 }
}

/// The highlight follows the dock's depth, even when its long axis is vertical.
fn reflection_axis(edge: DockEdge) -> (Vector2, Vector2) {
    match edge {
        DockEdge::Bottom => (v2(0.0, 0.0), v2(0.0, 1.0)),
        DockEdge::Left => (v2(1.0, 0.0), v2(0.0, 0.0)),
        DockEdge::Right => (v2(0.0, 0.0), v2(1.0, 0.0)),
    }
}

#[derive(Clone, Copy, Default)]
pub struct SlotContent<'a> {
    pub icon: Option<&'a CompositionSurfaceBrush>,
    pub label: Option<&'a LabelBrush>,
    pub running: bool,
    /// App icon shown in the corner of a minimized-window thumbnail.
    pub badge: Option<&'a CompositionSurfaceBrush>,
}

pub struct SceneInput<'a> {
    pub layout: &'a Layout,
    pub contents: &'a [SlotContent<'a>],
    pub theme: Theme,
    pub scale: f32,
    /// Where the resting dock sits in the visual window, and on which edge:
    /// every position the scene draws goes through it.
    pub frame: DockFrame,
    /// Shown above an icon dragged out of the dock.
    pub remove_label: Option<&'a LabelBrush>,
}

/// Diameter of the open-app indicator dot, in physical pixels.
pub(crate) fn indicator_size(scale: f32) -> f32 {
    (4.0 * scale).round()
}

/// Space between the open-app indicator dot and the outer edge of the dock glass.
fn indicator_edge_margin(scale: f32) -> f32 {
    (2.0 * scale).round()
}

/// Minimum screen-edge padding so the open-app dot sits cleanly inside the dock
/// glass with breathing room below icons, even in compact density or when a
/// crowded dock shrinks to fit the display.
pub(crate) fn indicator_gutter(scale: f32) -> f32 {
    3.0 * scale + indicator_size(scale) + indicator_edge_margin(scale)
}

/// Cross-axis position of the open-app dot in dock coordinates.
fn indicator_y(dock_height: f32, scale: f32) -> f32 {
    dock_height - indicator_size(scale) - indicator_edge_margin(scale)
}

/// App badge on a minimized-window thumbnail: side relative to the slot, and
/// how much of it lies inside the slot.
pub const BADGE_SIZE: f32 = 0.42;
pub const BADGE_INSIDE: f32 = 0.85;

/// A native attention request, deliberately without a fabricated unread count.
/// Its vector is allocated on first use and only transformed during animation.
pub(crate) struct AttentionBadge {
    pub(crate) visual: ShapeVisual,
    visible: bool,
}

impl AttentionBadge {
    pub(crate) fn new(gfx: &Gfx, theme: Theme) -> Result<Self> {
        let c = &gfx.compositor;
        let circle = c.CreateEllipseGeometry()?;
        circle.SetCenter(v2(0.5, 0.5))?;
        circle.SetRadius(v2(0.43, 0.43))?;
        let shape = c.CreateSpriteShapeWithGeometry(&circle)?;
        shape.SetFillBrush(&c.CreateColorBrushWithColor(if theme.light {
            rgba(255, 59, 48, 255)
        } else {
            rgba(255, 69, 58, 255)
        })?)?;
        shape.SetStrokeBrush(&c.CreateColorBrushWithColor(if theme.light {
            rgba(255, 255, 255, 245)
        } else {
            rgba(38, 38, 40, 245)
        })?)?;
        shape.SetStrokeThickness(0.12)?;
        let visual = c.CreateShapeVisual()?;
        visual.SetSize(v2(1.0, 1.0))?;
        visual.Shapes()?.Append(&shape)?;
        visual.SetIsVisible(false)?;
        Ok(Self {
            visual,
            visible: false,
        })
    }

    pub(crate) fn set_visible(&mut self, visible: bool) -> Result<()> {
        if self.visible != visible {
            self.visual.SetIsVisible(visible)?;
            self.visible = visible;
        }
        Ok(())
    }

    pub(crate) fn place(&self, icon: Rect, scale: f32, opacity: f32, snap: bool) -> Result<()> {
        if !self.visible {
            return Ok(());
        }
        let rect = attention_rect(icon, scale);
        let fit = |value: f32| if snap { value.round() } else { value };
        self.visual
            .SetScale(Vector3::new(fit(rect.width), fit(rect.height), 1.0))?;
        self.visual.SetOffset(v3(fit(rect.x), fit(rect.y)))?;
        self.visual.SetOpacity(opacity)?;
        Ok(())
    }
}

/// Where an app's own overlay icon goes (issue #65): its unread count or
/// status, at the top right of the dock icon as a macOS badge, a little
/// past its corner so it reads as on top of the icon.
fn overlay_rect(icon: Rect) -> Rect {
    let side = icon.width.min(icon.height) * 0.42;
    Rect {
        x: icon.x + icon.width - side * 0.85,
        y: icon.y - side * 0.15,
        width: side,
        height: side,
    }
}

/// Where an app's progress bar goes: across the bottom of its icon, inside
/// it, as macOS draws a download's.
fn progress_rect(icon: Rect, scale: f32) -> Rect {
    let width = icon.width * 0.78;
