//! Rocks and clumps of flowers.

use bevy::prelude::*;
use siltir_ui_shared::shape::{Corner, Shape};
use siltir_ui_shared::{Dice, paint};
use siltir_world::noise::space;

const RINGS: u16 = 44;

/// A weathered rock about a metre and a half wide. Its `uv.y` makes the ground's own material
/// draw it as stone.
#[must_use]
pub fn rock(look: u64) -> Mesh {
    let mut shape = Shape::default();
    let radii = Vec3::new(0.95, 0.72, 0.8);
    shape.ball(Vec3::Y * 0.25, radii, RINGS, |_| paint(0x0096_9084));
    shape.bend(|at| {
        let away = at - Vec3::Y * 0.25;
        let big = space(look, at * 0.9) * 0.55 + space(look ^ 3, at * 1.8) * 0.16;
        // Broad soft planes, as if the stone had been cut and then worn smooth.
        let way = away.normalize_or_zero();
        let cuts = [at_way(look, 1), at_way(look, 2), at_way(look, 3), at_way(look, 4), at_way(look, 5)];
        let most = cuts.iter().map(|cut| cut.dot(way)).fold(0.0, f32::max);
        let plane = (0.86 / most.max(0.86)).min(1.0);
        Vec3::Y * 0.25 + away * (1.0 + big) * plane
    });
    shape.mesh().with_computed_normals().with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, stone_uvs())
}

fn at_way(look: u64, number: u64) -> Vec3 {
    let mut dice = Dice::new(look * 31 + number);
    Vec3::new(dice.around(1.0), dice.between(-0.2, 1.0), dice.around(1.0)).normalize_or(Vec3::Y)
}

fn stone_uvs() -> Vec<[f32; 2]> {
    let rings = usize::from(RINGS);
    vec![[0.0, 1.0]; (rings + 1) * (rings * 2 + 1)]
}

/// A clump of tall flowers.
#[must_use]
pub fn flowers(look: u64, petals: u32) -> Mesh {
    let mut dice = Dice::new(look);
    let mut shape = Shape::default();
    for _ in 0..16 {
        let way = Vec2::from_angle(dice.turn()) * dice.roll().sqrt() * 0.55;
        let foot = Vec3::new(way.x, -0.05, way.y);
        let head = foot + Vec3::new(way.x * 0.3, dice.between(0.35, 0.65), way.y * 0.3);
        stem(&mut shape, &mut dice, foot, head);
        bloom(&mut shape, &mut dice, head, paint(petals));
    }
    shape.mesh()
}

fn stem(shape: &mut Shape, dice: &mut Dice, foot: Vec3, head: Vec3) {
    let green = paint(0x005C_8038);
    let turn = Vec2::from_angle(dice.turn());
    let side = Vec3::new(turn.x, 0.0, turn.y);
    shape.card(foot, side * 0.008, head - foot, (Vec3::Y, green));
    for part in [0.25, 0.5] {
        let up = (head - foot) * 0.35 + Vec3::new(turn.y, 0.0, -turn.x) * dice.around(0.2);
        shape.card(foot.lerp(head, part), side * 0.022, up, (Vec3::Y, green * 1.1));
    }
}

fn bloom(shape: &mut Shape, dice: &mut Dice, head: Vec3, colour: Vec3) {
    let start = dice.turn();
    let colour = colour * dice.between(0.85, 1.1);
    let look = |at: Vec3, colour: Vec3| Corner { at, normal: Vec3::Y, uv: Vec2::ZERO, colour };
    let heart = shape.corner(look(head + Vec3::Y * 0.02, paint(0x00E0_A828)));
    for petal in 0_u8..7 {
        let at = |away: f32| {
            let way = Vec2::from_angle(start + (f32::from(petal) + away) * 0.8976);
            head + Vec3::new(way.x * 0.06, 0.03, way.y * 0.06)
        };
        let left = shape.corner(look(at(-0.4), colour));
        let right = shape.corner(look(at(0.4), colour));
        shape.triangle([heart, right, left]);
    }
}
