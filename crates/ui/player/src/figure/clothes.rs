/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.562075
+ Revised: 	2026/12/27 19:49:20.562075
*/

//! What the farmer wears on the trunk and the head.

use super::outfit::{Outfit, at};
use bevy::prelude::*;
use siltir_ui_shared::paint;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Shape, Stuff};

/// The shirt and the top of the trousers.
pub fn trunk(outfit: &Outfit) -> Sculpture {
    let (red, blue) = (outfit.shirt(), outfit.trousers());
    let lumps = vec![
        Lump::limb([at(0.0, 1.29, 0.0), at(0.0, 1.13, -0.005)], [0.135, 0.12], red)
            .stretched(1.28, 1.0, 0.86),
        Lump::limb([at(-0.15, 1.375, 0.012), at(0.15, 1.375, 0.012)], [0.066, 0.066], red)
            .melting(0.08),
        Lump::limb([at(0.0, 1.10, 0.0), at(0.0, 1.015, 0.0)], [0.118, 0.13], red)
            .stretched(1.24, 1.0, 0.92)
            .melting(0.05),
        Lump::limb([at(0.0, 1.40, 0.012), at(0.0, 1.44, 0.006)], [0.082, 0.066], red).melting(0.05),
        Lump::limb([at(-0.075, 0.965, 0.0), at(0.075, 0.965, 0.0)], [0.108, 0.108], blue)
            .stretched(1.0, 0.95, 1.08)
            .melting(0.012),
        Lump::limb([at(-0.062, 0.93, 0.035), at(0.062, 0.93, 0.035)], [0.092, 0.092], blue),
    ];
    Sculpture { lumps, folds: 0.0045 }
}

/// The collar and the buttons of the shirt.
pub fn collar(shape: &mut Shape, trunk: &Sculpture, outfit: &Outfit) {
    shape.stuff = Stuff::Cloth;
    let collar = outfit.shirt().0 * 1.12;
    for side in [-1.0, 1.0] {
        let flap = [
            at(0.0, 1.468, 0.066),
            at(0.048 * side, 1.466, 0.046),
            at(0.066 * side, 1.462, 0.006),
            at(0.056 * side, 1.450, -0.036),
            at(0.030 * side, 1.428, -0.066),
            at(0.044 * side, 1.398, -0.090),
        ];
        // Two rows, the lower one lying flat on the shirt, make a folded band.
        shape.cord(&flap.map(|point| trunk.on(point, 0.006)), 0.0095, collar);
        let low = flap.map(|point| trunk.on(point + at(0.010 * side, -0.013, 0.0), 0.002));
        shape.cord(&low, 0.0085, collar);
    }
    shape.stuff = Stuff::Plain;
    for (height, depth) in [(1.34, -0.109), (1.27, -0.1165), (1.20, -0.112), (1.13, -0.106)] {
        shape.ball((at(0.0, height, depth), at(0.0075, 0.0075, 0.004)), 7, |_| paint(0x00E4_D8BC));
    }
}

/// The hat, with the middle of its brim at the origin.
pub fn hat(shape: &mut Shape, outfit: &Outfit) {
    let mut hat = Shape::of(Stuff::Straw);
    let straw = paint(outfit.straw);
    let wave = |turn: f32, away: f32| {
        // A soft brim that droops in front and behind, and turns up at the sides.
        let rim = ((away - 0.12) / 0.17).clamp(0.0, 1.0);
        Vec3::Y * rim * rim * ((turn * 2.0).cos() * 0.022 + (turn * 5.0).sin() * 0.004)
    };
    let top = [(0.0, 0.118), (0.03, 0.12), (0.062, 0.126), (0.088, 0.118), (0.106, 0.095)];
    let side = [(0.113, 0.06), (0.118, 0.02), (0.124, 0.006), (0.15, 0.0), (0.2, -0.004)];
    let brim = [(0.25, -0.004), (0.285, 0.0), (0.293, 0.002), (0.293, -0.005), (0.25, -0.011)];
    let under = [(0.2, -0.011), (0.12, -0.006), (0.1, 0.01)];
    let profile = top.iter().chain(&side).chain(&brim).chain(&under);
    let profile: Vec<Vec2> = profile.map(|(away, height)| Vec2::new(*away, *height)).collect();
    hat.turned(&profile, |_| straw, wave);
    hat.stuff = Stuff::Cloth;
    let band = [(0.1165, 0.048), (0.121, 0.044), (0.1235, 0.016), (0.121, 0.010)];
    let band = band.map(|(away, height)| Vec2::new(away, height));
    hat.turned(&band, |_| paint(outfit.band), |_, _| Vec3::ZERO);
    let tilt = Quat::from_euler(EulerRot::XYZ, 0.10, 0.4, 0.03);
    shape.add(&hat, &Transform::from_rotation(tilt));
}

/// The belt with its buckle.
pub fn belt(shape: &mut Shape, outfit: &Outfit) {
    shape.stuff = Stuff::Leather;
    let around = |turn: f32| at(turn.cos() * 0.172, 1.003, turn.sin() * 0.1285);
    let steps = (0_u8..=48).map(|step| around(f32::from(step) / 48.0 * std::f32::consts::TAU));
    let line: Vec<Vec3> = steps.collect();
    for lift in [-0.013, 0.0, 0.013] {
        let line: Vec<Vec3> = line.iter().map(|point| *point + Vec3::Y * lift).collect();
        shape.cord(&line, 0.0095, outfit.strap().0);
    }
    shape.stuff = Stuff::Metal;
    let (x, y, z) = (0.024, 0.02, -0.142);
    let frame = [(-x, -y), (x, -y), (x, y), (-x, y), (-x, -y)].map(|(x, y)| at(x, 1.003 + y, z));
    shape.cord(&frame, 0.0042, paint(0x00C8_A860));
}
