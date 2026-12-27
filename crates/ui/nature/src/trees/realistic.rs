/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.466261
+ Revised: 	2026/12/27 19:49:19.466261
*/

//! Trees with single leaves and needles, for the realistic look.

use super::{Detail, Tree, direction};
use bevy::prelude::*;
use siltir_ui_shared::shape::{Shape, Stuff};
use siltir_ui_shared::{Dice, paint};

const BARK: u32 = 0x0074_6250;

/// The middle of the crown, which leaves are lit around.
const HEART: Vec3 = Vec3::new(0.0, 4.1, 0.0);
/// How far the crown reaches from there, in metres.
const CROWN: f32 = 2.5;

/// A leafy tree about six metres tall, grown branch by branch.
#[must_use]
pub fn broadleaf(look: u64, leaf: Vec3, detail: Detail) -> Tree {
    let mut dice = Dice::new(look);
    let mut tree = Tree::default();
    tree.wood.stuff = Stuff::Bark;
    let near = detail == Detail::Near;
    let trunk = Bough { from: Vec3::NEG_Y * 0.35, way: Vec3::Y, long: 5.3, thick: 0.2 };
    let line = trunk.line(&mut dice, (if near { 14 } else { 5 }, 0.09, 0.05));
    let start = dice.turn();
    tree.wood.stem(&line, (if near { 24 } else { 6 }, paint(BARK)), |part, turn| {
        // Roots spread at the foot, and the trunk is never quite round.
        let foot = (1.0 - part * 7.0).max(0.0).powi(2);
        let root = 1.0 + foot * (0.75 + 0.4 * (turn * 5.0 + start).sin());
        let round = 1.0 + 0.06 * (turn * 3.0 + part * 9.0).sin();
        trunk.thick * (1.0 - part * 0.88) * root * round
    });
    let boughs = if near { 13_u8 } else { 8 };
    for number in 0..boughs {
        let part = 0.40 + 0.58 * f32::from(number) / f32::from(boughs - 1);
        let turn = start + f32::from(number) * 2.4 + dice.around(0.35);
        let rise = 0.42 + part * 0.75 + dice.around(0.15);
        let bough = Bough {
            from: along(&line, part),
            way: Vec3::new(turn.cos(), rise, turn.sin()).normalize(),
            long: (2.75 - part * 1.55) * dice.between(0.85, 1.12),
            thick: 0.105 - part * 0.06,
        };
        bough.grow(&mut tree, &mut dice, (leaf, near));
    }
    tree
}

/// One branch before it is drawn.
#[derive(Clone, Copy)]
struct Bough {
    from: Vec3,
    way: Vec3,
    long: f32,
    thick: f32,
}

/// The place some part of the way along a line, from 0 to 1.
fn along(line: &[Vec3], part: f32) -> Vec3 {
    let place = part.clamp(0.0, 0.999) * (line.len() - 1) as f32;
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a short line")]
    let step = place as usize;
    line[step].lerp(line[step + 1], place.fract())
}

impl Bough {
    /// Its winding line. `lift` bends it towards the light.
    fn line(&self, dice: &mut Dice, (steps, wander, lift): (u8, f32, f32)) -> Vec<Vec3> {
        let (mut at, mut way) = (self.from, self.way);
        let mut line = vec![at];
        for _ in 0..steps {
            let aside = Vec3::new(dice.around(wander), dice.around(wander), dice.around(wander));
            way = (way + aside + Vec3::Y * lift).normalize();
            at += way * self.long / f32::from(steps);
            line.push(at);
        }
        line
    }

    fn draw(&self, wood: &mut Shape, line: &[Vec3], sides: u16) {
        let light = 0.95 + 0.1 * (self.from.x * 9.0).sin();
        wood.stem(line, (sides, paint(BARK) * light), |part, _| self.thick * (1.0 - part * 0.82));
    }

    fn grow(&self, tree: &mut Tree, dice: &mut Dice, (leaf, near): (Vec3, bool)) {
        let line = self.line(dice, (if near { 7 } else { 2 }, 0.16, 0.07));
        self.draw(&mut tree.wood, &line, if near { 9 } else { 3 });
        let twigs = if near { 7_u8 } else { 0 };
        for number in 0..twigs {
            let part = 0.28 + 0.72 * f32::from(number) / f32::from(twigs - 1);
            let side = if number % 2 == 0 { 1.0 } else { -1.0 };
            let out = self.way.cross(Vec3::Y).normalize_or(Vec3::X) * side;
            let way =
                self.way * 0.75 + out * dice.between(0.55, 1.05) + Vec3::Y * dice.around(0.45);
            let twig = Bough {
                from: along(&line, part),
                way: way.normalize(),
                long: dice.between(0.6, 0.95) * (1.15 - part * 0.45),
                thick: self.thick * (0.42 - part * 0.2),
            };
            let line = twig.line(dice, (4, 0.2, 0.05));
            twig.draw(&mut tree.wood, &line, 5);
            for card in 0_u8..5 {
                let part = 0.3 + 0.7 * f32::from(card) / 4.0;
                leaf_card(&mut tree.leaves, dice, (along(&line, part), 0.60), leaf);
            }
        }
        // Leaves at the tip, and far away along the whole bough.
        for card in 0_u8..6 {
            let part = if near { 0.98 } else { 0.35 + 0.13 * f32::from(card) };
            leaf_card(
                &mut tree.leaves,
                dice,
                (along(&line, part), if near { 0.6 } else { 1.35 }),
                leaf,
            );
        }
    }
}

