/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.744488
+ Revised: 	2026/12/27 21:36:43.308770
*/

//! Small leaves with veins, and pine needles.

use super::{SIZE, grey};
use bevy::prelude::*;
use siltir_ui_shared::Dice;
use siltir_ui_shared::canvas::Canvas;

/// A bunch of leaves, in greys that the tree gives its colour to.
#[must_use]
pub fn leaves() -> Image {
    let mut canvas = Canvas::new(SIZE, SIZE);
    let mut dice = Dice::new(11);
    for leaf in 0_u8..130 {
        let depth = f32::from(leaf) / 130.0;
        let way = Vec2::from_angle(dice.turn());
        let middle = Vec2::splat(0.5) + way * dice.roll().sqrt() * 0.42;
        let turn = way.to_angle() + dice.around(0.9);
        let light = 0.45 + depth * 0.4 + dice.around(0.12);
        leaf_at(&mut canvas, middle, Vec2::from_angle(turn), light);
    }
    canvas.foliage()
}

fn leaf_at(canvas: &mut Canvas, middle: Vec2, along: Vec2, light: f32) {
    let (long, wide) = (0.050, 0.023);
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
    for vein in 1_u8..5 {
        let foot = middle + along * long * (f32::from(vein) * 0.34 - 0.95);
        for flip in [-1.0, 1.0] {
            let end = foot + (along * 0.5 + side * flip) * wide * 0.7;
            canvas.line(grey(light * 0.88), [foot, end], 0.0014);
        }
    }
}

/// A branch of a pine with its needles, growing upwards from the lower edge.
#[must_use]
pub fn needles() -> Image {
    let mut canvas = Canvas::new(SIZE, SIZE);
    let mut dice = Dice::new(23);
    let twig = |canvas: &mut Canvas, dice: &mut Dice, from: Vec2, to: Vec2| {
        for step in 0_u8..40 {
            let part = f32::from(step) / 40.0;
            let foot = from.lerp(to, part);
            let along = (to - from).normalize();
            for side in [-1.0, 1.0] {
                let way = Vec2::from_angle(side * dice.between(0.55, 0.95)).rotate(along);
                let long = 0.075 * (1.1 - part * 0.6) * dice.between(0.8, 1.15);
                canvas.line(grey(dice.between(0.5, 0.95)), [foot, foot + way * long], 0.0055);
            }
        }
        canvas.line(Color::srgb(0.5, 0.42, 0.34), [from, to], 0.011);
    };
    let foot = Vec2::new(0.5, 1.0);
    for step in 0_u8..7 {
        let part = 0.1 + f32::from(step) * 0.12;
        for side in [-1.0, 1.0] {
            let from = Vec2::new(0.5, 1.0 - part);
            let long = 0.36 * (1.05 - part);
            twig(&mut canvas, &mut dice, from, from + Vec2::new(side * long, -long * 0.72));
        }
    }
    twig(&mut canvas, &mut dice, foot, Vec2::new(0.5, 0.05));
    canvas.foliage()
}
