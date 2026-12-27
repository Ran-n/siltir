/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.645004
+ Revised: 	2026/12/27 21:36:43.234234
*/

//! A few large leaves with clear edges.

use super::{SIZE, grey};
use bevy::prelude::*;
use siltir_ui_shared::Dice;
use siltir_ui_shared::canvas::Canvas;

/// A bunch of leaves, in greys that the tree gives its colour to.
#[must_use]
pub fn leaves() -> Image {
    let mut canvas = Canvas::new(SIZE, SIZE);
    let mut dice = Dice::new(11);
    for leaf in 0_u8..46 {
        let depth = f32::from(leaf) / 46.0;
        let way = Vec2::from_angle(dice.turn());
        let middle = Vec2::splat(0.5) + way * dice.roll().sqrt() * 0.38;
        let turn = way.to_angle() + dice.around(0.9);
        let light = 0.66 + depth * 0.3 + dice.around(0.05);
        leaf_at(&mut canvas, middle, Vec2::from_angle(turn), light);
    }
    canvas.foliage()
}

fn leaf_at(canvas: &mut Canvas, middle: Vec2, along: Vec2, light: f32) {
    let (long, wide) = (0.098, 0.056);
    let side = along.perp();
    let room = Vec2::splat(long);
    canvas.fill_within(grey(light), [middle - room, middle + room], |at| {
        let away = at - middle;
        let (x, y) = (away.dot(along) / long, away.dot(side) / wide);
        // Two arcs that meet in a point at either end.
        (y.abs() - (1.0 - x * x).max(-0.5)) * wide * 0.8
    });
    canvas.line(
        grey(light * 0.8),
        [middle - along * long * 0.8, middle + along * long * 0.7],
        0.0025,
    );
}
