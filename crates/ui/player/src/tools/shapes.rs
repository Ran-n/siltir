/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.385190
+ Revised: 	2026/12/27 23:27:29.685119
*/

//! The shapes of the tools.

use bevy::prelude::*;
use siltir_building::{Face, Piece};
use siltir_realm::Find;
use siltir_ui_shared::pieces::{FLAME, Setting, flame, piece_shape};
use siltir_ui_shared::shape::{Limb, Shape, Stuff};
use siltir_ui_shared::small::{Sketch, draw};
use siltir_ui_shared::{Look, Tool, paint};
use siltir_world::Wild;

const WOOD: u32 = 0x00A8_7A48;
const STEEL: u32 = 0x00A4_AAB0;
const CLOTH: u32 = 0x00C8_A874;

/// The shape of a tool. The hand holds it at the origin and its working end points down.
pub fn shape_of(tool: Tool, look: Look) -> Shape {
    let mut shape = Shape::default();
    match tool {
        Tool::Spade => {
            handle(&mut shape, 0.75);
            grip(&mut shape);
            blade(&mut shape);
        }
        Tool::Rake => rake(&mut shape),
        Tool::Hoe => hoe(&mut shape),
        Tool::WateringCan => can(&mut shape),
        Tool::Axe => axe(&mut shape),
        Tool::Seeds(_) => pouch(&mut shape),
        Tool::Find(find) => found(&mut shape, find, look),
        Tool::Piece(piece) => {
            let setting = Setting { look, number: 3, joins: vec![Face::East, Face::West] };
            // Small things are held whole, and large ones as if they were toys.
            let (small, low) = match piece {
                Piece::Torch => (0.75, -0.22),
                Piece::Door => (0.13, -0.08),
                _ => (0.21, -0.08),
            };
            let place = Transform::from_xyz(0.0, low, 0.0).with_scale(Vec3::splat(small));
            shape.add(&piece_shape(piece, &setting), &place);
            if piece == Piece::Torch {
                let burning = place * Transform::from_xyz(0.0, FLAME, 0.0);
                shape.add(&flame(look), &burning);
            }
        }
    }
    shape
}

/// Something found, held by its lower end.
fn found(shape: &mut Shape, find: Find, look: Look) {
    let Some(kind) = find.wild_kind() else { return };
    let wild = Wild { kind, spot: IVec2::ZERO, at: Vec3::ZERO, size: 1.0, turn: 0.6 };
    let foot = Vec3::Y * if wild.height() > 0.3 { -0.16 } else { -0.04 };
    let green = paint(look.choose(0x0058_7A34, 0x0068_B038));
    draw(shape, &wild, Sketch { look, foot, green, fine: true });
}

fn rake(shape: &mut Shape) {
    handle(shape, 0.9);
    shape.stuff = Stuff::Metal;
    let bar = Limb {
        from: Vec3::new(-0.24, -0.9, 0.0),
        to: Vec3::new(0.24, -0.9, 0.0),
        thick: 0.018,
        thin: 0.018,
    };
    shape.limb(bar, 8, paint(STEEL));
    for tooth in 0_u8..8 {
        let from = Vec3::new(-0.22 + f32::from(tooth) * 0.063, -0.9, 0.0);
        let to = from + Vec3::new(0.0, -0.07, -0.05);
        shape.limb(Limb { from, to, thick: 0.009, thin: 0.004 }, 5, paint(STEEL));
    }
}

fn hoe(shape: &mut Shape) {
    handle(shape, 0.9);
    shape.stuff = Stuff::Metal;
    let neck =
        Limb { from: Vec3::Y * -0.88, to: Vec3::new(0.0, -0.96, -0.08), thick: 0.02, thin: 0.014 };
    shape.limb(neck, 7, paint(STEEL));
    shape.ball((Vec3::new(0.0, -1.0, -0.15), Vec3::new(0.1, 0.012, 0.1)), 7, |_| paint(STEEL));
}

fn handle(shape: &mut Shape, long: f32) {
    shape.stuff = Stuff::Wood;
    let stick = Limb { from: Vec3::Y * 0.55, to: Vec3::Y * -long, thick: 0.019, thin: 0.021 };
    shape.limb(stick, 16, paint(WOOD));
}

fn grip(shape: &mut Shape) {
    let bar = Limb {
        from: Vec3::new(-0.07, 0.56, 0.0),
        to: Vec3::new(0.07, 0.56, 0.0),
        thick: 0.02,
        thin: 0.02,
    };
    shape.limb(bar, 8, paint(WOOD) * 0.8);
}

fn axe(shape: &mut Shape) {
    handle(shape, 0.78);
    shape.stuff = Stuff::Metal;
    // From the blunt back over the eye to the wide edge.
    let slices = [
        Slice { along: -0.050, low: -0.036, high: 0.036, thick: 0.021 },
        Slice { along: 0.026, low: -0.036, high: 0.036, thick: 0.023 },
        Slice { along: 0.060, low: -0.043, high: 0.039, thick: 0.013 },
        Slice { along: 0.100, low: -0.066, high: 0.052, thick: 0.008 },
        Slice { along: 0.132, low: -0.090, high: 0.066, thick: 0.004 },
        Slice { along: 0.150, low: -0.100, high: 0.072, thick: 0.0006 },
    ];
    // The edge is curved, and was sharpened to a bright strip.
    plate(shape, &slices, |along, across, thick| {
        let curve = across * across * (along / 0.15).max(0.0) * 2.6;
        Vec3::new(thick, across - 0.70, curve - along)
    });
    let end = Vec3::Y * -0.787;
    shape.stuff = Stuff::Wood;
    shape.ball((end, Vec3::new(0.021, 0.008, 0.021)), 8, |_| paint(WOOD) * 0.9);
}

