/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:17.133190
+ Revised: 	2026/12/27 19:49:17.133190
*/

//! The shape of each crop as it grows.

use bevy::prelude::*;
use siltir_farming::Crop;
use siltir_ui_shared::shape::{Limb, Shape};
use siltir_ui_shared::{Dice, Look, paint};

/// The three looks of a plant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    Sprout,
    Growing,
    Ripe,
}

impl Form {
    /// The look at a growth from 0 to 1.
    #[must_use]
    pub fn at(growth: f32) -> Self {
        match growth {
            g if g >= 1.0 => Self::Ripe,
            g if g >= 0.18 => Self::Growing,
            _ => Self::Sprout,
        }
    }

    /// How large to draw it.
    #[must_use]
    pub fn scale(self, growth: f32) -> f32 {
        match self {
            Self::Sprout => 0.55 + growth * 3.0,
            Self::Growing => 0.42 + growth * 0.55,
            Self::Ripe => 1.0,
        }
    }
}

/// What a plant is drawn with.
#[derive(Clone, Copy)]
struct Brush {
    look: Look,
    ripe: bool,
    /// The colour it is bred towards.
    own: Vec3,
    green: Vec3,
}

/// The shape of what grows on one plot. `hue` runs from 0 to 1 through the crop's colours.
#[must_use]
pub fn crop_shape(look: Look, (crop, form, hue): (Crop, Form, f32)) -> Shape {
    let mut shape = Shape::default();
    let mut dice = Dice::new(3 + crop as u64);
    let brush = Brush {
        look,
        ripe: form == Form::Ripe,
        own: colour(look, crop, hue),
        green: paint(look.choose(0x005E_8C3A, 0x0058_A83C)),
    };
    match (form, crop) {
        (Form::Sprout, _) => sprouts(&mut shape, &mut dice),
        (_, Crop::Wheat) => wheat(&mut shape, &mut dice, brush),
        (_, Crop::Cabbage) => cabbage(&mut shape, &mut dice, brush),
        (_, Crop::Pumpkin) => pumpkin(&mut shape, &mut dice, brush),
        (_, Crop::Duskbell) => duskbell(&mut shape, &mut dice, brush),
    }
    shape
}

/// The colour a crop is bred towards.
#[must_use]
pub fn colour(look: Look, crop: Crop, hue: f32) -> Vec3 {
    let realistic = match crop {
        Crop::Wheat => [0x00E0_B850, 0x00DC_8A3C, 0x00B8_4830],
        Crop::Cabbage => [0x0088_B868, 0x006C_9C9A, 0x007A_3C8C],
        Crop::Pumpkin => [0x00E0_7820, 0x00E0_B060, 0x0080_B4B0],
        Crop::Duskbell => [0x005A_4CC8, 0x009A_58C8, 0x00E8_88B8],
    };
    let cartoon = match crop {
        Crop::Wheat => [0x00F8_CC50, 0x00F4_983C, 0x00D8_4E34],
        Crop::Cabbage => [0x0094_DC68, 0x0064_C0B8, 0x00A0_48C0],
        Crop::Pumpkin => [0x00FF_8A1E, 0x00FC_C458, 0x0078_D0C8],
        Crop::Duskbell => [0x0064_58F0, 0x00AC_60E8, 0x00F8_84C4],
    };
    let [from, middle, to] = look.choose(realistic, cartoon).map(paint);
    if hue < 0.5 { from.lerp(middle, hue * 2.0) } else { middle.lerp(to, hue * 2.0 - 1.0) }
}

fn spot(dice: &mut Dice, reach: f32) -> Vec3 {
    Vec3::new(dice.around(reach), 0.0, dice.around(reach))
}

