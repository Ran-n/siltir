/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.374635
+ Revised: 	2026/12/27 19:49:19.374635
*/

//! Trees with full round crowns and pines in skirts, for the cartoon look.

use super::{Detail, Tree, direction, lobes, trunk};
use bevy::prelude::*;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Limb, Shape, Stuff};
use siltir_ui_shared::{Dice, paint};
use siltir_world::noise::ramp;

const BARK: u32 = 0x008E_5E40;

/// A round tree about six metres tall, with leaves of a colour.
#[must_use]
pub fn broadleaf(look: u64, leaf: Vec3, detail: Detail) -> Tree {
    let mut dice = Dice::new(look);
    let mut tree = Tree::default();
    let sides = if detail == Detail::Near { 18 } else { 5 };
    let crown = Vec3::new(dice.around(0.3), 2.3, dice.around(0.3));
    let bark = paint(BARK);
    trunk(&mut tree.wood, (crown, sides, bark), |part| 0.19 + 0.24 * (1.0 - part).powi(3));
    let lobes = lobes(&mut dice);
    for (middle, _) in lobes.iter().take(if detail == Detail::Near { 7 } else { 0 }) {
        let to = crown.lerp(*middle, 0.85);
        tree.wood.limb(
            Limb { from: crown - Vec3::Y * 0.25, to, thick: 0.12, thin: 0.03 },
            sides,
            bark,
        );
    }
    let (cards, size) = if detail == Detail::Near { (42, 0.56) } else { (5, 1.1) };
    puffs(&lobes, leaf).carve(&mut tree.wood, if detail == Detail::Near { 0.16 } else { 0.76 });
    for (middle, radius) in lobes {
        for _ in 0..cards {
            leaf_card(&mut tree.leaves, &mut dice, (middle, radius, size), leaf);
        }
    }
    tree
}

/// The full round body of the crown, under the leaves at its edge.
fn puffs(lobes: &[(Vec3, f32)], leaf: Vec3) -> Sculpture {
    let lump = |(middle, radius): &(Vec3, f32)| {
        let light = 0.55 + 0.4 * ramp(middle.y, 2.4, 5.0);
        Lump::ball(*middle, radius * 0.93, (leaf * light, Stuff::Leafy)).melting(0.3)
    };
    Sculpture { lumps: lobes.iter().map(lump).collect(), folds: 0.0 }
}

fn leaf_card(shape: &mut Shape, dice: &mut Dice, lobe: (Vec3, f32, f32), leaf: Vec3) {
    let (middle, radius, size) = lobe;
    let way = direction(dice);
    let deep = dice.between(0.9, 1.04);
    let at = middle + way * radius * deep;
    // Leaves are lit as if the crown were one soft ball, which hides that they are flat cards.
    let normal = (way * 0.7 + (at - Vec3::Y * 3.2) * 0.35 + Vec3::Y * 0.25).normalize();
    let facing = (way + direction(dice) * 0.75).normalize_or(Vec3::Y);
    let right = facing.any_orthonormal_vector() * size * 0.5;
    let right = Quat::from_axis_angle(facing, dice.turn()) * right;
    let up = facing.cross(right) * 2.0;
    let shade = 0.62 + 0.42 * ramp(at.y, 2.0, 5.4) + way.y * 0.16;
    let tint = Vec3::new(dice.between(0.95, 1.1), 1.0, 1.0);
    shape.card(at - up * 0.5, (right, up), (normal, leaf * tint * shade * 1.45));
}

/// A pine about nine metres tall: skirts of needles, one over the other, with a scalloped hem.
#[must_use]
pub fn pine(look: u64, detail: Detail) -> Tree {
    const TIERS: u8 = 6;
    let mut dice = Dice::new(look);
    let mut tree = Tree::default();
    let near = detail == Detail::Near;
    tree.wood.stuff = Stuff::Bark;
    let trunk = Limb { from: Vec3::NEG_Y * 0.5, to: Vec3::Y * 2.6, thick: 0.4, thin: 0.27 };
    tree.wood.limb(trunk, if near { 16 } else { 5 }, paint(BARK) * 0.85);
    tree.wood.stuff = Stuff::Leafy;
    for tier in 0..TIERS {
        let part = f32::from(tier) / f32::from(TIERS - 1);
        let skirt = Skirt {
            foot: 1.25 + part * 5.7,
            wide: 2.25 - part * 1.45,
            tall: 2.5 - part * 0.7,
            light: 0.72 + part * 0.38,
            turn: dice.turn(),
        };
        if near { skirt.sew(&mut tree.wood) } else { skirt.cut(&mut tree.wood) }
    }
    tree
}

const NEEDLES: u32 = 0x0032_8A62;

struct Skirt {
    foot: f32,
    wide: f32,
    tall: f32,
    light: f32,
    turn: f32,
}

impl Skirt {
    fn sew(&self, shape: &mut Shape) {
        let points =
            [(0.0, 1.0), (0.13, 0.86), (0.36, 0.52), (0.66, 0.24), (0.9, 0.06), (1.0, 0.0)];
        let under = [(0.96, -0.035), (0.6, 0.10), (0.1, 0.22)];
        let profile: Vec<Vec2> = points
            .iter()
            .chain(&under)
            .map(|(away, up)| Vec2::new(away * self.wide, self.foot + up * self.tall))
            .collect();
        let needles = paint(NEEDLES) * self.light;
        let tone = |part: f32| match part {
            p if p > 0.72 => needles * 0.38,
            p => needles * (0.82 + p * 0.55),
        };
        shape.turned(&profile, tone, |turn, away| {
            let out = (away / self.wide).powi(2);
            let hem = ((turn + self.turn) * 5.5).sin().abs();
            let way = Vec3::new(turn.cos(), 0.0, turn.sin());
            way * (hem - 0.6) * out * self.wide * 0.20 + Vec3::Y * (hem - 0.5) * out * -0.26
        });
    }

    /// The same from far away: a plain cone.
    fn cut(&self, shape: &mut Shape) {
        let (from, to) = (Vec3::Y * self.foot, Vec3::Y * (self.foot + self.tall));
        let cone = Limb { from, to, thick: self.wide, thin: 0.02 };
        shape.limb(cone, 9, paint(NEEDLES) * self.light);
    }
}
