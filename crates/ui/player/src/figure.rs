/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.369887
+ Revised: 	2026/12/28 19:51:10.007283
*/

//! The farmer's body, sculpted in code, in both looks.

mod cartoon;
mod clothes;
mod limbs;
mod outfit;
mod pack;
mod realistic;

use bevy::prelude::*;
use outfit::Outfit;
use siltir_ui_shared::Look;
use siltir_ui_shared::shape::Shape;

/// The parts of a body and where they go. Legs and arms hang from their own joint, so that they
/// can swing. The left ones are mirror images of the right ones.
pub struct Figure {
    /// Everything that does not swing: trunk, head, hat and pack.
    pub torso: Shape,
    pub leg: Shape,
    pub arm: Shape,
    pub build: Build,
}

/// The proportions of a body.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// How much shorter the legs are than sculpted, in metres.
    pub shorter: f32,
    pub leg: Vec3,
    pub arm: Vec3,
    /// How far each hip is from the middle, in metres.
    pub hip: f32,
}

const REALISTIC: Build = Build { shorter: 0.0, leg: Vec3::ONE, arm: Vec3::ONE, hip: 0.085 };

const SHORTER: f32 = 0.24;
/// Short thick legs, which suit a large head.
const CARTOON: Build = Build {
    shorter: SHORTER,
    leg: Vec3::new(1.22, 1.0 - SHORTER / 0.9, 1.22),
    arm: Vec3::new(1.2, 0.98, 1.2),
    hip: 0.095,
};

/// The proportions of the farmer in one look.
#[must_use]
pub const fn build_of(look: Look) -> Build {
    match look {
        Look::Realistic => REALISTIC,
        Look::Cartoon => CARTOON,
    }
}

/// Sculpts the farmer.
#[must_use]
pub fn figure(look: Look) -> Figure {
    let (torso, outfit) = match look {
        Look::Realistic => (realistic::torso(), realistic::OUTFIT),
        Look::Cartoon => (cartoon::torso(), cartoon::OUTFIT),
    };
    let build = build_of(look);
    Figure { torso, leg: limbs::leg(&outfit), arm: limbs::arm(&outfit), build }
}

/// Puts a finished head on a trunk with clothes and a pack.
fn dressed(outfit: &Outfit, head: &Shape, place: &Transform) -> Shape {
    let mut shape = Shape::default();
    let trunk = clothes::trunk(outfit);
    trunk.carve(&mut shape, 0.009);
    clothes::collar(&mut shape, &trunk, outfit);
    clothes::belt(&mut shape, outfit);
    shape.add(head, place);
    pack::pack(outfit).carve(&mut shape, 0.009);
    pack::pack_fittings(&mut shape, &trunk, outfit);
    shape
}
