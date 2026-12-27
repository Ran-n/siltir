/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:16.832422
+ Revised: 	2026/12/27 19:49:16.832422
*/

//! Sheep: a cloud of wool with a face.

use bevy::prelude::*;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Shape, Stuff};
use siltir_ui_shared::{Dice, paint};

const FACE: u32 = 0x0070_5048;

const fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A grown sheep, a metre tall, looking towards negative `z`.
#[must_use]
pub fn sheep(look: u64, wool: Vec3) -> Shape {
    let mut shape = Shape::default();
    fleece(look, wool).carve(&mut shape, 0.018);
    head(wool).carve(&mut shape, 0.0085);
    face(&mut shape);
    legs().carve(&mut shape, 0.011);
    shape
}

/// Round puffs of wool all over an egg.
fn fleece(look: u64, wool: Vec3) -> Sculpture {
    const PUFFS: u8 = 64;
    let mut dice = Dice::new(look);
    let (middle, radii) = (at(0.0, 0.60, 0.06), at(0.27, 0.25, 0.36));
    let mut lumps = vec![Lump::ball(middle, 0.27, (wool, Stuff::Wool)).stretched(1.0, 0.95, 1.35)];
    for puff in 0..PUFFS {
        // Turning by the golden angle spreads the puffs evenly.
        let height = 1.0 - (f32::from(puff) + 0.5) / f32::from(PUFFS) * 2.0;
        let way = Vec2::from_angle(f32::from(puff) * 2.399_963) * (1.0 - height * height).sqrt();
        let way = at(way.x, height, way.y);
        let size = dice.between(0.078, 0.105);
        let light = 0.86 + 0.14 * height;
        lumps.push(
            Lump::ball(middle + way * radii, size, (wool * light, Stuff::Wool)).melting(0.022),
        );
    }
    lumps.push(Lump::ball(at(0.0, 0.66, 0.46), 0.075, (wool, Stuff::Wool)).melting(0.02));
    Sculpture { lumps, folds: 0.0 }
}

fn head(wool: Vec3) -> Sculpture {
    let cocoa = (paint(FACE), Stuff::Skin);
    let pale = (paint(0x0098_7466), Stuff::Skin);
    let pink = (paint(0x00EC_9AA0), Stuff::Skin);
    let wool = (wool, Stuff::Wool);
    let mut lumps = vec![
        Lump::ball(at(0.0, 0.80, -0.38), 0.135, cocoa).stretched(0.98, 1.05, 0.95),
        Lump::ball(at(0.0, 0.738, -0.475), 0.083, pale).stretched(1.12, 0.86, 0.9).melting(0.07),
        Lump::ball(at(0.0, 0.775, -0.552), 0.023, pink).stretched(1.35, 0.85, 0.7).melting(0.008),
        Lump::ball(at(0.0, 0.925, -0.36), 0.082, wool).melting(0.03),
        Lump::ball(at(0.0, 0.90, -0.435), 0.055, wool).melting(0.02),
    ];
    for side in [-1.0, 1.0] {
        let place = |x: f32, y: f32, z: f32| at(x * side, y, z);
        lumps.extend([
            Lump::ball(place(0.068, 0.915, -0.385), 0.062, wool).melting(0.02),
            Lump::ball(place(0.075, 0.90, -0.31), 0.075, wool).melting(0.03),
            Lump::limb(
                [place(0.115, 0.845, -0.365), place(0.225, 0.785, -0.355)],
                [0.034, 0.03],
                cocoa,
            )
            .stretched(1.0, 1.0, 0.55)
            .melting(0.03),
            Lump::limb(
                [place(0.15, 0.825, -0.383), place(0.22, 0.787, -0.373)],
                [0.017, 0.015],
                pink,
            )
            .stretched(1.0, 1.0, 0.5)
            .melting(0.008),
        ]);
    }
    Sculpture { lumps, folds: 0.0 }
}

fn face(shape: &mut Shape) {
    shape.stuff = Stuff::Plain;
    for side in [-1.0, 1.0] {
        let eye = at(0.066 * side, 0.822, -0.486);
        let turned = Quat::from_rotation_y(-0.42 * side);
        let mut ball = Shape::default();
        ball.ball((Vec3::ZERO, at(0.031, 0.040, 0.020)), 24, |way| match way.z {
            z if z < -0.84 => Vec3::splat(0.006),
            z if z < -0.62 => paint(0x005A_3820),
            _ => paint(0x00FF_FCF4),
        });
        ball.ball((at(0.009, 0.015, -0.0175), Vec3::splat(0.0062)), 8, |_| Vec3::ONE);
        ball.ball((at(-0.007, -0.013, -0.0178), Vec3::splat(0.0032)), 7, |_| Vec3::ONE);
        shape.add(&ball, &Transform::from_translation(eye).with_rotation(turned));
    }
    let smile = [-2.0_f32, -1.0, 0.0, 1.0, 2.0].map(|step| {
        at(step * 0.017, 0.7135 + step * step * 0.0036, -0.5485 + step * step * 0.0042)
    });
    shape.cord(&smile, 0.0042, paint(0x0040_2824));
}

fn legs() -> Sculpture {
    let cocoa = (paint(FACE), Stuff::Skin);
    let hoof = (paint(0x003C_2C2A), Stuff::Plain);
    let mut lumps = Vec::new();
    for (x, z) in [(-0.14, -0.16), (0.14, -0.16), (-0.14, 0.26), (0.14, 0.26)] {
        lumps.push(Lump::limb([at(x, 0.42, z), at(x, 0.10, z)], [0.062, 0.047], cocoa));
        lumps.push(
            Lump::limb([at(x, 0.055, z), at(x, 0.03, z - 0.012)], [0.054, 0.056], hoof)
                .melting(0.004),
        );
    }
    Sculpture { lumps, folds: 0.0 }
}
