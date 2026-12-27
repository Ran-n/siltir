/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.839727
+ Revised: 	2026/12/28 00:20:43.499474
*/

//! The small pictures of the pieces to build with, seen from above a corner.

use super::{at, web};
use bevy::prelude::*;
use siltir_building::{Form, Matter, Piece};
use siltir_ui_shared::canvas::Canvas;

/// The tones of a thing lit from the upper left: above, left and right.
type Tones = [u32; 3];

const WOOD: Tones = [0x00E0_B070, 0x00B8_8048, 0x008C_5C34];
const STONE: Tones = [0x00C4_C0BA, 0x009A_968E, 0x0070_6C68];

/// Draws a piece.
pub fn draw(canvas: &mut Canvas, piece: Piece) {
    match piece {
        Piece::Plain(form, matter) => plain(canvas, form, matter),
        Piece::Fence => fence(canvas),
        Piece::Door => door(canvas),
        Piece::Ladder => ladder(canvas),
        Piece::Torch => torch(canvas),
        Piece::Chest => chest(canvas),
        Piece::Hopper => hopper(canvas),
    }
}

/// Where a point of a block one wide is in the picture.
fn place(x: f32, y: f32, z: f32) -> Vec2 {
    at(0.5 + (x - z) * 0.43, 0.27 + (x + z) * 0.215 - (y - 1.0) * 0.47)
}

/// Draws a box from one corner to the other. What is behind has to be drawn first.
fn cuboid(canvas: &mut Canvas, low: Vec3, high: Vec3, [above, left, right]: Tones) {
    let top = [(low.x, low.z), (high.x, low.z), (high.x, high.z), (low.x, high.z)];
    canvas.polygon(web(above), &top.map(|(x, z)| place(x, high.y, z)));
    let front = [(low.x, high.y), (high.x, high.y), (high.x, low.y), (low.x, low.y)];
    canvas.polygon(web(left), &front.map(|(x, y)| place(x, y, high.z)));
    let side = [(high.z, high.y), (low.z, high.y), (low.z, low.y), (high.z, low.y)];
    canvas.polygon(web(right), &side.map(|(z, y)| place(high.x, y, z)));
}

fn plain(canvas: &mut Canvas, form: Form, matter: Matter) {
    let tones = if matter == Matter::Wood { WOOD } else { STONE };
    match form {
        Form::Block => {
            cuboid(canvas, Vec3::ZERO, Vec3::ONE, tones);
            joints(canvas, 1.0, tones);
        }
        Form::Slab => {
            cuboid(canvas, Vec3::ZERO, Vec3::new(1.0, 0.5, 1.0), tones);
            joints(canvas, 0.5, tones);
        }
        Form::Stairs => {
            cuboid(canvas, Vec3::ZERO, Vec3::new(1.0, 1.0, 0.5), tones);
            cuboid(canvas, Vec3::Z * 0.5, Vec3::new(1.0, 0.5, 1.0), tones);
        }
        Form::Roof => roof(canvas, matter, tones),
    }
}

/// The lines between boards or stones on both sides.
fn joints(canvas: &mut Canvas, high: f32, [_, _, dark]: Tones) {
    let line = web(dark).darker(0.05);
    for y in [0.25, 0.5, 0.75].into_iter().filter(|y| *y < high) {
        canvas.line(line, [place(0.0, y, 1.0), place(1.0, y, 1.0)], 0.014);
        canvas.line(line, [place(1.0, y, 1.0), place(1.0, y, 0.0)], 0.014);
    }
}

fn roof(canvas: &mut Canvas, matter: Matter, [_, _, dark]: Tones) {
    let (cover, line) = match matter {
        Matter::Wood => (0x00C0_5C3C, 0x0084_3A28),
        Matter::Stone => (0x0070_7E92, 0x0048_5464),
    };
    let slope =
        [place(0.0, 1.0, 0.0), place(1.0, 1.0, 0.0), place(1.0, 0.0, 1.0), place(0.0, 0.0, 1.0)];
    canvas.polygon(web(cover), &slope);
    canvas.polygon(web(dark), &[place(1.0, 1.0, 0.0), place(1.0, 0.0, 0.0), place(1.0, 0.0, 1.0)]);
    for row in [0.25, 0.5, 0.75] {
        canvas.line(web(line), [place(0.0, 1.0 - row, row), place(1.0, 1.0 - row, row)], 0.02);
    }
}