/// A leaf made of two halves that fold along the middle and droop at the tip.
fn leaf(shape: &mut Shape, foot: Vec3, reach: Vec3, (wide, colour): (f32, Vec3)) {
    let side = Vec3::Y.cross(reach).normalize_or(Vec3::X) * wide;
    let bend = Vec3::Y * reach.length() * 0.22;
    let curl = |part: f32| Vec3::Y * ((part * 19.0).sin() * wide * 0.12);
    let point = |step: u8| {
        let part = f32::from(step) / 8.0;
        let rise = bend * (part * std::f32::consts::PI).sin();
        let breadth = (part * std::f32::consts::PI).sin().powf(0.7).max(0.06);
        (foot + reach * part + rise + curl(part), side * breadth)
    };
    let points: [(Vec3, Vec3); 9] =
        std::array::from_fn(|step| point(u8::try_from(step).unwrap_or(0)));
    let normal = (Vec3::Y + reach.normalize_or_zero() * 0.3).normalize();
    for pair in points.windows(2) {
        let [(low, low_side), (high, high_side)] = [pair[0], pair[1]];
        for flip in [-1.0, 1.0] {
            let fold = Vec3::Y * wide * 0.25;
            let corner = |at: Vec3, light: f32| siltir_ui_shared::shape::Corner {
                at,
                normal: (normal + low_side.normalize_or_zero() * -flip * 0.35).normalize(),
                uv: Vec2::ZERO,
                colour: colour * light,
            };
            let corners = [
                corner(low, 0.75),
                corner(low + low_side * flip + fold, 0.95),
                corner(high + high_side * flip + fold, 1.1),
                corner(high, 0.85),
            ]
            .map(|corner| shape.corner(corner));
            shape.quad(corners);
        }
    }
}

fn sprouts(shape: &mut Shape, dice: &mut Dice) {
    for x in [-0.33, 0.0, 0.33] {
        for z in [-0.25, 0.25] {
            let foot = Vec3::new(x, 0.03, z) + spot(dice, 0.05);
            for turn in [0.0, std::f32::consts::PI] {
                let way = Vec2::from_angle(dice.around(0.6) + turn) * 0.09;
                let reach = Vec3::new(way.x, 0.06, way.y);
                leaf(shape, foot, reach, (0.026, paint(0x0084_B44C)));
            }
        }
    }
}

fn wheat(shape: &mut Shape, dice: &mut Dice, brush: Brush) {
    let Brush { ripe, own, .. } = brush;
    let stalk = if ripe { own * 0.8 } else { paint(0x0078_9C40) };
    let ear = if ripe { own } else { paint(0x0092_B04C) };
    let (count, thick) = brush.look.choose((42, 1.0), (24, 1.6));
    for _ in 0..count {
        let foot = spot(dice, 0.47);
        let top = foot + Vec3::new(dice.around(0.09), dice.between(0.72, 0.95), dice.around(0.09));
        shape.limb(
            Limb { from: foot, to: top, thick: 0.007 * thick, thin: 0.005 * thick },
            5,
            stalk,
        );
        let light = dice.between(0.85, 1.15);
        let lean = (top - foot).normalize() + spot(dice, 0.25);
        for grain in 0_u8..11 {
            let up = top + lean * f32::from(grain) * 0.0145;
            let way = Vec2::from_angle(f32::from(grain) * 2.4) * 0.013;
            let side = Vec3::new(way.x, 0.0, way.y);
            let kernel = Limb {
                from: up + side * 0.4,
                to: up + side + lean * 0.035,
                thick: 0.012 * thick,
                thin: 0.004 * thick,
            };
            shape.limb(kernel, 6, ear * light);
        }
        if dice.roll() < 0.6 {
            let way = Vec2::from_angle(dice.turn()) * 0.16;
            let at = foot.lerp(top, dice.between(0.2, 0.55));
            leaf(shape, at, Vec3::new(way.x, 0.12, way.y), (0.009, stalk));
        }
    }
}

fn cabbage(shape: &mut Shape, dice: &mut Dice, brush: Brush) {
    for (x, z) in [(-0.25, -0.25), (-0.25, 0.25), (0.25, -0.25), (0.25, 0.25)] {
        let middle = Vec3::new(x, 0.05, z) + spot(dice, 0.03);
        cabbage_head(shape, dice, (middle, brush));
    }
}

