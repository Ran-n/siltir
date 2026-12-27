/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:44:13.780662
+ Revised: 	2026/12/27 22:19:59.856855
*/

//! The small pictures of everything that can be carried.

use super::{at, web};
use bevy::prelude::*;
use siltir_farming::Crop;
use siltir_realm::{Find, Good};
use siltir_ui_shared::canvas::Canvas;
use siltir_world::Ground;

/// Draws something to carry.
pub fn draw(canvas: &mut Canvas, good: Good) {
    match good {
        Good::Earth(ground) => earth(canvas, ground),
        Good::Crop(crop) => draw_crop(canvas, crop),
        Good::Seeds(crop) => {
            packet(canvas);
            draw_crop(canvas, crop);
        }
        Good::Find(find) => draw_find(canvas, find),
    }
}

fn draw_crop(canvas: &mut Canvas, crop: Crop) {
    match crop {
        Crop::Wheat => wheat(canvas),
        Crop::Cabbage => cabbage(canvas),
        Crop::Pumpkin => pumpkin(canvas),
        Crop::Duskbell => duskbell(canvas),
    }
}

/// Seeds are told from their crop by the paper they come in.
fn packet(canvas: &mut Canvas) {
    let paper = [at(0.06, 0.12), at(0.94, 0.12), at(0.94, 0.98), at(0.06, 0.98)];
    canvas.polygon(web(0x00E8_DAB8), &paper);
    canvas.polygon(
        web(0x00B8_9C6C),
        &[at(0.06, 0.02), at(0.94, 0.02), at(0.94, 0.14), at(0.06, 0.14)],
    );
}

/// A heap with a few clods on it.
fn earth(canvas: &mut Canvas, ground: Ground) {
    let (dark, plain, light) = match ground {
        Ground::Turf | Ground::Soil => (0x0060_3C24, 0x008A_5C38, 0x00A8_7850),
        Ground::Sand => (0x00B8_9C68, 0x00DC_C694, 0x00F0_E0B8),
        Ground::Clay => (0x0088_4C34, 0x00B8_704C, 0x00D0_9070),
        Ground::Stone => (0x0070_6C66, 0x00A0_9A90, 0x00C0_BCB4),
        Ground::Snow => (0x00B4_C8D8, 0x00E4_EEF6, 0x00FF_FFFF),
        Ground::Copper => (0x0070_6C66, 0x00A0_9A90, 0x00E0_8448),
        Ground::Iron => (0x0070_6C66, 0x00A0_9A90, 0x00A8_5440),
        Ground::Crystal => (0x0070_6C66, 0x00A0_9A90, 0x0070_DCF4),
    };
    canvas.ellipse(web(dark), (at(0.50, 0.78), at(0.44, 0.15)), 0.0);
    for (x, y, wide, high) in
        [(0.30, 0.68, 0.22, 0.18), (0.70, 0.69, 0.22, 0.17), (0.50, 0.52, 0.27, 0.29)]
    {
        canvas.ellipse(web(plain), (at(x, y), at(wide, high)), 0.0);
    }
    for (x, y, size) in
        [(0.42, 0.40, 0.085), (0.62, 0.55, 0.075), (0.30, 0.66, 0.07), (0.72, 0.74, 0.06)]
    {
        canvas.ellipse(web(light), (at(x, y), at(size, size * 0.75)), 0.3);
    }
}

fn draw_find(canvas: &mut Canvas, find: Find) {
    match find {
        Find::Wood => wood(canvas),
        Find::Stick => stick(canvas),
        Find::Pebble => pebble(canvas),
        Find::Grass => grass(canvas),
        Find::Mushroom => mushroom(canvas),
        Find::Daisy => flower(canvas, (0x00FF_FFF8, 0x00F8_C030), (11, 0.075)),
        Find::Buttercup => flower(canvas, (0x00F8_D030, 0x00D8_9C18), (5, 0.13)),
        Find::Poppy => flower(canvas, (0x00E0_3C2C, 0x0028_2028), (4, 0.19)),
        Find::Violet => flower(canvas, (0x008C_64E0, 0x00F8_C030), (5, 0.12)),
        Find::Mallow => flower(canvas, (0x00F0_8CC0, 0x00F8_E0E8), (5, 0.15)),
    }
}

fn wood(canvas: &mut Canvas) {
    for (x, y) in [(0.50, 0.34), (0.32, 0.66), (0.68, 0.66)] {
        canvas.ellipse(web(0x0068_4428), (at(x, y), at(0.19, 0.19)), 0.0);
        canvas.ellipse(web(0x00D8_A868), (at(x, y), at(0.15, 0.15)), 0.0);
        canvas.ellipse(web(0x00B0_7C44), (at(x, y), at(0.095, 0.095)), 0.0);
        canvas.ellipse(web(0x00D8_A868), (at(x, y), at(0.06, 0.06)), 0.0);
    }
}

fn stick(canvas: &mut Canvas) {
    let bark = web(0x0086_5C3C);
    canvas.line(bark, [at(0.16, 0.86), at(0.52, 0.50)], 0.085);
    canvas.line(bark, [at(0.52, 0.50), at(0.84, 0.14)], 0.065);
    canvas.line(bark, [at(0.50, 0.52), at(0.80, 0.56)], 0.05);
    canvas.line(web(0x00B0_8458), [at(0.20, 0.80), at(0.50, 0.50)], 0.022);
}

