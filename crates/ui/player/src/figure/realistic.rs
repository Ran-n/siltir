/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.938314
+ Revised: 	2026/12/27 19:49:20.938314
*/

//! The farmer with the proportions of a person.

use super::outfit::{Outfit, at};
use super::{clothes, dressed};
use bevy::prelude::*;
use siltir_ui_shared::paint;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Shape, Stuff};

pub const OUTFIT: Outfit = Outfit {
    skin: 0x00D2_9A76,
    hair: 0x004E_3424,
    shirt: 0x00A4_3A2C,
    trousers: 0x004A_5A78,
    boots: 0x0064_4228,
    canvas: 0x008A_8050,
    strap: 0x0070_4A2C,
    straw: 0x00DC_BC70,
    band: 0x0084_3C2C,
    roll: 0x006A_9E98,
    layers: 0x0054_807A,
    creases: 0.004,
};

/// How far the head is lowered onto the neck, in metres.
const SUNK: f32 = 0.026;

/// Everything that does not swing: trunk, head, hat and pack.
#[must_use]
pub fn torso() -> Shape {
    let head = head(&OUTFIT);
    let mut top = Shape::default();
    head.carve(&mut top, 0.004);
    for side in [-1.0, 1.0] {
        eye(&mut top, &head, side);
        brow(&mut top, &head, side);
    }
    mouth(&mut top, &head);
    let mut hat = Shape::default();
    clothes::hat(&mut hat, &OUTFIT);
    top.add(&hat, &Transform::from_xyz(0.0, 1.700, 0.016));
    dressed(&OUTFIT, &top, &Transform::from_xyz(0.0, -SUNK, 0.0))
}

fn head(outfit: &Outfit) -> Sculpture {
    let (skin, hair, rosy) = (outfit.skin(), outfit.hair(), rosy(outfit));
    let mut lumps = vec![
        Lump::limb([at(0.0, 1.39, 0.012), at(0.0, 1.54, 0.008)], [0.057, 0.052], skin),
        Lump::ball(at(0.0, 1.640, 0.004), 0.096, skin).stretched(0.88, 1.10, 1.04),
        // The jaw, and the chin at its front.
        Lump::limb([at(0.0, 1.580, -0.02), at(0.0, 1.552, -0.058)], [0.060, 0.027], skin)
            .melting(0.05),
        Lump::limb([at(-0.012, 1.547, -0.070), at(0.012, 1.547, -0.070)], [0.017, 0.017], skin)
            .melting(0.03),
        // The bridge and the tip of the nose.
        Lump::limb([at(0.0, 1.648, -0.094), at(0.0, 1.610, -0.115)], [0.0085, 0.0115], skin)
            .melting(0.022),
        Lump::ball(at(0.0, 1.605, -0.117), 0.0125, rosy).melting(0.012),
        Lump::limb([at(-0.045, 1.668, -0.080), at(0.045, 1.668, -0.080)], [0.015, 0.015], skin)
            .melting(0.03),
        // The upper and the lower lip.
        Lump::limb([at(-0.017, 1.5795, -0.089), at(0.017, 1.5795, -0.089)], [0.0062, 0.0062], skin)
            .melting(0.007),
        Lump::limb([at(-0.012, 1.5700, -0.088), at(0.012, 1.5700, -0.088)], [0.0072, 0.0072], skin)
            .melting(0.007),
        Lump::ball(at(0.0, 1.662, 0.032), 0.103, hair).stretched(0.97, 1.08, 1.0).melting(0.006),
        Lump::limb([at(0.0, 1.61, 0.062), at(0.0, 1.525, 0.058)], [0.076, 0.048], hair),
    ];
    lumps.extend([-1.0, 1.0].into_iter().flat_map(|side| half_a_face(outfit, side)));
    Sculpture { lumps, folds: 0.0 }
}

/// Cheekbone, corner of the jaw, side of the nose, ear, and the hair in front of it.
fn half_a_face(outfit: &Outfit, side: f32) -> [Lump; 5] {
    let (skin, hair, rosy) = (outfit.skin(), outfit.hair(), rosy(outfit));
    let place = |x: f32, y: f32, z: f32| at(x * side, y, z);
    [
        Lump::ball(place(0.050, 1.612, -0.062), 0.026, rosy).melting(0.05),
        Lump::limb([place(0.066, 1.590, 0.0), place(0.030, 1.553, -0.052)], [0.020, 0.018], skin)
            .melting(0.045),
        Lump::ball(place(0.0125, 1.6035, -0.106), 0.0085, rosy).melting(0.012),
        Lump::limb([place(0.088, 1.640, 0.006), place(0.085, 1.606, 0.0)], [0.022, 0.013], rosy)
            .stretched(0.5, 1.0, 0.9)
            .melting(0.010),
        Lump::limb([place(0.082, 1.70, -0.022), place(0.084, 1.622, -0.014)], [0.018, 0.009], hair)
            .melting(0.02),
    ]
}

