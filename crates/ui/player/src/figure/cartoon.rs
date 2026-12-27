/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.473609
+ Revised: 	2026/12/27 19:49:20.473609
*/

//! The farmer with a large head on a small body.

use super::outfit::{Outfit, at};
use super::{clothes, dressed};
use bevy::prelude::*;
use siltir_ui_shared::paint;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Shape, Stuff};

pub const OUTFIT: Outfit = Outfit {
    skin: 0x00F0_B088,
    hair: 0x006E_4024,
    shirt: 0x00E0_4A34,
    trousers: 0x003E_6CB0,
    boots: 0x008E_5430,
    canvas: 0x00B0_9C54,
    strap: 0x0088_5230,
    straw: 0x00F8_D478,
    band: 0x00D8_4A3A,
    roll: 0x0050_BCB0,
    layers: 0x0038_948A,
    creases: 0.003,
};

const NECK: Vec3 = Vec3::new(0.0, 1.47, 0.0);
const HEAD: f32 = 1.62;
/// How far the large head sits down into the shoulders, in metres.
const SUNK: f32 = 0.085;

/// Everything that does not swing: trunk, head, hat and pack.
#[must_use]
pub fn torso() -> Shape {
    let mut top = Shape::default();
    head(&OUTFIT).carve(&mut top, 0.005);
    face(&mut top, &OUTFIT);
    let mut hat = Shape::default();
    clothes::hat(&mut hat, &OUTFIT);
    top.add(&hat, &Transform::from_xyz(0.0, 1.70, 0.02));
    // A large head on a small body makes a figure easy to read and easy to like.
    let large = Transform::from_translation(NECK * (1.0 - HEAD) - Vec3::Y * SUNK)
        .with_scale(Vec3::splat(HEAD));
    dressed(&OUTFIT, &top, &large)
}

fn head(outfit: &Outfit) -> Sculpture {
    let (skin, hair) = (outfit.skin(), outfit.hair());
    let rosy = (skin.0 * Vec3::new(1.12, 0.80, 0.78), Stuff::Skin);
    let mut lumps = vec![
        Lump::limb([at(0.0, 1.43, 0.008), at(0.0, 1.56, 0.002)], [0.042, 0.04], skin),
        Lump::ball(at(0.0, 1.632, 0.0), 0.108, skin).stretched(1.02, 0.98, 0.97),
        Lump::ball(at(0.0, 1.578, -0.035), 0.062, skin).melting(0.06),
        Lump::ball(at(0.0, 1.612, -0.113), 0.0165, rosy).melting(0.012),
        Lump::ball(at(0.0, 1.66, 0.026), 0.116, hair).stretched(1.0, 1.02, 0.98).melting(0.004),
        Lump::limb([at(-0.05, 1.575, 0.062), at(0.05, 1.575, 0.062)], [0.062, 0.062], hair)
            .melting(0.05),
    ];
    for side in [-1.0, 1.0] {
        let place = |x: f32, y: f32, z: f32| at(x * side, y, z);
        lumps.extend([
            Lump::ball(place(0.058, 1.592, -0.06), 0.036, rosy).melting(0.05),
            Lump::ball(place(0.112, 1.618, 0.0), 0.026, skin)
                .stretched(0.55, 1.0, 0.85)
                .melting(0.01),
            // Locks in front of the ears.
            Lump::limb(
                [place(0.094, 1.69, -0.03), place(0.104, 1.585, 0.02)],
                [0.028, 0.017],
                hair,
            )
            .melting(0.03),
        ]);
    }
    Sculpture { lumps, folds: 0.0 }
}

/// Eyes, brows and mouth: too small to sculpt.
fn face(shape: &mut Shape, outfit: &Outfit) {
    for side in [-1.0, 1.0] {
        let eye = at(0.041 * side, 1.640, -0.0925);
        shape.stuff = Stuff::Plain;
        shape.ball((eye, at(0.0215, 0.0285, 0.0165)), 22, |way| match way.z {
            // The iris is where the eye looks forward, with the pupil inside it.
            z if z < -0.90 => Vec3::splat(0.006),
            z if z < -0.70 => paint(0x0068_4426),
            _ => paint(0x00FF_FCF4),
        });
        shape.ball((eye + at(0.0055, 0.0105, -0.0148), Vec3::splat(0.0042)), 8, |_| Vec3::ONE);
        shape.stuff = Stuff::Hair;
        let brow = [
            at(0.022 * side, 1.6825, -0.0985),
            at(0.042 * side, 1.689, -0.0965),
            at(0.063 * side, 1.6815, -0.0845),
        ];
        shape.cord(&brow, 0.0056, outfit.hair().0);
    }
    shape.stuff = Stuff::Plain;
    // The smile lies on the skin, however the face is shaped.
    let head = head(outfit);
    let smile = [-3.0_f32, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0].map(|step| {
        head.touch(at(step * 0.0095, 1.571 + step * step * 0.0014, -0.3), Vec3::Z * 0.001)
    });
    shape.cord(&smile, 0.0036, paint(0x0084_3A30));
}
