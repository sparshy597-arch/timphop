//! Three controlled curls: cached art and compositor keyframes, no frame timer.
use super::{Character, Face, Gfx, sprite, workout_image};
use anyhow::Result;
use std::time::Duration;
use windows::{
    Foundation::TimeSpan,
    UI::{
        Color,
        Composition::{ContainerVisual, ShapeVisual, SpriteVisual, Visual},
    },
    core::{HSTRING, Interface},
};
use windows_numerics::{Vector2, Vector3};

pub const DURATION: Duration = Duration::from_millis(6600);

#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub body_y: f32,
    pub body_scale: f32,
    pub bar_y: f32,
    pub lift: f32,
    pub face: usize,
    pub alpha: f32,
}

/// Landmarks are in each sprite's own cell grid. Head/ear/hat height is
/// unrelated to where a torso can hold a bar, especially in the girl and Santa.
#[derive(Clone, Copy)]
pub(crate) struct Rig {
    pub size: (f32, f32),
    pub center: f32,
    pub shoulders: [Vector2; 2],
    pub grips: [f32; 2],
    pub low: f32,
    pub high: f32,
    pub bar_size: (f32, f32),
    pub thickness: f32,
}

impl Rig {
    pub fn new(character: Character, size: (f32, f32), room: f32) -> Self {
        let (columns, rows) = super::cells(character);
        let (sx, sy) = (size.0 / columns as f32, size.1 / rows as f32);
        let (center, shoulders, grips, low, high, width, plate, arm) = match character {
            Character::Crab => (
                11.0,
                [(4.0, 9.2), (18.0, 9.2)],
                [7.0, 15.0],
                13.0,
                10.9,
                28.0,
                3.6,
                0.9,
            ),
            Character::Cat => (
                11.5,
                [(6.2, 13.7), (17.0, 13.7)],
                [7.3, 15.7],
                16.4,
                15.5,
                29.0,
                4.5,
                0.9,
            ),
            Character::Fox => (
                11.5,
                [(6.0, 14.0), (17.0, 14.0)],
                [7.0, 16.0],
                19.2,
                15.8,
                30.0,
                5.0,
                0.95,
            ),
            Character::Capybara => (
                12.0,
                [(3.5, 14.0), (20.0, 14.1)],
                [6.0, 18.0],
                18.2,
                15.6,
                31.0,
                4.8,
                1.0,
            ),
            Character::Mochi => (
                11.5,
                [(4.0, 10.2), (19.0, 10.2)],
                [7.0, 16.0],
                12.8,
                11.5,
                29.0,
                3.8,
                0.9,
            ),
            Character::Girl => (
                13.0,
                [(7.0, 20.5), (18.8, 20.5)],
                [9.0, 17.0],
                23.6,
                21.8,
                30.0,
                4.0,
                0.85,
            ),
            Character::Santa => (
                12.0,
                [(6.0, 23.0), (18.0, 23.0)],
                [7.5, 16.5],
                26.6,
                24.7,
                31.0,
                4.2,
                1.0,
            ),
        };
        let center = center * sx;
        let thickness = (arm * sy).max(1.5);
        // A narrow Dock must contain both the sprite and its asymmetrical bar.
        let margin = (room - size.0).max(0.0);
        let width = (width * sx)
            .min(room)
            .min(2.0 * (center.min(size.0 - center) + margin))
            .floor();
        let palm = thickness * 0.675 + 0.1;
        let grip_left = center - width * 0.265 + palm;
        let grip_right = center + width * 0.265 - palm;
        let plate_height = (plate * sy).round().max(3.0);
        let low = (low * sy).min(size.1 - plate_height / 2.0);
        Self {
            size,
            center,
            shoulders: shoulders.map(|(x, y)| Vector2::new(x * sx, y * sy)),
            grips: grips.map(|x| (x * sx).clamp(grip_left, grip_right)),
            low,
            high: (high * sy).min(low),
            bar_size: (width, plate_height),
            thickness,
        }
    }

    pub fn pose(self, time: f32) -> Pose {
        let phase = ((time - 0.08) / 0.80).clamp(0.0, 1.0) * 3.0;
        let lift = (0.5 - 0.5 * (phase * std::f32::consts::TAU).cos()).max(0.0);
        let alpha = (time / 0.06).min((1.0 - time) / 0.07).clamp(0.0, 1.0);
        let squat = (1.0 - lift) * 0.045 * alpha;
        Pose {
            body_y: self.size.1 * squat,
            body_scale: 1.0 - squat,
            bar_y: self.low + (self.high - self.low) * lift,
            lift,
            alpha,
            face: if time > 0.90 {
                2
            } else if lift > 0.3 {
                1
            } else {
                0
            },
        }
    }

    pub fn limb(self, pose: Pose, index: usize) -> (Vector3, f32, f32) {
        let side = index / 2;
        let shoulder = self.shoulders[side];
        // The attachment follows exactly the body's feet-anchored squat.
        let shoulder = Vector2::new(shoulder.X, shoulder.Y * pose.body_scale + pose.body_y);
        let outward = if side == 0 { -1.0 } else { 1.0 };
        let elbow = Vector2::new(
            shoulder.X + outward * self.thickness * 0.8,
            self.low * 0.75 + self.high * 0.25 - pose.lift * self.thickness * 0.15,
        );
        let hand = Vector2::new(self.grips[side], pose.bar_y);
        let (a, b) = if index.is_multiple_of(2) {
            (shoulder, elbow)
        } else {
            (elbow, hand)
        };
        let (dx, dy) = (b.X - a.X, b.Y - a.Y);
        (
            Vector3::new(a.X, a.Y, 0.0),
            (-dx).atan2(dy).to_degrees(),
            dx.hypot(dy) / 10.0,
        )
    }

