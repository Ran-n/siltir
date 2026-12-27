/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 23:39:57.737159
+ Revised: 	2026/12/28 00:20:44.776450
*/

//! The shapes of everything that can be carried, as it lies about. The middle of each is at the
//! origin.

use crate::shape::{Limb, Shape, Stuff};
use crate::small::{Sketch, draw};
use crate::{Look, paint};
use bevy::prelude::*;
use siltir_farming::Crop;
use siltir_realm::{Find, Good};
use siltir_world::noise::space;
use siltir_world::{Ground, Wild};

/// The shape of one thing.
#[must_use]
pub fn good_shape(good: Good, look: Look) -> Shape {
    match good {
        Good::Earth(ground) => clod(ground, look),
        Good::Seeds(_) => {
            let mut shape = Shape::default();
            pouch(&mut shape, look);
            moved(&shape, Transform::from_xyz(0.0, 0.1, 0.0))
        }
        Good::Crop(crop) => produce(crop, look),
        Good::Find(Find::Wood) => log(look),
        Good::Find(find) => found(find, look),
    }
}

fn moved(shape: &Shape, place: Transform) -> Shape {
    let mut there = Shape::default();
    there.add(shape, &place);
    there
}

/// A lump of ground, with ore showing where there is any.
fn clod(ground: Ground, look: Look) -> Shape {
    let (plain, spots) = match ground {
        Ground::Turf | Ground::Soil => {
            look.choose((0x0062_4630, 0x0078_5A40), (0x0092_5E38, 0x00B4_7C50))
        }
        Ground::Sand => look.choose((0x00C4_AC80, 0x00D4_C096), (0x00F0_D490, 0x00FC_E8B4)),
        Ground::Clay => look.choose((0x009A_6248, 0x00AC_745A), (0x00D0_7850, 0x00E4_9470)),
        Ground::Stone => look.choose((0x007C_7870, 0x0094_9088), (0x00A8_A4AE, 0x00C4_C0CA)),
        Ground::Snow => look.choose((0x00E0_E8F0, 0x00F4_F8FC), (0x00E4_F2FF, 0x00FF_FFFF)),
        Ground::Copper => look.choose((0x007C_7870, 0x00C8_7440), (0x00A8_A4AE, 0x00FF_8C40)),
        Ground::Iron => look.choose((0x007C_7870, 0x0098_4C38), (0x00A8_A4AE, 0x00D0_5838)),
        Ground::Crystal => look.choose((0x007C_7870, 0x0060_C8E0), (0x00A8_A4AE, 0x0058_E4FF)),
    };
    let (plain, spots) = (paint(plain), paint(spots));
    let stuff = if ground.is_hard() { Stuff::Stone } else { Stuff::Plain };
    let mut shape = Shape::of(stuff);
    shape.ball((Vec3::ZERO, Vec3::new(0.13, 0.11, 0.125)), 18, |way| {
        let shows = (space(5, way * 3.1) * 6.0 - 1.0).clamp(0.0, 1.0);
        plain.lerp(spots, shows) * (0.92 + 0.12 * way.y)
    });
    let rough = look.choose(0.32, 0.18);
    shape.bend(|at| at * (1.0 + rough * space(9, at * 14.0)));
    shape
}

/// A tied bag, held by its neck at the origin.
pub fn pouch(shape: &mut Shape, look: Look) {
    shape.stuff = Stuff::Cloth;
    let cloth = paint(look.choose(0x00C8_A874, 0x00E4_BC78));
    shape.ball((Vec3::Y * -0.12, Vec3::new(0.09, 0.1, 0.08)), 22, |way| {
        cloth * (0.85 + way.y * 0.15)
    });
    let neck = Limb { from: Vec3::Y * -0.045, to: Vec3::Y * 0.01, thick: 0.04, thin: 0.065 };
    shape.limb(neck, 12, cloth * 1.05);
    let string = Limb { from: Vec3::Y * -0.045, to: Vec3::Y * -0.03, thick: 0.046, thin: 0.046 };
    shape.limb(string, 12, paint(0x0080_3A28));
}

fn produce(crop: Crop, look: Look) -> Shape {
    match crop {
        Crop::Wheat => sheaf(look),
        Crop::Cabbage => {
            let mut shape = Shape::default();
            cabbage(&mut shape, Vec3::ZERO, paint(look.choose(0x0088_B868, 0x0094_DC68)));
            shape
        }
        Crop::Pumpkin => {
            let fruit = pumpkin(paint(look.choose(0x00E0_7820, 0x00FF_8A1E)), 26);
            moved(&fruit, Transform::from_scale(Vec3::splat(0.62)))
        }
        Crop::Duskbell => posy(look),
    }
}

/// The head of a cabbage. Pale veins fan out from its foot.
pub fn cabbage(shape: &mut Shape, middle: Vec3, colour: Vec3) {
    shape.ball((middle, Vec3::new(0.125, 0.115, 0.125)), 22, |way| {
        let vein = (way.z.atan2(way.x) * 11.0 + way.y * 3.0).sin().abs().powi(9);
        colour * (0.85 + 0.25 * way.y + 0.55 * vein * (1.0 - way.y * 0.5))
    });
}