/// The skin where the blood shows through.
fn rosy(outfit: &Outfit) -> (Vec3, Stuff) {
    (outfit.skin().0 * Vec3::new(1.06, 0.88, 0.86), Stuff::Skin)
}

/// How large an eye is, in metres.
const EYE: Vec3 = Vec3::new(0.0165, 0.0118, 0.0120);

/// A place on the rim of an eye: `turn` goes along the lid from corner to corner and `rise` up.
fn on_eye(turn: f32, rise: f32) -> Vec3 {
    let (turn, rise) = (turn.to_radians(), rise.to_radians());
    at(turn.sin() * rise.cos(), rise.sin(), -turn.cos() * rise.cos()) * EYE
}

/// An eye lies half in the skin, between two lids.
fn eye(shape: &mut Shape, head: &Sculpture, side: f32) {
    let middle = head.touch(at(0.0345 * side, 1.6395, -0.3), Vec3::Z * 0.0005) + Vec3::Z * 0.0045;
    shape.stuff = Stuff::Plain;
    shape.ball((middle, EYE), 28, |way| match way.xy().length() {
        // The iris is where the eye looks forward, with the pupil inside it.
        _ if way.z > 0.0 => paint(0x00EC_E6DC),
        away if away < 0.24 => Vec3::splat(0.004),
        away if away < 0.52 => paint(0x0062_7A46),
        away if away < 0.60 => paint(0x002C_3420),
        _ => paint(0x00EC_E6DC),
    });
    let glint = middle + at(0.0032, 0.0040, -0.0118);
    shape.ball((glint, Vec3::splat(0.0013)), 6, |_| Vec3::ONE);
    let lid = |rise: f32, out: f32| {
        let turns = (0_u8..=10).map(|step| f32::from(step) * 15.0 - 75.0);
        // The lids meet at the corners of the eye.
        let arc = turns.map(|turn| middle + on_eye(turn, rise * turn.to_radians().cos()) * out);
        arc.collect::<Vec<_>>()
    };
    let skin = OUTFIT.skin().0;
    shape.cord(&lid(37.0, 1.03), 0.0014, paint(0x0024_1810));
    shape.stuff = Stuff::Skin;
    shape.cord(&lid(54.0, 1.06), 0.0036, skin * 0.92);
    shape.cord(&lid(-46.0, 1.03), 0.0024, skin * 0.88);
}

fn brow(shape: &mut Shape, head: &Sculpture, side: f32) {
    shape.stuff = Stuff::Hair;
    let line =
        [(0.017, 1.6635), (0.026, 1.6660), (0.038, 1.6675), (0.048, 1.6650), (0.057, 1.6600)];
    let line = line.map(|(x, y)| head.on(at(x * side, y, -0.10), 0.001));
    shape.cord(&line, 0.0036, OUTFIT.hair().0);
    shape.cord(&line.map(|point| point + Vec3::Y * 0.0035), 0.0026, OUTFIT.hair().0);
}

/// The lips, and the line between them with its corners a little up.
fn mouth(shape: &mut Shape, head: &Sculpture) {
    let lies = |(x, y): (f32, f32), above: f32| {
        head.touch(at(x, y, -0.3), Vec3::Z * 0.0005) - Vec3::Z * above
    };
    shape.stuff = Stuff::Skin;
    let lips = OUTFIT.skin().0 * Vec3::new(0.86, 0.56, 0.54);
    let upper = [(-0.021, 1.5785), (-0.012, 1.5800), (-0.004, 1.5815), (0.0, 1.5805)];
    let right = [(0.004, 1.5815), (0.012, 1.5800), (0.021, 1.5785)];
    let upper: Vec<Vec3> = upper.into_iter().chain(right).map(|at| lies(at, -0.0018)).collect();
    shape.cord(&upper, 0.0034, lips);
    let lower =
        [(-0.017, 1.5730), (-0.009, 1.5705), (0.0, 1.5698), (0.009, 1.5705), (0.017, 1.5730)];
    shape.cord(&lower.map(|at| lies(at, -0.0018)), 0.0040, lips * 1.08);
    shape.stuff = Stuff::Plain;
    let line =
        [(-0.024, 1.5778), (-0.013, 1.5755), (0.0, 1.5752), (0.013, 1.5755), (0.024, 1.5778)];
    shape.cord(&line.map(|at| lies(at, 0.0009)), 0.0010, paint(0x0058_2620));
}
