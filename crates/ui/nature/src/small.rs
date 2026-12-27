/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.169304
+ Revised: 	2026/12/27 19:49:19.169304
*/

//! The small things on the ground that a player can pick up.

use bevy::prelude::*;
use siltir_ui_shared::shape::{Corner, Limb, Shape};
use siltir_ui_shared::{Dice, Look, paint};
use siltir_world::{Bloom, Wild, WildKind};

/// The way something small is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Sketch {
    pub look: Look,
    /// Where it stands in the shape it is added to.
    pub foot: Vec3,
    /// The colour of the grass around it.
    pub green: Vec3,
    /// Whether it is close enough to be drawn in full.
    pub fine: bool,
}

/// Adds a small thing to the grass around it. As in all grass, `uv.x` is the height in metres,
/// which lets it sway, and `uv.y` the part of the way up.
pub fn draw(shape: &mut Shape, wild: &Wild, sketch: Sketch) {
    let mut dice = Dice::new(u64::from(wild.turn.to_bits()) << 7);
    match wild.kind {
        WildKind::TallGrass => tall_grass(shape, &mut dice, (wild.size, sketch)),
        WildKind::Flower(bloom) => flowers(shape, &mut dice, (bloom, wild.size, sketch)),
        WildKind::Mushroom => mushrooms(shape, &mut dice, (wild.size, sketch)),
        WildKind::Stick => stick(shape, wild, sketch),
        WildKind::Pebble => pebble(shape, wild, sketch),
    }
}

fn swaying(shape: &mut Shape, at: Vec3, (rise, height): (f32, f32), colour: Vec3) -> u32 {
    let uv = Vec2::new(rise * height, rise);
    shape.corner(Corner { at, normal: Vec3::Y, uv, colour })
}

fn tall_grass(shape: &mut Shape, dice: &mut Dice, (size, sketch): (f32, Sketch)) {
    let straw = paint(sketch.look.choose(0x00B8_A060, 0x00F0_CC68));
    let count = if sketch.fine { 30_u8 } else { 14 };
    let wide = sketch.look.choose(0.007, 0.015) * if sketch.fine { 1.0 } else { 1.7 };
    for blade in 0..count {
        let way = Vec2::from_angle(dice.turn());
        let foot = sketch.foot + Vec3::new(way.x, 0.0, way.y) * dice.roll().sqrt() * 0.24;
        let height = 0.78 * size * dice.between(0.65, 1.1);
        let lean = Vec3::new(way.x, 0.0, way.y) * dice.between(0.08, 0.34) * height;
        let side = Vec3::new(-way.y, 0.0, way.x) * wide;
        let colour = sketch.green.lerp(straw, dice.between(0.05, 0.4)) * dice.between(0.85, 1.15);
        let mut point = |rise: f32, aside: f32, light: f32| {
            let at = foot + lean * rise * rise + side * aside + Vec3::Y * (height * rise - 0.03);
            swaying(shape, at, (rise, height), colour * light)
        };
        let foot = [point(0.0, -1.0, 0.45), point(0.0, 1.0, 0.45)];
        let waist = [point(0.55, -0.8, 0.9), point(0.55, 0.8, 0.9)];
        let tip = point(1.0, 0.0, 1.3);
        shape.quad([foot[0], foot[1], waist[1], waist[0]]);
        shape.triangle([waist[0], waist[1], tip]);
        if blade % 4 == 0 {
            seeds(shape, (foot_of(&sketch, way), lean, height), straw);
        }
    }
}

fn foot_of(sketch: &Sketch, way: Vec2) -> Vec3 {
    sketch.foot + Vec3::new(way.x, 0.0, way.y) * 0.08
}

/// The ear of seeds on a long blade.
fn seeds(shape: &mut Shape, (foot, lean, height): (Vec3, Vec3, f32), straw: Vec3) {
    let height = height * 1.18;
    let at = |rise: f32| foot + lean * rise * rise + Vec3::Y * height * rise;
    let side = lean.cross(Vec3::Y).normalize_or(Vec3::X);
    let stalk = [
        swaying(shape, foot - side * 0.003, (0.0, height), straw * 0.7),
        swaying(shape, foot + side * 0.003, (0.0, height), straw * 0.7),
        swaying(shape, at(1.0), (1.0, height), straw),
    ];
    shape.triangle(stalk);
    for flip in [side, Vec3::new(side.z, 0.0, -side.x)] {
        let ear = [(0.78, 0.0), (0.88, 0.016), (1.04, 0.0), (0.88, -0.016)]
            .map(|(rise, aside)| swaying(shape, at(rise) + flip * aside, (rise, height), straw));
        shape.quad(ear);
    }
}