/// A pumpkin with its ribs and its stalk, half a metre wide.
#[must_use]
pub fn pumpkin(colour: Vec3, rings: u16) -> Shape {
    let mut fruit = Shape::default();
    fruit.ball((Vec3::ZERO, Vec3::new(0.24, 0.18, 0.24)), rings, |way| {
        let rib = (way.z.atan2(way.x) * 9.0).cos();
        colour * (0.78 + 0.24 * rib + 0.1 * space(4, way * 9.0))
    });
    fruit.bend(|at| {
        let rib = (at.z.atan2(at.x) * 9.0).cos() * 0.05 + 0.97;
        let dent = 1.0 - 0.3 * (1.0 - (at.xz().length() / 0.24)).max(0.0).powi(3);
        Vec3::new(at.x * rib, at.y * dent, at.z * rib)
    });
    let stalk =
        Limb { from: Vec3::Y * 0.1, to: Vec3::new(0.03, 0.23, 0.02), thick: 0.026, thin: 0.018 };
    fruit.limb(stalk, 7, paint(0x006E_7038));
    fruit
}

/// Stalks of wheat, bound in the middle and lying down.
fn sheaf(look: Look) -> Shape {
    let gold = paint(look.choose(0x00D8_B050, 0x00F8_CC50));
    let mut shape = Shape::of(Stuff::Straw);
    for number in 0_u8..14 {
        let way = Vec2::from_angle(f32::from(number) * 2.4) * f32::from(number).sqrt() * 0.013;
        let spread = |along: f32, wide: f32| Vec3::new(along, way.x * wide, way.y * wide);
        let (foot, waist, top) = (spread(-0.17, 1.5), spread(0.0, 0.8), spread(0.13, 1.7));
        let light = 0.85 + f32::from(number % 4) * 0.08;
        let stalk = |from: Vec3, to: Vec3| Limb { from, to, thick: 0.007, thin: 0.006 };
        shape.limb(stalk(foot, waist), 5, gold * 0.8 * light);
        shape.limb(stalk(waist, top), 5, gold * 0.8 * light);
        let ear = Limb { from: top, to: top + spread(0.07, 0.5), thick: 0.018, thin: 0.006 };
        shape.limb(ear, 7, gold * light);
    }
    let band = Limb { from: Vec3::X * -0.012, to: Vec3::X * 0.012, thick: 0.045, thin: 0.045 };
    shape.limb(band, 14, gold * 0.55);
    lowered(&shape)
}

/// A few bells on their stalks, lying down.
fn posy(look: Look) -> Shape {
    let (green, bell) = look.choose((0x004C_7C4C, 0x005A_4CC8), (0x0050_A050, 0x0064_58F0));
    let (green, bell) = (paint(green), paint(bell));
    let mut shape = Shape::default();
    for number in 0_u8..3 {
        let aside = (f32::from(number) - 1.0) * 0.05;
        let (foot, top) = (Vec3::new(-0.16, 0.0, aside * 0.3), Vec3::new(0.15, 0.02, aside * 1.6));
        shape.limb(Limb { from: foot, to: top, thick: 0.009, thin: 0.006 }, 6, green);
        for step in 0_u8..4 {
            let side = if step % 2 == 0 { 0.035 } else { -0.035 };
            let from = foot.lerp(top, 0.45 + f32::from(step) * 0.18);
            let to = from + Vec3::new(0.03, 0.0, side);
            shape.limb(Limb { from, to, thick: 0.01, thin: 0.03 }, 9, bell);
        }
    }
    lowered(&shape)
}

/// Things that lie flat touch the ground below their middle.
fn lowered(shape: &Shape) -> Shape {
    moved(shape, Transform::from_xyz(0.0, -0.07, 0.0))
}

fn log(look: Look) -> Shape {
    let mut shape = Shape::of(Stuff::Bark);
    let bark = paint(look.choose(0x0068_4C34, 0x0098_6238));
    let thick = 0.065;
    let trunk = Limb { from: Vec3::X * -0.17, to: Vec3::X * 0.17, thick, thin: thick };
    shape.limb(trunk, 16, bark);
    shape.stuff = Stuff::Wood;
    let cut = paint(look.choose(0x00C0_9864, 0x00F0_C080));
    for end in [-0.17, 0.17] {
        shape.ball((Vec3::X * end, Vec3::new(0.004, thick * 0.96, thick * 0.96)), 14, |way| {
            // Rings of growth.
            cut * (0.86 + 0.14 * ((way.y.hypot(way.z)) * 22.0).sin())
        });
    }
    moved(&shape, Transform::from_xyz(0.0, -0.05, 0.0))
}

/// Something found, long things lying down.
fn found(find: Find, look: Look) -> Shape {
    let mut shape = Shape::default();
    let Some(kind) = find.wild_kind() else { return shape };
    // A tuft of tall grass is wider than all else, so it is cut shorter.
    let size = if find == Find::Grass { 0.45 } else { 0.7 };
    let wild = Wild { kind, spot: IVec2::ZERO, at: Vec3::ZERO, size, turn: 0.6 };
    let (green, high) = (paint(look.choose(0x0058_7A34, 0x0068_B038)), wild.height());
    let is_long = high > 0.2;
    let foot = Vec3::Y * if is_long { high * -0.5 } else { -0.1 };
    draw(&mut shape, &wild, Sketch { look, foot, green, fine: true });
    if !is_long {
        return shape;
    }
    let down = Quat::from_rotation_x(1.45);
    moved(&shape, Transform::from_xyz(0.0, -0.09, 0.0).with_rotation(down))
}
