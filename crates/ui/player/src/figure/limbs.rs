/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.661543
+ Revised: 	2026/12/27 19:49:20.661543
*/

//! Legs and arms. Each hangs from its own joint, so that it can swing.

use super::outfit::{Outfit, at};
use bevy::prelude::*;
use siltir_ui_shared::paint;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Shape, Stuff};

/// A leg, hanging from the hip.
#[must_use]
pub fn leg(outfit: &Outfit) -> Shape {
    let mut shape = Shape::default();
    let blue = outfit.trousers();
    let lumps = vec![
        Lump::limb([at(0.0, 0.0, 0.0), at(0.0, -0.40, -0.014)], [0.094, 0.068], blue),
        Lump::limb([at(0.0, -0.40, -0.014), at(0.0, -0.60, 0.008)], [0.068, 0.076], blue)
            .melting(0.05),
    ];
    Sculpture { lumps, folds: outfit.creases }.carve(&mut shape, 0.009);
    boot(outfit).carve(&mut shape, 0.0075);
    laces(&mut shape);
    shape
}

fn boot(outfit: &Outfit) -> Sculpture {
    let leather = outfit.boots();
    let pale = (leather.0 * 1.35, Stuff::Leather);
    let sole = (paint(0x0030_2620), Stuff::Leather);
    let lumps = vec![
        Lump::limb([at(0.0, -0.61, 0.006), at(0.0, -0.80, 0.012)], [0.07, 0.054], leather),
        Lump::limb([at(0.0, -0.835, 0.012), at(0.0, -0.846, -0.115)], [0.05, 0.043], leather)
            .stretched(1.0, 0.92, 1.0)
            .melting(0.05),
        Lump::ball(at(0.0, -0.845, -0.13), 0.045, leather).stretched(1.08, 0.85, 1.0),
        Lump::ball(at(0.0, -0.61, 0.006), 0.076, pale).stretched(1.0, 0.26, 1.0).melting(0.004),
        Lump::limb([at(0.0, -0.886, 0.02), at(0.0, -0.886, -0.13)], [0.053, 0.056], sole)
            .stretched(1.0, 0.24, 1.0)
            .melting(0.003),
        Lump::ball(at(0.0, -0.882, 0.022), 0.05, sole).stretched(1.0, 0.36, 1.0).melting(0.003),
    ];
    Sculpture { lumps, folds: 0.0 }
}

fn laces(shape: &mut Shape) {
    shape.stuff = Stuff::Cloth;
    let lace = paint(0x00D0_C098);
    for step in 0_u8..6 {
        let part = f32::from(step) / 5.0;
        let middle = at(0.0, -0.68, -0.062).lerp(at(0.0, -0.80, -0.082), part);
        let slant = if step % 2 == 0 { 0.007 } else { -0.007 };
        let line = [middle + at(-0.024, slant, 0.012), middle, middle + at(0.024, -slant, 0.012)];
        shape.cord(&line, 0.0032, lace);
    }
    for side in [-1.0, 1.0] {
        let bow = [
            at(0.0, -0.665, -0.066),
            at(0.026 * side, -0.655, -0.074),
            at(0.03 * side, -0.68, -0.076),
            at(0.0, -0.668, -0.068),
        ];
        shape.cord(&bow, 0.003, lace);
    }
}

/// A right arm, hanging from the shoulder. The left one is its mirror image.
#[must_use]
pub fn arm(outfit: &Outfit) -> Shape {
    let mut shape = Shape::default();
    let red = outfit.shirt();
    let (elbow, wrist) = (at(0.022, -0.275, 0.012), at(0.016, -0.505, -0.075));
    let cuff = elbow.lerp(wrist, 0.30);
    let sleeve = vec![
        Lump::limb([at(-0.012, 0.0, 0.0), elbow], [0.066, 0.051], red),
        Lump::limb([elbow, cuff], [0.051, 0.052], red).melting(0.04),
    ];
    Sculpture { lumps: sleeve, folds: outfit.creases }.carve(&mut shape, 0.0085);
    // The sleeve is rolled up over the elbow.
    shape.stuff = Stuff::Cloth;
    for (part, thick) in [(0.27, 0.0135), (0.335, 0.0125)] {
        let roll = elbow.lerp(wrist, part);
        cuff_ring(&mut shape, (roll, wrist - elbow), (0.045, thick), red.0 * 1.15);
    }
    forearm_and_hand(outfit, elbow, wrist).carve(&mut shape, 0.0045);
    shape
}

fn cuff_ring(shape: &mut Shape, (middle, along): (Vec3, Vec3), size: (f32, f32), colour: Vec3) {
    let along = along.normalize();
    let side = along.any_orthonormal_vector();
    let turn = |step: u8| f32::from(step) / 22.0 * std::f32::consts::TAU;
    let point = |step: u8| middle + Quat::from_axis_angle(along, turn(step)) * side * size.0;
    shape.cord(&(0..=22).map(point).collect::<Vec<_>>(), size.1, colour);
}

/// The hand is closed around something as thick as a tool's handle.
fn forearm_and_hand(outfit: &Outfit, elbow: Vec3, wrist: Vec3) -> Sculpture {
    let skin = outfit.skin();
    let palm = wrist + at(-0.002, -0.052, -0.012);
    let mut lumps = vec![
        Lump::limb([elbow.lerp(wrist, 0.2), wrist], [0.042, 0.0275], skin),
        Lump::limb([wrist, palm], [0.027, 0.034], skin).stretched(0.72, 1.0, 1.05).melting(0.03),
    ];
    for finger in 0_u8..4 {
        let along = f32::from(finger) * 0.0185 - 0.030;
        let long = [0.92, 1.0, 0.96, 0.8][usize::from(finger)];
        let knuckle = palm + at(0.012, -0.026, along);
        let bend = knuckle + at(-0.012, -0.030 * long, -0.002);
        let tip = bend + at(-0.030 * long, 0.004, -0.001);
        let end = tip + at(-0.006, 0.019 * long, 0.0);
        lumps.extend([
            Lump::limb([knuckle, bend], [0.0098, 0.0092], skin).melting(0.007),
            Lump::limb([bend, tip], [0.0092, 0.0086], skin).melting(0.007),
            Lump::limb([tip, end], [0.0086, 0.0076], skin).melting(0.007),
        ]);
    }
    let base = palm + at(-0.010, 0.012, -0.030);
    let joint = base + at(-0.022, -0.024, -0.014);
    lumps.push(Lump::limb([base, joint], [0.0135, 0.0105], skin).melting(0.014));
    lumps.push(Lump::limb([joint, joint + at(-0.006, -0.024, 0.008)], [0.0105, 0.0085], skin));
    Sculpture { lumps, folds: 0.0 }
}
