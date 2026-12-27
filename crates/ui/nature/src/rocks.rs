/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.008875
+ Revised: 	2026/12/27 19:49:19.008875
*/

//! Rocks large enough to stand in the way.

use bevy::prelude::*;
use siltir_ui_shared::shape::Shape;
use siltir_ui_shared::{Dice, Look, paint};
use siltir_world::noise::space;

const RINGS: u16 = 44;

/// A weathered rock about a metre and a half wide. Its `uv.y` makes the ground's own material
/// draw it as stone.
#[must_use]
pub fn rock(look: Look, number: u64) -> Mesh {
    let mut shape = Shape::default();
    let radii = Vec3::new(0.95, 0.72, 0.8);
    shape.ball((Vec3::Y * 0.25, radii), RINGS, |_| paint(look.choose(0x009C_9282, 0x00AC_A4A6)));
    let reach = look.choose::<fn(u64, Vec3, Vec3) -> f32>(broken, worn);
    shape.bend(|at| {
        let away = at - Vec3::Y * 0.25;
        Vec3::Y * 0.25 + away * reach(number, at, away.normalize_or_zero())
    });
    shape.mesh().with_computed_normals().with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, stone_uvs())
}

/// How far out a point of a broken stone is, with chips and rough faces.
fn broken(number: u64, at: Vec3, way: Vec3) -> f32 {
    let big = space(number, at * 0.9) * 0.55 + space(number ^ 3, at * 2.3) * 0.2;
    let small = space(number ^ 5, at * 5.5).abs() * -0.09 + space(number ^ 7, at * 13.0) * 0.025;
    (1.0 + big + small) * cut(number, way)
}

/// The same for a stone worn smooth.
fn worn(number: u64, at: Vec3, way: Vec3) -> f32 {
    let big = space(number, at * 0.9) * 0.55 + space(number ^ 3, at * 1.8) * 0.16;
    (1.0 + big) * cut(number, way)
}

/// Broad planes, as if the stone had been cut.
fn cut(number: u64, way: Vec3) -> f32 {
    let most = (1..=5).map(|side| facing(number, side).dot(way)).fold(0.0, f32::max);
    (0.86 / most.max(0.86)).min(1.0)
}

fn facing(number: u64, side: u64) -> Vec3 {
    let mut dice = Dice::new(number * 31 + side);
    Vec3::new(dice.around(1.0), dice.between(-0.2, 1.0), dice.around(1.0)).normalize_or(Vec3::Y)
}

fn stone_uvs() -> Vec<[f32; 2]> {
    let rings = usize::from(RINGS);
    vec![[0.0, 1.0]; (rings + 1) * (rings * 2 + 1)]
}