/// How a flower looks: its petals, their number and shape, and its heart.
struct Face {
    petals: Vec3,
    heart: Vec3,
    count: u8,
    /// How long and how wide a petal is, in metres.
    long: f32,
    wide: f32,
    /// How far the petals rise to a cup, from 0 (flat) to 1.
    cup: f32,
}

fn face(bloom: Bloom, look: Look) -> Face {
    let gold = paint(look.choose(0x00D8_A020, 0x00FF_C828));
    let of = |realistic: u32, cartoon: u32| paint(look.choose(realistic, cartoon));
    let make = |petals: Vec3, heart: Vec3, count: u8, (long, wide, cup): (f32, f32, f32)| Face {
        petals,
        heart,
        count,
        long,
        wide,
        cup,
    };
    match bloom {
        Bloom::Daisy => make(of(0x00F4_F0E8, 0x00FF_FFF8), gold, 12, (0.042, 0.011, 0.1)),
        Bloom::Buttercup => make(of(0x00EC_C020, 0x00FF_D82C), gold * 0.8, 5, (0.030, 0.020, 0.6)),
        Bloom::Poppy => {
            make(of(0x00CC_2C1C, 0x00F4_4430), paint(0x0020_1A20), 4, (0.052, 0.046, 0.5))
        }
        Bloom::Violet => make(of(0x0068_48B8, 0x008C_64F0), gold, 5, (0.034, 0.022, 0.25)),
        Bloom::Mallow => {
            make(of(0x00D0_78AC, 0x00F8_8CC8), paint(0x00F0_D8E0), 5, (0.048, 0.032, 0.35))
        }
    }
}

fn flowers(shape: &mut Shape, dice: &mut Dice, (bloom, size, sketch): (Bloom, f32, Sketch)) {
    let face = face(bloom, sketch.look);
    let large = sketch.look.choose(1.0, 1.35);
    for stem in 0_u8..4 {
        let way = Vec2::from_angle(f32::from(stem) * 1.7 + dice.around(0.5));
        let out = Vec3::new(way.x, 0.0, way.y);
        let foot = sketch.foot + out * dice.between(0.01, 0.07) * f32::from(stem.min(1));
        let height = 0.42 * size * dice.between(0.65, 1.05);
        let head = foot + out * height * dice.between(0.08, 0.32) + Vec3::Y * height;
        flower_stem(shape, dice, (foot, head), sketch);
        let tilt = (Vec3::Y + out * dice.between(0.1, 0.7)).normalize();
        flower_head(shape, (head, tilt, dice.turn()), (&face, large * dice.between(0.85, 1.15)));
    }
}

fn flower_stem(shape: &mut Shape, dice: &mut Dice, (foot, head): (Vec3, Vec3), sketch: Sketch) {
    let green = sketch.green * 0.75;
    let height = head.y - foot.y;
    let thick = sketch.look.choose(0.0042, 0.0065);
    for side in [Vec3::X, Vec3::Z] {
        let corners = [(foot, -1.0, 0.0), (foot, 1.0, 0.0), (head, 1.0, 1.0), (head, -1.0, 1.0)]
            .map(|(at, aside, rise)| {
                swaying(
                    shape,
                    at + side * thick * aside,
                    (rise, height),
                    green * (0.7 + rise * 0.4),
                )
            });
        shape.quad(corners);
    }
    if !sketch.fine {
        return;
    }
    for part in [0.12, 0.3, 0.5] {
        let way = Vec2::from_angle(dice.turn());
        let out = Vec3::new(way.x, 0.35, way.y) * dice.between(0.06, 0.1);
        let side = Vec3::new(-way.y, 0.0, way.x) * sketch.look.choose(0.012, 0.02);
        let from = foot.lerp(head, part);
        let points = [from, from + out * 0.5 + side, from + out, from + out * 0.5 - side];
        let leaf = points.map(|at| swaying(shape, at, (part, height), sketch.green * 0.95));
        shape.quad(leaf);
    }
}

fn flower_head(
    shape: &mut Shape,
    (head, up, turn): (Vec3, Vec3, f32),
    (face, large): (&Face, f32),
) {
    let right = up.any_orthonormal_vector();
    let front = up.cross(right);
    let height = 0.4;
    let mut put = |at: Vec3, colour: Vec3| {
        let uv = Vec2::new(height, 1.0);
        shape.corner(Corner { at, normal: up, uv, colour })
    };
    let step = std::f32::consts::TAU / f32::from(face.count);
    let mut petals = Vec::new();
    for petal in 0..face.count {
        let angle = turn + f32::from(petal) * step;
        let out = right * angle.cos() + front * angle.sin();
        let side = out.cross(up);
        let point = |along: f32, aside: f32| {
            let rise = up * face.cup * face.long * along * along;
            head + (out * face.long * along + side * face.wide * aside + rise) * large
        };
        // Darker at the heart and paler at the edge, as petals are.
        petals.push([
            put(point(0.12, 0.0), face.petals * 0.62),
            put(point(0.62, 0.9), face.petals * 0.95),
            put(point(1.0, 0.45), face.petals * 1.1),
            put(point(1.0, -0.45), face.petals * 1.1),
            put(point(0.62, -0.9), face.petals * 0.95),
        ]);
    }
    for [heart, left, left_tip, right_tip, right] in petals {
        shape.triangle([heart, left, left_tip]);
        shape.triangle([heart, left_tip, right_tip]);
        shape.triangle([heart, right_tip, right]);
    }
    let middle = head + up * 0.004 * large;
    still_ball(shape, (middle, Vec3::splat(0.011 * large), 5), (height, face.heart));
}