fn cabbage_head(shape: &mut Shape, dice: &mut Dice, (middle, brush): (Vec3, Brush)) {
    let Brush { ripe, own, .. } = brush;
    let outer = own.lerp(brush.green, 0.35);
    let start = dice.turn();
    for leaf_number in 0_u8..14 {
        let (ring, step) = (f32::from(leaf_number / 7), f32::from(leaf_number % 7));
        let way = Vec2::from_angle(start + step * 0.9 + ring * 0.45) * (0.25 - ring * 0.07);
        let reach = Vec3::new(way.x, 0.08 + ring * 0.07, way.y);
        leaf(shape, middle, reach, (0.1, outer * dice.between(0.8, 1.05)));
    }
    if ripe {
        let radii = Vec3::new(0.125, 0.115, 0.125);
        shape.ball((middle + Vec3::Y * 0.11, radii), 22, |way| {
            // Pale veins fan out from the foot of the head.
            let vein = (way.z.atan2(way.x) * 11.0 + way.y * 3.0).sin().abs().powi(9);
            own * (0.85 + 0.25 * way.y + 0.55 * vein * (1.0 - way.y * 0.5))
        });
    }
}

fn pumpkin(shape: &mut Shape, dice: &mut Dice, brush: Brush) {
    let Brush { ripe, own, .. } = brush;
    let green = brush.green;
    for vine in 0_u8..11 {
        let way = Vec2::from_angle(f32::from(vine) * 2.4) * dice.between(0.15, 0.4);
        let foot = Vec3::new(way.x, 0.04, way.y);
        let top = foot + Vec3::Y * dice.between(0.1, 0.24);
        shape.limb(Limb { from: foot, to: top, thick: 0.01, thin: 0.008 }, 4, green * 0.8);
        let turn = Vec2::from_angle(dice.turn()) * 0.2;
        leaf(shape, top, Vec3::new(turn.x, 0.0, turn.y), (0.11, green * dice.between(0.75, 1.1)));
    }
    if !ripe {
        return;
    }
    let middle = Vec3::new(0.06, 0.17, 0.04);
    let mut fruit = Shape::default();
    fruit.ball((Vec3::ZERO, Vec3::new(0.24, 0.18, 0.24)), 40, |way| {
        let rib = (way.z.atan2(way.x) * 9.0).cos();
        own * (0.78 + 0.24 * rib + 0.1 * siltir_world::noise::space(4, way * 9.0))
    });
    fruit.bend(|at| {
        let rib = (at.z.atan2(at.x) * 9.0).cos() * 0.05 + 0.97;
        let dent = 1.0 - 0.3 * (1.0 - (at.xz().length() / 0.24)).max(0.0).powi(3);
        Vec3::new(at.x * rib, at.y * dent, at.z * rib)
    });
    shape.add(&fruit, &Transform::from_translation(middle));
    let stalk = Limb {
        from: middle + Vec3::Y * 0.1,
        to: middle + Vec3::new(0.03, 0.23, 0.02),
        thick: 0.026,
        thin: 0.018,
    };
    shape.limb(stalk, 7, paint(0x006E_7038));
}

fn duskbell(shape: &mut Shape, dice: &mut Dice, brush: Brush) {
    let Brush { ripe, own, .. } = brush;
    for _ in 0..9 {
        let foot = spot(dice, 0.38);
        let top = foot + Vec3::new(dice.around(0.08), dice.between(0.4, 0.62), dice.around(0.08));
        let green = paint(0x004C_7C4C) * dice.between(0.85, 1.1);
        shape.limb(Limb { from: foot, to: top, thick: 0.009, thin: 0.006 }, 5, green);
        for _ in 0..4 {
            let way = Vec2::from_angle(dice.turn()) * 0.17;
            let at = foot.lerp(top, dice.between(0.02, 0.4));
            leaf(shape, at, Vec3::new(way.x, 0.09, way.y), (0.028, green));
        }
        for bell in 0_u8..5 {
            let way = Vec2::from_angle(f32::from(bell) * 2.4 + foot.x * 9.0) * 0.05;
            let at = foot.lerp(top, 0.62 + f32::from(bell) * 0.095);
            let hang = at + Vec3::new(way.x, -0.01, way.y);
            let (long, wide) = if ripe { (0.06, 0.034) } else { (0.03, 0.011) };
            let tip = hang + Vec3::new(way.x * 0.5, -long, way.y * 0.5);
            let colour = if ripe { own * dice.between(0.9, 1.2) } else { green.lerp(own, 0.4) };
            shape.limb(Limb { from: hang, to: tip, thick: 0.01, thin: wide }, 7, colour);
        }
    }
}