    pub fn hand(self, pose: Pose, side: usize) -> Vector3 {
        Vector3::new(self.grips[side], pose.bar_y - self.thickness * 0.6, 0.0)
    }

    pub fn bar(self, pose: Pose) -> Vector3 {
        Vector3::new(
            self.center - self.bar_size.0 / 2.0,
            pose.bar_y - self.bar_size.1 / 2.0,
            0.0,
        )
    }

    pub fn insets(self) -> (f32, f32) {
        (
            (self.bar_size.0 / 2.0 - self.center).max(0.0),
            (self.center + self.bar_size.0 / 2.0 - self.size.0).max(0.0),
        )
    }
}

pub(crate) fn hand_color(character: Character) -> Color {
    let (r, g, b) = match character {
        Character::Crab => (232, 116, 64),
        Character::Cat => (246, 170, 78),
        Character::Fox => (238, 112, 38),
        Character::Capybara => (226, 150, 86),
        Character::Mochi => (246, 245, 252),
        Character::Girl => (255, 228, 210),
        Character::Santa => (255, 182, 122),
    };
    Color {
        A: 255,
        R: r,
        G: g,
        B: b,
    }
}

pub struct Workout {
    pub root: ContainerVisual,
    body: ContainerVisual,
    faces: [SpriteVisual; 3],
    arms: [ShapeVisual; 4],
    hands: [ShapeVisual; 2],
    bar: SpriteVisual,
    pub rig: Rig,
}

impl Workout {
    pub fn new(
        gfx: &Gfx,
        character: Character,
        size: (f32, f32),
        cell: u32,
        room: f32,
    ) -> Result<Self> {
        let rig = Rig::new(character, size, room);
        let c = &gfx.compositor;
        let root = c.CreateContainerVisual()?;
        root.SetSize(Vector2::new(size.0, size.1))?;
        root.SetOpacity(0.0)?;
        let body = c.CreateContainerVisual()?;
        root.Children()?.InsertAtTop(&body)?;
        let faces = [Face::Neutral, Face::Sleep, Face::Happy].map(|face| {
            let image = workout_image(character, face, cell);
            let image = if (image.width, image.height) == (size.0 as u32, size.1 as u32) {
                image
            } else {
                super::shrink(
                    &workout_image(character, face, 8),
                    size.0 as u32,
                    size.1 as u32,
                )
            };
            let visual = sprite(gfx, &image)?;
            body.Children()?.InsertAtTop(&visual)?;
            Ok::<_, anyhow::Error>(visual)
        });
        let [a, b, d] = faces;
        let faces = [a?, b?, d?];
        let color = hand_color(character);
        let thickness = rig.thickness;
        let capsule = |width: f32, height: f32, jointed: bool| -> Result<ShapeVisual> {
            let visual = c.CreateShapeVisual()?;
            let geometry = c.CreateRoundedRectangleGeometry()?;
            geometry.SetSize(Vector2::new(
                width,
                height + if jointed { width } else { 0.0 },
            ))?;
            if jointed {
                // Round caps meet at the shoulder, elbow and palm landmarks.
                geometry.SetOffset(Vector2::new(0.0, -width / 2.0))?;
            }
            geometry.SetCornerRadius(Vector2::new(width / 2.0, width / 2.0))?;
            let shape = c.CreateSpriteShapeWithGeometry(&geometry)?;
            shape.SetFillBrush(&c.CreateColorBrushWithColor(color)?)?;
            let outline = Color {
                A: 220,
                R: 63,
                G: 38,
                B: 35,
            };
            shape.SetStrokeBrush(&c.CreateColorBrushWithColor(outline)?)?;
            shape.SetStrokeThickness((thickness * 0.20).max(0.6))?;
            visual.Shapes()?.Append(&shape)?;
            visual.SetSize(Vector2::new(width, height))?;
            visual.SetAnchorPoint(Vector2::new(0.5, 0.0))?;
            visual.SetCenterPoint(Vector3::new(width / 2.0, 0.0, 0.0))?;
            root.Children()?.InsertAtTop(&visual)?;
            Ok(visual)
        };
        let arms = [
            capsule(thickness, 10.0, true)?,
            capsule(thickness, 10.0, true)?,
            capsule(thickness, 10.0, true)?,
            capsule(thickness, 10.0, true)?,
        ];
        let bar_size = rig.bar_size;
        let bar = c.CreateSpriteVisual()?;
        bar.SetBrush(&gfx.barbell_brush(bar_size.0 as u32, bar_size.1 as u32)?)?;
        bar.SetSize(Vector2::new(bar_size.0, bar_size.1))?;
        root.Children()?.InsertAtTop(&bar)?;
        let hands = [
            capsule(thickness * 1.35, thickness * 1.20, false)?,
            capsule(thickness * 1.35, thickness * 1.20, false)?,
        ];
        Ok(Self {
            root,
            body,
            faces,
            arms,
            hands,
            bar,
            rig,
        })
    }

    pub fn start(&self, gfx: &Gfx) -> Result<()> {
        let frames: Vec<_> = (0..=120)
            .map(|i| {
                let t = i as f32 / 120.0;
                (t, self.rig.pose(t))
            })
            .collect();
        let time = TimeSpan {
            Duration: DURATION.as_micros() as i64 * 10,
        };
        let vector =
            |visual: &Visual, property: &str, value: &dyn Fn(Pose) -> Vector3| -> Result<()> {
                let animation = gfx.compositor.CreateVector3KeyFrameAnimation()?;
                animation.SetDuration(time)?;
                for &(t, p) in &frames {
                    animation.InsertKeyFrame(t, value(p))?;
                }
                visual.StartAnimation(&HSTRING::