/// A ball that sways as one with the stem it sits on.
fn still_ball(
    shape: &mut Shape,
    (middle, radii, rings): (Vec3, Vec3, u16),
    (height, colour): (f32, Vec3),
) {
    let mut ball = Shape::default();
    ball.ball((middle, radii), rings, |way| colour * (0.8 + 0.25 * way.y));
    ball.pin(Vec2::new(height, 1.0));
    shape.add(&ball, &Transform::IDENTITY);
}

fn mushrooms(shape: &mut Shape, dice: &mut Dice, (size, sketch): (f32, Sketch)) {
    let cap = paint(sketch.look.choose(0x009C_6438, 0x00E0_5A38));
    let pale = paint(0x00E8_DCC4);
    let rings = if sketch.fine { 12 } else { 6 };
    for one in 0_u8..3 {
        let way = Vec2::from_angle(f32::from(one) * 2.2 + dice.around(0.4));
        let foot = sketch.foot + Vec3::new(way.x, 0.0, way.y) * 0.075 * f32::from(one.min(1));
        let tall = 0.13 * size * (1.0 - f32::from(one) * 0.24);
        let top = foot + Vec3::new(dice.around(0.012), tall, dice.around(0.012));
        let stem =
            Limb { from: foot - Vec3::Y * 0.03, to: top, thick: tall * 0.17, thin: tall * 0.12 };
        shape.limb(stem, 9, pale);
        let radii = Vec3::new(0.52, 0.32, 0.52) * tall;
        shape.ball((top, radii), rings, |way| {
            if way.y < -0.1 {
                return pale * 0.55;
            }
            // Pale specks on the cartoon caps, a soft sheen on the others.
            let speck = (way.x * 9.0).sin() * (way.z * 9.0).cos() > 0.72;
            if speck && sketch.look == Look::Cartoon {
                pale * 1.1
            } else {
                cap * (0.7 + way.y * 0.5)
            }
        });
    }
}

fn stick(shape: &mut Shape, wild: &Wild, sketch: Sketch) {
    let bark = paint(sketch.look.choose(0x006C_5540, 0x0090_5E3C));
    let along = Vec3::new(wild.turn.cos(), 0.0, wild.turn.sin()) * 0.34 * wild.size;
    let side = Vec3::new(-along.z, 0.0, along.x);
    let middle = sketch.foot + Vec3::Y * 0.03;
    let bend = middle + side * 0.09;
    let thick = sketch.look.choose(0.014, 0.022);
    let sides = if sketch.fine { 9 } else { 5 };
    let parts = [
        (middle - along, bend, 1.0, 0.85),
        (bend, middle + along + Vec3::Y * 0.02, 0.85, 0.5),
        (bend, bend + (along + side) * 0.42 + Vec3::Y * 0.05, 0.6, 0.35),
    ];
    for (from, to, thick_end, thin_end) in parts {
        let limb = Limb { from, to, thick: thick * thick_end, thin: thick * thin_end };
        shape.limb(limb, sides, bark);
        let end = Vec3::splat(thick * thin_end);
        shape.ball((to, end), 4, |_| bark * 1.5);
    }
}

fn pebble(shape: &mut Shape, wild: &Wild, sketch: Sketch) {
    let stone = paint(sketch.look.choose(0x0092_8A7C, 0x00B4_ACB4));
    let rings = if sketch.fine { 12 } else { 6 };
    let turn = Quat::from_rotation_y(wild.turn);
    for (aside, size) in [(Vec3::ZERO, 1.0), (Vec3::new(0.13, 0.0, 0.05), 0.55)] {
        let size = size * wild.size;
        let mut one = Shape::default();
        one.ball((Vec3::ZERO, Vec3::new(0.095, 0.06, 0.075) * size), rings, |way| {
            stone * (0.78 + 0.22 * way.y)
        });
        let number = u64::from(wild.turn.to_bits());
        one.bend(|at| at * (1.0 + siltir_world::noise::space(number, at * 17.0 / size) * 0.35));
        let place = sketch.foot + turn * aside * wild.size + Vec3::Y * 0.025 * size;
        shape.add(&one, &Transform::from_translation(place).with_rotation(turn));
    }
}
