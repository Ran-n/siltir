/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.384910
+ Revised: 	2026/12/28 11:19:18.856731
*/

//! The small pictures of tools, crops and flags, drawn in code.

mod goods;
mod pieces;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use siltir_building::Piece;
use siltir_language::Language;
use siltir_realm::Good;
use siltir_ui_shared::Tool;
use siltir_ui_shared::canvas::Canvas;

/// Every small picture.
#[derive(Resource, Default)]
pub struct Icons {
    tools: HashMap<Tool, Handle<Image>>,
    goods: HashMap<Good, Handle<Image>>,
    pub flags: HashMap<Language, Handle<Image>>,
    /// The key of a licence.
    pub key: Handle<Image>,
}

impl Icons {
    /// The picture of something to hold.
    #[must_use]
    pub fn tool(&self, tool: Tool) -> Handle<Image> {
        match tool {
            Tool::Seeds(crop) => self.good(Good::Seeds(crop)),
            Tool::Find(find) => self.good(Good::Find(find)),
            _ => self.tools.get(&tool).cloned().unwrap_or_default(),
        }
    }

    /// The picture of something to carry.
    #[must_use]
    pub fn good(&self, good: Good) -> Handle<Image> {
        self.goods.get(&good).cloned().unwrap_or_default()
    }
}

const SIZE: u16 = 96;

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, draw_all);
}

fn draw_all(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut icons = Icons::default();
    for tool in Tool::OWNED.into_iter().chain(Piece::every().map(Tool::Piece)) {
        icons.tools.insert(tool, images.add(draw_tool(tool).picture()));
    }
    for good in Good::every() {
        let mut canvas = Canvas::new(SIZE, SIZE);
        goods::draw(&mut canvas, good);
        icons.goods.insert(good, images.add(canvas.picture()));
    }
    for language in Language::ALL {
        icons.flags.insert(language, images.add(draw_flag(language).picture()));
    }
    icons.key = images.add(draw_key().picture());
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
        Tool::Piece(piece) => pieces::draw(&mut canvas, piece),
        Tool::Seeds(_) | Tool::Find(_) => {}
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

fn draw_key() -> Canvas {
    let mut canvas = Canvas::new(SIZE, SIZE);
    let (brass, bow) = (web(0x00D0_9A3C), at(0.31, 0.31));
    canvas.line(brass, [at(0.40, 0.40), at(0.86, 0.86)], 0.105);
    canvas.line(brass, [at(0.66, 0.66), at(0.80, 0.52)], 0.095);
    canvas.line(brass, [at(0.81, 0.81), at(0.93, 0.69)], 0.095);
    canvas.fill(brass, |place| (place.distance(bow) - 0.185).abs() - 0.06);
    canvas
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
