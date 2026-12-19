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