fn blade(shape: &mut Shape) {
    shape.stuff = Stuff::Metal;
    let steel = paint(STEEL);
    let socket = Limb { from: Vec3::Y * -0.60, to: Vec3::Y * -0.86, thick: 0.029, thin: 0.017 };
    shape.limb(socket, 14, steel * 0.8);
    let slices = [
        (0.0, 0.098, 0.004),
        (0.012, 0.106, 0.004),
        (0.10, 0.108, 0.0035),
        (0.20, 0.103, 0.003),
        (0.255, 0.088, 0.0025),
        (0.295, 0.062, 0.002),
        (0.316, 0.032, 0.0012),
        (0.325, 0.006, 0.0006),
    ];
    let slices = slices.map(|(along, half, thick)| Slice { along, low: -half, high: half, thick });
    // The blade is a little hollow, to carry earth.
    plate(shape, &slices, |along, across, thick| {
        Vec3::new(across, -0.775 - along, thick - across * across * 1.9)
    });
}

/// A cut through a forged plate, `along` metres from where it begins.
#[derive(Clone, Copy)]
struct Slice {
    along: f32,
    low: f32,
    high: f32,
    /// Half its thickness.
    thick: f32,
}

/// Adds a flat piece of steel with clear edges. `place` puts each point, given along the plate,
/// across it and through it.
fn plate(shape: &mut Shape, slices: &[Slice], place: impl Fn(f32, f32, f32) -> Vec3) {
    const ACROSS: u8 = 8;
    let first = slices[0];
    let last = slices[slices.len() - 1];
    let steel = |along: f32| {
        let sharp = (along - first.along) / (last.along - first.along);
        paint(STEEL) * if sharp > 0.86 { 1.45 } else { 0.85 }
    };
    for pair in slices.windows(2) {
        let point = |slice: usize, step: u8, side: f32| {
            let Slice { along, low, high, thick } = pair[slice];
            place(along, low + (high - low) * f32::from(step) / f32::from(ACROSS), thick * side)
        };
        let colour = steel(f32::midpoint(pair[0].along, pair[1].along));
        let middle = (point(0, ACROSS / 2, 0.0) + point(1, ACROSS / 2, 0.0)) / 2.0;
        for step in 0..ACROSS {
            for side in [-1.0, 1.0] {
                let ring = [(0, step), (1, step), (1, step + 1), (0, step + 1)];
                let facet = ring.map(|(slice, step)| point(slice, step, side));
                let inside = ring.map(|(slice, step)| point(slice, step, 0.0));
                let inside = inside.into_iter().sum::<Vec3>() / 4.0;
                shape.facet(facet, inside, colour);
            }
        }
        for step in [0, ACROSS] {
            let ring = [(0, -1.0), (1, -1.0), (1, 1.0), (0, 1.0)];
            shape.facet(ring.map(|(slice, side)| point(slice, step, side)), middle, colour);
        }
    }
    let back = [(first.low, -1.0), (first.high, -1.0), (first.high, 1.0), (first.low, 1.0)];
    let back = back.map(|(across, side)| place(first.along, across, first.thick * side));
    let inside = place(slices[1].along, 0.0, 0.0);
    shape.facet(back, inside, steel(first.along));
}

fn can(shape: &mut Shape) {
    shape.stuff = Stuff::Metal;
    let tin = paint(0x0068_A090);
    let body = Limb { from: Vec3::Y * -0.28, to: Vec3::Y * -0.04, thick: 0.13, thin: 0.12 };
    shape.limb(body, 40, tin);
    shape.ball((Vec3::Y * -0.28, Vec3::new(0.13, 0.008, 0.13)), 20, |_| tin * 0.7);
    shape.ball((Vec3::Y * -0.05, Vec3::new(0.12, 0.012, 0.12)), 20, |_| tin * 0.45);
    let spout = Limb {
        from: Vec3::new(0.0, -0.23, -0.1),
        to: Vec3::new(0.0, -0.01, -0.34),
        thick: 0.026,
        thin: 0.016,
    };
    shape.limb(spout, 20, tin * 1.1);
    let rose = Limb { from: spout.to, to: Vec3::new(0.0, 0.02, -0.375), thick: 0.018, thin: 0.045 };
    shape.limb(rose, 28, paint(0x00C0_9A50));
    let bow = [
        Vec3::new(0.0, -0.05, 0.1),
        Vec3::new(0.0, 0.06, 0.08),
        Vec3::new(0.0, 0.08, 0.0),
        Vec3::new(0.0, 0.05, -0.08),
        Vec3::new(0.0, -0.05, -0.1),
    ];
    shape.cord(&bow, 0.012, tin * 0.85);
}

fn pouch(shape: &mut Shape) {
    shape.stuff = Stuff::Cloth;
    let cloth = paint(CLOTH);
    shape.ball((Vec3::Y * -0.12, Vec3::new(0.09, 0.1, 0.08)), 22, |way| {
        cloth * (0.85 + way.y * 0.15)
    });
    let neck = Limb { from: Vec3::Y * -0.045, to: Vec3::Y * 0.01, thick: 0.04, thin: 0.065 };
    shape.limb(neck, 12, cloth * 1.05);
    let string = Limb { from: Vec3::Y * -0.045, to: Vec3::Y * -0.03, thick: 0.046, thin: 0.046 };
    shape.limb(string, 12, paint(0x0080_3A28));
}
