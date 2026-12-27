/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.384910
+ Revised: 	2026/12/27 19:49:22.384910
*/

//! The small pictures of tools, crops and flags, drawn in code.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use siltir_farming::Crop;
use siltir_language::Language;
use siltir_ui_shared::Tool;
use siltir_ui_shared::canvas::Canvas;

/// Every small picture.
#[derive(Resource, Default)]
pub struct Icons {
    pub tools: HashMap<Tool, Handle<Image>>,
    pub flags: HashMap<Language, Handle<Image>>,
}

const SIZE: u16 = 96;

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, draw_all);
}

fn draw_all(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut icons = Icons::default();
    for tool in Tool::ALL {
        icons.tools.insert(tool, images.add(draw_tool(tool).picture()));
    }
    for language in Language::ALL {
        icons.flags.insert(language, images.add(draw_flag(language).picture()));
    }
    commands.insert_resource(icons);
}

const fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A colour from its web number.
#[must_use]
pub fn web(colour: u32) -> Color {
    let [_, red, green, blue] = colour.to_be_bytes();
    Color::srgb_u8(red, green, blue)
}

const WOOD: u32 = 0x00B0_8048;
const STEEL: u32 = 0x00A8_B0B8;
const DARK_STEEL: u32 = 0x0078_828C;

fn draw_tool(tool: Tool) -> Canvas {
    let mut canvas = Canvas::new(SIZE, SIZE);
    match tool {
        Tool::Spade => spade(&mut canvas),
        Tool::Rake => rake(&mut canvas),
        Tool::Hoe => hoe(&mut canvas),
        Tool::WateringCan => can(&mut canvas),
        Tool::Axe => axe(&mut canvas),
        Tool::Seeds(Crop::Wheat) => wheat(&mut canvas),
        Tool::Seeds(Crop::Cabbage) => cabbage(&mut canvas),
        Tool::Seeds(Crop::Pumpkin) => pumpkin(&mut canvas),
        Tool::Seeds(Crop::Duskbell) => duskbell(&mut canvas),
    }
    canvas
}

fn spade(canvas: &mut Canvas) {
    canvas.line(web(WOOD), [at(0.80, 0.20), at(0.46, 0.54)], 0.065);
    canvas.line(web(0x0088_5C30), [at(0.72, 0.12), at(0.88, 0.28)], 0.07);
    canvas.polygon(
        web(STEEL),
        &[at(0.36, 0.46), at(0.54, 0.64), at(0.40, 0.83), at(0.13, 0.87), at(0.17, 0.60)],
    );
    canvas.line(web(DARK_STEEL), [at(0.45, 0.55), at(0.27, 0.73)], 0.03);
}

fn rake(canvas: &mut Canvas) {
    canvas.line(web(WOOD), [at(0.86, 0.14), at(0.34, 0.66)], 0.06);
    canvas.line(web(STEEL), [at(0.16, 0.48), at(0.52, 0.84)], 0.06);
    for tooth in 0_u8..5 {
        let from = at(0.16, 0.48) + Vec2::splat(0.09) * f32::from(tooth);
        canvas.line(web(DARK_STEEL), [from, from + at(-0.09, 0.09)], 0.035);
    }
}

fn hoe(canvas: &mut Canvas) {
    canvas.line(web(WOOD), [at(0.84, 0.86), at(0.30, 0.24)], 0.06);
    canvas.line(web(DARK_STEEL), [at(0.32, 0.26), at(0.24, 0.17)], 0.07);
    canvas.polygon(web(STEEL), &[at(0.27, 0.10), at(0.33, 0.20), at(0.18, 0.47), at(0.07, 0.36)]);
}

fn can(canvas: &mut Canvas) {
    let tin = web(0x0062_A08C);
    canvas.line(tin, [at(0.42, 0.62), at(0.15, 0.33)], 0.075);
    canvas.line(web(0x00C8_A058), [at(0.07, 0.40), at(0.22, 0.25)], 0.06);
    canvas.ellipse(web(0x004C_7C6C), (at(0.72, 0.50), at(0.22, 0.24)), 0.0);
    canvas.polygon(tin, &[at(0.38, 0.42), at(0.76, 0.42), at(0.80, 0.86), at(0.34, 0.86)]);
    canvas.ellipse(web(0x0040_685C), (at(0.57, 0.42), at(0.19, 0.055)), 0.0);
    canvas.line(web(0x0084_BCA8), [at(0.44, 0.54), at(0.42, 0.78)], 0.035);
}

fn axe(canvas: &mut Canvas) {
    canvas.line(web(WOOD), [at(0.30, 0.90), at(0.62, 0.16)], 0.065);
    canvas.polygon(
        web(STEEL),
        &[at(0.46, 0.18), at(0.68, 0.28), at(0.60, 0.46), at(0.28, 0.52), at(0.14, 0.24)],
    );
    canvas.line(web(0x00D4_DCE0), [at(0.16, 0.25), at(0.28, 0.50)], 0.035);
    canvas.line(web(DARK_STEEL), [at(0.50, 0.21), at(0.63, 0.27)], 0.05);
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

/// A flag three wide and two high.
fn draw_flag(language: Language) -> Canvas {
    let mut canvas = Canvas::new(96, 64);
    let third = 2.0 / 3.0;
    let all = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, third), at(0.0, third)];
    match language {
        Language::Galician => {
            canvas.polygon(Color::WHITE, &all);
            let band =
                [(0.0, 0.0), (0.16, 0.0), (1.0, 0.56), (1.0, third), (0.84, third), (0.0, 0.1067)];
            canvas.polygon(web(0x0000_99CC), &band.map(|(x, y)| at(x, y)));
        }
        Language::English => {
            let (white, red) = (Color::WHITE, web(0x00C8_102E));
            canvas.polygon(web(0x0001_2169), &all);
            for ends in [[at(0.0, 0.0), at(1.0, third)], [at(1.0, 0.0), at(0.0, third)]] {
                canvas.line(white, ends, 0.13);
                canvas.line(red, ends, 0.045);
            }
            let cross =
                [[at(0.5, 0.0), at(0.5, third)], [at(0.0, third / 2.0), at(1.0, third / 2.0)]];
            for (colour, thick) in [(white, 0.22), (red, 0.13)] {
                cross.iter().for_each(|ends| canvas.line(colour, *ends, thick));
            }
        }
    }
    canvas
}
