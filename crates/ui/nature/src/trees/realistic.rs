//! The shapes of trees, near and far.

use bevy::prelude::*;
use siltir_ui_shared::shape::{Limb, Shape, Stuff};
use siltir_ui_shared::{Dice, paint};
use siltir_world::noise::ramp;

/// A tree in two parts, because wood and leaves are drawn with different materials.
#[derive(Debug, Default)]
pub struct Tree {
    pub wood: Shape,
    pub leaves: Shape,
}

const BARK: u32 = 0x0074_6250;

/// How finely to build a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Near,
    Far,
}

/// A round tree about six metres tall, with leaves of a colour.
#[must_use]
pub fn broadleaf(look: u64, leaf: u32, detail: Detail) -> Tree {
    let mut dice = Dice::new(look);
    let mut tree = Tree::default();
    let sides = if detail == Detail::Near { 18 } else { 5 };
    let crown = Vec3::new(dice.around(0.3), 2.3, dice.around(0.3));
    let bark = paint(BARK);
    trunk(&mut tree.wood, crown, sides);
    let lobes: Vec<(Vec3, f32)> = (0_u8..11).map(|lobe| lobe_at(&mut dice, lobe)).collect();
    for (middle, _) in lobes.iter().take(7) {
        let to = crown.lerp(*middle, 0.85);
        tree.wood.limb(Limb { from: crown - Vec3::Y * 0.25, to, thick: 0.12, thin: 0.03 }, sides, bark);
    }
    let (cards, size) = if detail == Detail::Near { (46, 0.56) } else { (7, 1.15) };
    for (middle, radius) in lobes {
        for _ in 0..cards {
            leaf_card(&mut tree.leaves, &mut dice, (middle, radius, size), paint(leaf));
        }
    }
    tree
}

/// A trunk that widens towards the ground, in one piece.
fn trunk(shape: &mut Shape, crown: Vec3, sides: u16) {
    let foot = Vec3::NEG_Y * 0.5;
    shape.stuff = Stuff::Bark;
    let mut stem = Shape::of(Stuff::Bark);
    for step in 0_u8..5 {
        let at = |step: u8| f32::from(step) / 5.0;
        let wide = |part: f32| 0.15 + 0.17 * (1.0 - part).powi(3);
        let (low, high) = (at(step), at(step + 1));
        let light = 0.85 + 0.15 * high;
        let (from, to) = (foot.lerp(crown, low), foot.lerp(crown, high));
        // The pieces reach into each other, so that no slit of light shows between them.
        let to = to + (to - from) * 0.02;
        stem.limb(Limb { from, to, thick: wide(low), thin: wide(high) }, sides, paint(BARK) * light);
    }
    shape.add(&stem, &Transform::IDENTITY);
}

fn lobe_at(dice: &mut Dice, lobe: u8) -> (Vec3, f32) {
    let low = lobe < 7;
    let reach = if low { 1.55 } else { 0.7 } * dice.between(0.75, 1.15);
    let height = if low { dice.between(2.7, 3.9) } else { dice.between(4.2, 5.0) };
    let way = Vec2::from_angle(f32::from(lobe) * 2.4);
    (Vec3::new(way.x * reach, height, way.y * reach), dice.between(0.95, 1.3))
}

fn direction(dice: &mut Dice) -> Vec3 {
    let height = dice.around(1.0);
    let way = Vec2::from_angle(dice.turn()) * (1.0 - height * height).sqrt();
    Vec3::new(way.x, height, way.y)
}

fn leaf_card(shape: &mut Shape, dice: &mut Dice, lobe: (Vec3, f32, f32), leaf: Vec3) {
    let (middle, radius, size) = lobe;
    let way = direction(dice);
    let deep = dice.roll().powf(0.3);
    let at = middle + way * radius * deep;
    // Leaves are lit as if the crown were one soft ball, which hides that they are flat cards.
    let normal = (way * 0.7 + (at - Vec3::Y * 3.2) * 0.35 + Vec3::Y * 0.25).normalize();
    let facing = (way + direction(dice) * 0.75).normalize_or(Vec3::Y);
    let right = facing.any_orthonormal_vector() * size * 0.5;
    let right = Quat::from_axis_angle(facing, dice.turn()) * right;
    let up = facing.cross(right) * 2.0;
    let shade = 0.5 + 0.35 * ramp(at.y, 2.0, 5.2) + 0.35 * deep + way.y * 0.12;
    let tint = Vec3::new(dice.between(0.9, 1.12), 1.0, dice.between(0.85, 1.1));
    shape.card(at - up * 0.5, right, up, (normal, leaf * tint * shade * 1.5));
}

/// A pine about ten metres tall.
#[must_use]
pub fn pine(look: u64, detail: Detail) -> Tree {
    let mut dice = Dice::new(look);
    let mut tree = Tree::default();
    let near = detail == Detail::Near;
    tree.wood.stuff = Stuff::Bark;
    let trunk = Limb { from: Vec3::NEG_Y * 0.5, to: Vec3::Y * 8.9, thick: 0.24, thin: 0.03 };
    tree.wood.limb(trunk, if near { 16 } else { 4 }, paint(0x0066_5444));
    let (tiers, branches) = if near { (24_u8, 13_u8) } else { (9, 5) };
    for tier in 0..tiers {
        let part = f32::from(tier) / f32::from(tiers);
        let long = 2.25 * (1.0 - part).powf(0.85) + 0.28;
        let start = dice.turn();
        for branch in 0..branches {
            let turn = start + f32::from(branch) / f32::from(branches) * std::f32::consts::TAU;
            let height = 1.15 + part * 8.1 + dice.around(0.12);
            let one = Branch { height, turn: turn + dice.around(0.2), long, part, near };
            one.grow(&mut tree.leaves, &mut dice);
        }
    }
    tree
}

struct Branch {
    height: f32,
    turn: f32,
    long: f32,
    /// How far up the tree, from 0 to 1.
    part: f32,
    near: bool,
}

impl Branch {
    fn grow(&self, shape: &mut Shape, dice: &mut Dice) {
        let long = self.long * dice.between(0.85, 1.12);
        let out = Vec3::new(self.turn.cos(), 0.0, self.turn.sin());
        let droop = 0.42 - self.part * 0.75 + dice.around(0.1);
        let along = (out - Vec3::Y * droop).normalize() * long;
        let wide = if self.near { 0.27 } else { 0.72 };
        let side = Vec3::Y.cross(out).normalize() * long * wide;
        let tilt = Quat::from_axis_angle(out, dice.around(0.8));
        let normal = (out * 0.62 + Vec3::Y * 0.7).normalize();
        let green = Vec3::new(0.050, 0.110, 0.045) * dice.between(0.85, 1.25);
        let shade = 1.15 + 0.5 * self.part;
        let foot = Vec3::Y * self.height + out * 0.02;
        shape.card(foot, tilt * side, along, (normal, green * shade * 1.5));
    }
}