fn leaf_card(shape: &mut Shape, dice: &mut Dice, (place, size): (Vec3, f32), leaf: Vec3) {
    let at = place + direction(dice) * size * 0.28;
    let away = (at - HEART) / CROWN;
    // Leaves are lit as if the crown were one soft ball, which hides that they are flat cards.
    let normal = (away.normalize_or(Vec3::Y) + direction(dice) * 0.35 + Vec3::Y * 0.3).normalize();
    let facing = (Vec3::Y * 0.8 + direction(dice)).normalize_or(Vec3::Y);
    let right = facing.any_orthonormal_vector() * size * 0.5;
    let right = Quat::from_axis_angle(facing, dice.turn()) * right;
    let up = facing.cross(right) * 2.0;
    // Little light reaches the inside of a crown.
    let shade = 0.42 + 0.62 * away.length().min(1.15) + 0.22 * away.y.clamp(-1.0, 1.0);
    let tint = Vec3::new(dice.between(0.86, 1.2), 1.0, dice.between(0.8, 1.1));
    shape.card(at - up * 0.5, (right, up), (normal, leaf * tint * shade * 1.5));
}

/// A pine about ten metres tall, with branches that hang low at the foot and reach up at the top.
#[must_use]
pub fn pine(look: u64, detail: Detail) -> Tree {
    let mut dice = Dice::new(look);
    let mut tree = Tree::default();
    let near = detail == Detail::Near;
    tree.wood.stuff = Stuff::Bark;
    let trunk = Bough { from: Vec3::NEG_Y * 0.4, way: Vec3::Y, long: 10.0, thick: 0.2 };
    let line = trunk.line(&mut dice, (if near { 14 } else { 3 }, 0.025, 0.06));
    tree.wood.stem(&line, (if near { 20 } else { 5 }, paint(0x0066_5444)), |part, turn| {
        let foot = (1.0 - part * 9.0).max(0.0).powi(2);
        trunk.thick * (1.02 - part) * (1.0 + foot * (0.5 + 0.25 * (turn * 5.0).sin()))
    });
    let (whorls, branches) = if near { (21_u8, 7_u8) } else { (9, 5) };
    for whorl in 0..whorls {
        let part = f32::from(whorl) / f32::from(whorls);
        let start = dice.turn();
        for branch in 0..branches {
            let turn = start + f32::from(branch) / f32::from(branches) * std::f32::consts::TAU;
            let turn = turn + dice.around(0.3);
            let out = Vec3::new(turn.cos(), part * 1.1 - 0.42 + dice.around(0.12), turn.sin());
            let bough = Bough {
                from: along(&line, 0.15 + part * 0.83 + dice.around(0.012)),
                way: out.normalize(),
                long: (2.2 * (1.0 - part).powf(0.8) + 0.3) * dice.between(0.78, 1.12),
                thick: 0.035 * (1.15 - part),
            };
            bough.grow_needles(&mut tree, &mut dice, (part, near));
        }
    }
    tree
}

impl Bough {
    /// Sprays of needles on both sides of a branch, one after the other to its tip.
    fn grow_needles(&self, tree: &mut Tree, dice: &mut Dice, (height, near): (f32, bool)) {
        let line = self.line(dice, (if near { 4 } else { 1 }, 0.1, 0.09));
        if near {
            self.draw(&mut tree.wood, &line, 5);
        }
        let sprays = if near { 6_u8 } else { 2 };
        for spray in 0..sprays {
            let part = 0.12 + 0.72 * f32::from(spray) / f32::from(sprays - 1);
            let side = if spray % 2 == 0 { 1.0 } else { -1.0 };
            let across = Vec3::Y.cross(self.way).normalize_or(Vec3::X);
            let turned = if near { across * side * (0.95 - part * 0.8) } else { Vec3::ZERO };
            let way = (self.way + turned + Vec3::Y * dice.around(0.14)).normalize();
            let long = if near { 0.55 + self.long * 0.26 } else { self.long * 0.8 };
            let flat = Vec3::Y.cross(way).normalize_or(across);
            let tilt = Quat::from_axis_angle(way, dice.around(0.55));
            let away = Vec3::new(self.way.x, 0.0, self.way.z).normalize_or(Vec3::X);
            let normal = (away * 0.55 + Vec3::Y * 0.75).normalize();
            // Young needles at the tips are lighter than the old ones inside.
            let shade = 0.55 + 0.5 * part + 0.3 * height;
            let green = Vec3::new(0.050, 0.110, 0.042) * dice.between(0.85, 1.2) * shade * 1.5;
            let foot = along(&line, part);
            let wide = if near { 0.34 } else { 0.5 };
            tree.leaves.card(foot, (tilt * flat * long * wide, way * long), (normal, green));
        }
    }
}