fn pebble(canvas: &mut Canvas) {
    canvas.ellipse(web(0x0078_7068), (at(0.42, 0.62), at(0.33, 0.24)), -0.15);
    canvas.ellipse(web(0x00A8_A098), (at(0.41, 0.58), at(0.30, 0.20)), -0.15);
    canvas.ellipse(web(0x0088_8078), (at(0.76, 0.76), at(0.17, 0.12)), 0.1);
    canvas.ellipse(web(0x00CC_C6BE), (at(0.34, 0.50), at(0.10, 0.055)), -0.3);
}

fn grass(canvas: &mut Canvas) {
    for (from, to, colour) in [
        (0.40, 0.12, 0x005C_8C34),
        (0.44, 0.30, 0x0078_A848),
        (0.50, 0.52, 0x0068_9C3C),
        (0.56, 0.74, 0x0078_A848),
        (0.60, 0.92, 0x005C_8C34),
    ] {
        let high = 0.12 + (to - 0.5_f32).abs() * 0.5;
        canvas
            .polygon(web(colour), &[at(to, high), at(from + 0.045, 0.94), at(from - 0.045, 0.94)]);
    }
}

fn mushroom(canvas: &mut Canvas) {
    canvas.polygon(
        web(0x00EC_E0C8),
        &[at(0.40, 0.46), at(0.60, 0.46), at(0.65, 0.92), at(0.35, 0.92)],
    );
    canvas.ellipse(web(0x0094_5030), (at(0.5, 0.45), at(0.39, 0.13)), 0.0);
    canvas.ellipse(web(0x00C0_7048), (at(0.5, 0.36), at(0.38, 0.25)), 0.0);
    canvas.ellipse(web(0x00E0_9C70), (at(0.38, 0.27), at(0.10, 0.06)), -0.4);
}

/// A flower from above on its stem, with some petals of a width.
fn flower(canvas: &mut Canvas, (petals, heart): (u32, u32), (count, wide): (u8, f32)) {
    canvas.line(web(0x0058_8838), [at(0.5, 0.42), at(0.46, 0.96)], 0.05);
    canvas.ellipse(web(0x0068_9C40), (at(0.62, 0.80), at(0.15, 0.055)), -0.5);
    let middle = at(0.5, 0.36);
    for petal in 0..count {
        let turn = f32::from(petal) / f32::from(count) * std::f32::consts::TAU;
        let way = Vec2::from_angle(turn - std::f32::consts::FRAC_PI_2);
        canvas.ellipse(web(petals), (middle + way * 0.19, at(0.145, wide)), way.to_angle());
    }
    canvas.ellipse(web(heart), (middle, at(0.095, 0.095)), 0.0);
}

fn wheat(canvas: &mut Canvas) {
    canvas.line(web(0x00B0_9040), [at(0.42, 0.94), at(0.54, 0.24)], 0.035);
    for grain in 0_u8..5 {
        let middle = at(0.545, 0.25).lerp(at(0.475, 0.62), f32::from(grain) / 4.5);
        for side in [-1.0, 1.0] {
            let place = middle + at(side * 0.09, 0.0);
            canvas.ellipse(web(0x00E8_BC50), (place, at(0.055, 0.095)), side * 0.55 + 0.15);
        }
    }
    canvas.ellipse(web(0x00F0_CC68), (at(0.56, 0.14), at(0.05, 0.10)), 0.17);
}

fn cabbage(canvas: &mut Canvas) {
    for (x, y, turn) in [(0.27, 0.60, 0.7), (0.73, 0.60, -0.7), (0.50, 0.72, 0.0)] {
        canvas.ellipse(web(0x0058_8C48), (at(x, y), at(0.25, 0.21)), turn);
    }
    canvas.ellipse(web(0x008C_C070), (at(0.5, 0.50), at(0.29, 0.28)), 0.0);
    for x in [0.30, 0.50, 0.70] {
        canvas.line(web(0x00C0_DCA0), [at(0.5, 0.75), at(x, 0.33)], 0.022);
    }
}

fn pumpkin(canvas: &mut Canvas) {
    canvas.line(web(0x0068_8038), [at(0.50, 0.32), at(0.58, 0.13)], 0.075);
    for (x, wide, colour) in [
        (0.24, 0.15, 0x00C8_6418),
        (0.76, 0.15, 0x00C8_6418),
        (0.36, 0.17, 0x00DC_7820),
        (0.64, 0.17, 0x00DC_7820),
        (0.50, 0.15, 0x00F0_9030),
    ] {
        canvas.ellipse(web(colour), (at(x, 0.58), at(wide, 0.29)), 0.0);
    }
}

fn duskbell(canvas: &mut Canvas) {
    canvas.line(web(0x0058_8850), [at(0.36, 0.94), at(0.52, 0.16)], 0.032);
    canvas.ellipse(web(0x0058_8850), (at(0.27, 0.80), at(0.14, 0.05)), 0.7);
    for (x, y) in [(0.64, 0.25), (0.34, 0.36), (0.66, 0.50), (0.28, 0.60)] {
        canvas.ellipse(web(0x006C_5CD8), (at(x, y), at(0.10, 0.10)), 0.0);
        canvas.polygon(
            web(0x006C_5CD8),
            &[at(x - 0.10, y), at(x + 0.10, y), at(x + 0.14, y + 0.15), at(x - 0.14, y + 0.15)],
        );
        canvas.ellipse(web(0x00A8_98F0), (at(x, y + 0.15), at(0.14, 0.035)), 0.0);
    }
}