fn fence(canvas: &mut Canvas) {
    for x in [0.06, 0.78] {
        cuboid(canvas, Vec3::new(x, 0.0, 0.42), Vec3::new(x + 0.18, 1.05, 0.6), WOOD);
        if x < 0.5 {
            for y in [0.32, 0.72] {
                cuboid(canvas, Vec3::new(0.24, y, 0.46), Vec3::new(0.78, y + 0.14, 0.56), WOOD);
            }
        }
    }
}

fn door(canvas: &mut Canvas) {
    let boards = [at(0.26, 0.05), at(0.74, 0.05), at(0.74, 0.96), at(0.26, 0.96)];
    canvas.polygon(web(WOOD[1]), &boards);
    for x in [0.38, 0.50, 0.62] {
        canvas.line(web(WOOD[2]), [at(x, 0.05), at(x, 0.96)], 0.014);
    }
    for y in [0.20, 0.52, 0.82] {
        canvas.line(web(WOOD[2]), [at(0.28, y), at(0.72, y)], 0.07);
    }
    canvas.ellipse(web(0x0040_4448), (at(0.67, 0.52), at(0.035, 0.035)), 0.0);
}

fn ladder(canvas: &mut Canvas) {
    for y in [0.18, 0.39, 0.60, 0.81] {
        canvas.line(web(WOOD[0]), [at(0.26, y), at(0.74, y)], 0.065);
    }
    for x in [0.28, 0.72] {
        canvas.line(web(WOOD[1]), [at(x, 0.05), at(x, 0.95)], 0.08);
    }
}

fn chest(canvas: &mut Canvas) {
    cuboid(canvas, Vec3::new(0.05, 0.0, 0.12), Vec3::new(0.95, 0.5, 0.88), WOOD);
    let lid = [0x00C8_9050, 0x0098_6434, 0x0074_4824];
    cuboid(canvas, Vec3::new(0.02, 0.5, 0.08), Vec3::new(0.98, 0.78, 0.92), lid);
    canvas.line(web(0x0050_5458), [place(0.02, 0.5, 0.92), place(0.98, 0.5, 0.92)], 0.03);
    let lock = place(0.5, 0.46, 0.94);
    canvas.ellipse(web(0x00E8_C060), (lock, at(0.055, 0.07)), 0.0);
}

fn hopper(canvas: &mut Canvas) {
    let iron = [0x0078_7E84, 0x0058_5E64, 0x0040_4448];
    cuboid(canvas, Vec3::new(0.36, 0.0, 0.36), Vec3::new(0.64, 0.24, 0.64), iron);
    cuboid(canvas, Vec3::new(0.22, 0.2, 0.22), Vec3::new(0.78, 0.5, 0.78), WOOD);
    cuboid(canvas, Vec3::new(0.0, 0.48, 0.0), Vec3::ONE, WOOD);
    let hole = [(0.14, 0.14), (0.86, 0.14), (0.86, 0.86), (0.14, 0.86)];
    canvas.polygon(web(0x0040_2C1C), &hole.map(|(x, z)| place(x, 1.0, z)));
}

fn torch(canvas: &mut Canvas) {
    canvas.line(web(WOOD[1]), [at(0.5, 0.45), at(0.5, 0.95)], 0.10);
    canvas.line(web(0x0070_5030), [at(0.5, 0.42), at(0.5, 0.52)], 0.15);
    canvas.ellipse(web(0x00F0_7820), (at(0.5, 0.28), at(0.13, 0.17)), 0.0);
    canvas.polygon(web(0x00F0_7820), &[at(0.5, 0.02), at(0.61, 0.22), at(0.39, 0.22)]);
    canvas.ellipse(web(0x00FF_DC70), (at(0.5, 0.33), at(0.075, 0.10)), 0.0);
}
