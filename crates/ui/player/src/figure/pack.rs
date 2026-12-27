/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.850241
+ Revised: 	2026/12/27 19:49:20.850241
*/

//! The pack on the back.

use super::outfit::{Outfit, at};
use bevy::prelude::*;
use siltir_ui_shared::paint;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Shape, Stuff};

/// The pack on the back, with a rolled blanket on top.
pub fn pack(outfit: &Outfit) -> Sculpture {
    let cloth = outfit.canvas();
    let dark = (cloth.0 * 0.82, Stuff::Cloth);
    let roll = (paint(outfit.roll), Stuff::Cloth);
    let mut lumps = vec![
        Lump::limb([at(-0.06, 1.08, 0.205), at(0.06, 1.08, 0.205)], [0.082, 0.082], cloth)
            .stretched(1.1, 1.0, 0.9)
            .melting(0.05),
        Lump::limb([at(-0.055, 1.27, 0.195), at(0.055, 1.27, 0.195)], [0.078, 0.078], cloth)
            .stretched(1.1, 1.0, 0.9)
            .melting(0.09),
        // The flap and the pocket.
        Lump::limb([at(-0.07, 1.315, 0.215), at(0.07, 1.315, 0.215)], [0.06, 0.06], dark)
            .stretched(1.1, 0.85, 1.05)
            .melting(0.006),
        Lump::limb([at(-0.045, 1.085, 0.275), at(0.045, 1.085, 0.275)], [0.045, 0.045], dark)
            .stretched(1.0, 1.05, 0.7)
            .melting(0.008),
    ];
    lumps.push(
        Lump::limb([at(-0.165, 1.425, 0.175), at(0.165, 1.425, 0.175)], [0.056, 0.056], roll)
            .melting(0.004),
    );
    Sculpture { lumps, folds: 0.005 }
}

/// Straps, buckles and the layers of the roll. The straps lie on the `trunk`.
pub fn pack_fittings(shape: &mut Shape, trunk: &Sculpture, outfit: &Outfit) {
    for side in [-1.0, 1.0] {
        shape.stuff = Stuff::Leather;
        shoulder_strap(shape, trunk, (side, outfit.strap().0));
        buckles(shape, side, outfit.strap().0);
        shape.stuff = Stuff::Cloth;
        roll_end(shape, side, paint(outfit.layers));
    }
}

/// Over the shoulder and under the arm.
fn shoulder_strap(shape: &mut Shape, trunk: &Sculpture, (side, leather): (f32, Vec3)) {
    let over = [
        at(0.085 * side, 1.36, 0.14),
        at(0.095 * side, 1.425, 0.075),
        at(0.105 * side, 1.445, 0.01),
        at(0.107 * side, 1.40, -0.058),
        at(0.108 * side, 1.30, -0.104),
        at(0.118 * side, 1.20, -0.092),
        at(0.155 * side, 1.12, -0.02),
        at(0.13 * side, 1.08, 0.12),
    ];
    let between = |ends: &[Vec3]| [0.0, 0.25, 0.5, 0.75].map(|part| ends[0].lerp(ends[1], part));
    let line: Vec<Vec3> = over.windows(2).flat_map(between).collect();
    for aside in [-0.012, 0.0, 0.012] {
        let lies = |point: &Vec3| trunk.on(*point + Vec3::X * aside, 0.004);
        shape.cord(&line.iter().map(lies).collect::<Vec<_>>(), 0.0085, leather);
    }
}

/// The belts that hold the roll and close the flap.
fn buckles(shape: &mut Shape, side: f32, leather: Vec3) {
    let around = |turn: f32| at(0.1 * side, 1.425 + turn.sin() * 0.059, 0.175 + turn.cos() * 0.059);
    let ring = (0_u8..=20).map(|step| around(f32::from(step) / 20.0 * std::f32::consts::TAU));
    shape.cord(&ring.collect::<Vec<_>>(), 0.0065, leather);
    let close =
        [at(0.05 * side, 1.31, 0.283), at(0.05 * side, 1.24, 0.279), at(0.05 * side, 1.19, 0.276)];
    shape.cord(&close, 0.0075, leather);
    shape.stuff = Stuff::Metal;
    shape.ball((close[1], at(0.012, 0.014, 0.008)), 8, |_| paint(0x00C8_A860));
}

/// The end of the roll shows its layers.
fn roll_end(shape: &mut Shape, side: f32, colour: Vec3) {
    for ring in 1_u8..5 {
        let away = f32::from(ring) * 0.0115;
        let turn = |step: u8| f32::from(step) / 18.0 * std::f32::consts::TAU;
        let round = |step: u8| {
            at(0.218 * side, 1.425 + turn(step).sin() * away, 0.175 + turn(step).cos() * away)
        };
        let round: Vec<Vec3> = (0..=18).map(round).collect();
        shape.cord(&round, 0.0042, colour);
    }
}
