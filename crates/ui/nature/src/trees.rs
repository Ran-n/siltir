/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.264325
+ Revised: 	2026/12/27 19:49:19.264325
*/

//! The shapes of trees, near and far, in both looks.

pub mod cartoon;
pub mod realistic;

use bevy::prelude::*;
use siltir_ui_shared::shape::{Shape, Stuff};
use siltir_ui_shared::{Dice, Look, paint};
use siltir_world::scatter::Kind;

/// A tree in two parts, because wood and leaves are drawn with different materials.
#[derive(Debug, Default)]
pub struct Tree {
    pub wood: Shape,
    pub leaves: Shape,
}

/// How finely to build a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Near,
    Far,
}

/// The shape of one kind of tree. `number` tells trees of the same kind apart.
#[must_use]
pub fn tree(look: Look, kind: Kind, number: u64, detail: Detail) -> Tree {
    let leaf = paint(match kind {
        Kind::Blossom => look.choose(0x00DE_9CB8, 0x00F4_9CC2),
        Kind::Golden => look.choose(0x00C8_9234, 0x00F2_A434),
        _ => look.choose(0x006C_9440, 0x0064_B43E),
    });
    match (look, kind) {
        (Look::Realistic, Kind::Pine) => realistic::pine(number, detail),
        (Look::Realistic, _) => realistic::broadleaf(number, leaf, detail),
        (Look::Cartoon, Kind::Pine) => cartoon::pine(number, detail),
        (Look::Cartoon, _) => cartoon::broadleaf(number, leaf, detail),
    }
}

/// A trunk that widens towards the ground, in one piece. `wide` gives its radius for each part of
/// the way up.
fn trunk(shape: &mut Shape, (crown, sides, bark): (Vec3, u16, Vec3), wide: impl Fn(f32) -> f32) {
    let foot = Vec3::NEG_Y * 0.5;
    let mut stem = Shape::of(Stuff::Bark);
    for step in 0_u8..5 {
        let at = |step: u8| f32::from(step) / 5.0;
        let (low, high) = (at(step), at(step + 1));
        let light = 0.85 + 0.15 * high;
        let (from, to) = (foot.lerp(crown, low), foot.lerp(crown, high));
        // The pieces reach into each other, so that no slit of light shows between them.
        let to = to + (to - from) * 0.02;
        let limb = siltir_ui_shared::shape::Limb { from, to, thick: wide(low), thin: wide(high) };
        stem.limb(limb, sides, bark * light);
    }
    shape.stuff = Stuff::Bark;
    shape.add(&stem, &Transform::IDENTITY);
}

/// Where the round parts of a crown are, and how large they are.
fn lobes(dice: &mut Dice) -> Vec<(Vec3, f32)> {
    (0_u8..11).map(|lobe| lobe_at(dice, lobe)).collect()
}

fn lobe_at(dice: &mut Dice, lobe: u8) -> (Vec3, f32) {
    let low = lobe < 7;
    let reach = if low { 1.55 } else { 0.7 } * dice.between(0.75, 1.15);
    let height = if low { dice.between(2.7, 3.9) } else { dice.between(4.2, 5.0) };
    let way = Vec2::from_angle(f32::from(lobe) * 2.4);
    (Vec3::new(way.x * reach, height, way.y * reach), dice.between(0.95, 1.3))
}

/// Any direction, all as likely.
fn direction(dice: &mut Dice) -> Vec3 {
    let height = dice.around(1.0);
    let way = Vec2::from_angle(dice.turn()) * (1.0 - height * height).sqrt();
    Vec3::new(way.x, height, way.y)
}
