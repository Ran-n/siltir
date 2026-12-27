/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.922064
+ Revised: 	2026/12/28 00:20:43.895548
*/

//! The shapes of the pieces players build with. Each has its foot at the origin and its front
//! towards +Z.

use crate::shape::{Limb, Shape, Stuff};
use crate::{Dice, Look, paint};
use bevy::prelude::*;
use siltir_building::part::quarter;
use siltir_building::{Face, Form, Matter, Piece};

/// The height of a layer of boards or a course of stones.
const LAYER: f32 = 0.25;

/// How a piece is drawn.
#[derive(Clone, Debug)]
pub struct Setting {
    pub look: Look,
    /// Makes one piece differ a little from the next.
    pub number: u64,
    /// The sides on which a fence is joined, before the piece is turned.
    pub joins: Vec<Face>,
}

/// The shape of a piece.
#[must_use]
pub fn piece_shape(piece: Piece, setting: &Setting) -> Shape {
    let mut maker =
        Maker { shape: Shape::default(), dice: Dice::new(setting.number), look: setting.look };
    match piece {
        Piece::Plain(Form::Roof, matter) => maker.roof(matter),
        Piece::Plain(form, matter) => maker.solid(form, matter),
        Piece::Fence => maker.fence(&setting.joins),
        Piece::Door => maker.door(),
        Piece::Ladder => maker.ladder(),
        Piece::Torch => maker.torch(),
        Piece::Chest => maker.chest(),
        Piece::Hopper => maker.hopper(),
    }
    maker.shape
}

struct Maker {
    shape: Shape,
    dice: Dice,
    look: Look,
}

/// A box by its two outermost corners.
type Space = [Vec3; 2];

impl Maker {
    fn wood(&mut self) -> Vec3 {
        paint(self.look.choose(0x009A_7248, 0x00E0_A060)) * self.dice.between(0.82, 1.15)
    }

    fn stone(&mut self) -> Vec3 {
        let shade = self.dice.between(0.8, 1.14);
        paint(self.look.choose(0x0096_9088, 0x00B8_B4BE)) * shade
    }

    /// Boards or stones that fill whole layers.
    fn solid(&mut self, form: Form, matter: Matter) {
        let layers: &[(u8, f32)] = match form {
            Form::Slab => &[(0, 0.5), (1, 0.5)],
            // The upper half of a stair is only half as deep.
            Form::Stairs => &[(0, 0.5), (1, 0.5), (2, 0.0), (3, 0.0)],
            Form::Block | Form::Roof => &[(0, 0.5), (1, 0.5), (2, 0.5), (3, 0.5)],
        };
        for (index, (layer, front)) in layers.iter().enumerate() {
            let low = f32::from(*layer) * LAYER;
            let next = layers.get(index + 1);
            let seen = next.is_none_or(|(_, above)| above < front);
            let space = [Vec3::new(-0.5, low, -0.5), Vec3::new(0.5, low + LAYER, *front)];
            match matter {
                Matter::Wood if seen => self.floor(space),
                Matter::Wood => self.board(space, Vec3::X),
                Matter::Stone => self.course(space, *layer),
            }
        }
    }

    /// Four boards side by side, or fewer where there is less room.
    fn floor(&mut self, [low, high]: Space) {
        for number in 0_u8..4 {
            let from = low.z + f32::from(number) * LAYER;
            if from < high.z - 0.01 {
                self.board([low.with_z(from), high.with_z(from + LAYER)], Vec3::X);
            }
        }
    }

    /// One layer of stones, whose joints are over the middles of the stones below.
    fn course(&mut self, [low, high]: Space, layer: u8) {
        let cuts: &[f32] =
            if layer.is_multiple_of(2) { &[-0.5, 0.02, 0.5] } else { &[-0.5, -0.24, 0.27, 0.5] };
        for pair in cuts.windows(2) {
            let colour = self.stone();
            let space = [low.with_x(pair[0]), high.with_x(pair[1])];
            self.brick(space, Stuff::Stone, colour);
        }
    }

    fn brick(&mut self, [low, high]: Space, stuff: Stuff, colour: Vec3) {
        let mut one = Shape::of(stuff);
        let half = (high - low) / 2.0;
        let bevel = self.look.choose(0.012_f32, 0.03).min(half.min_element() * 0.4);
        one.brick((Vec3::ZERO, half), bevel, colour);
        self.lay(one, &Transform::from_translation(low.midpoint(high)));
    }

    /// A board whose grain runs along one of the axes.
    fn board(&mut self, [low, high]: Space, along: Vec3) {
        let colour = self.wood();
        self.painted_board([low, high], along, colour);
    }

    fn painted_board(&mut self, [low, high]: Space, along: Vec3, colour: Vec3) {
        let turn = Quat::from_rotation_arc(Vec3::Y, along);
        let half = (turn.inverse() * (high - low) / 2.0).abs();
        let mut one = Shape::of(Stuff::Wood);
        let bevel = self.look.choose(0.008_f32, 0.022).min(half.min_element() * 0.6);
        one.brick((Vec3::ZERO, half), bevel, colour);
        self.lay(one, &Transform::from_translation(low.midpoint(high)).with_rotation(turn));
    }

    /// Adds a part with a grain of its own.
    fn lay(&mut self, mut one: Shape, place: &Transform) {
        let aside = Vec3::new(self.dice.around(9.0), self.dice.around(9.0), self.dice.around(9.0));
        one.fix_grain(aside);
        self.shape.add(&one, place);
    }

    fn roof(&mut self, matter: Matter) {
        let (stuff, inside) = match matter {
            Matter::Wood => (Stuff::Wood, self.wood()),
            Matter::Stone => (Stuff::Stone, self.stone()),
        };
        self.wedge(stuff, inside);
        let cover = match matter {
            Matter::Wood => paint(self.look.choose(0x0080_4A34, 0x00DC_6440)),
            Matter::Stone => paint(self.look.choose(0x0058_606A, 0x0078_88A8)),
        };
        // Rows from the eaves up, each lying over the one below.
        let up = Vec3::new(0.0, 1.0, -1.0).normalize();
        let out = Vec3::new(0.0, 1.0, 1.0).normalize();
        let lean = Quat::from_rotation_arc(Vec3::Y, (up - out * 0.07).normalize());
        for row in 0_u8..5 {
            let cuts: &[f32] = if row % 2 == 0 {
                &[-0.5, -0.17, 0.17, 0.5]
            } else {
                &[-0.5, -0.33, 0.0, 0.33, 0.5]
            };
            let middle = Vec3::Z * 0.5 + up * (f32::from(row) * 0.283 + 0.141) + out * 0.022;
            for pair in cuts.windows(2) {
                let colour = cover * self.dice.between(0.78, 1.15);
                let mut one = Shape::of(stuff);
                let half = Vec3::new((pair[1] - pair[0]) / 2.0 - 0.002, 0.165, 0.016);
                one.brick((Vec3::ZERO, half), self.look.choose(0.005, 0.011), colour);
                let at = middle + Vec3::X * f32::midpoint(pair[0], pair[1]);
                self.lay(one, &Transform::from_translation(at).with_rotation(lean));
            }
        }
    }

    /// What is under the cover of a roof.
    fn wedge(&mut self, stuff: Stuff, colour: Vec3) {
        let mut one = Shape::of(stuff);
        let point = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let inside = Vec3::new(0.0, 0.3, -0.2);
        for x in [-0.5, 0.5] {
            let side = [point(x, 0.0, 0.5), point(x, 1.0, -0.5), point(x, 0.0, -0.5)];
            one.facet([side[0], side[1], side[2], side[2]], inside, colour);
        }
        let rect = |low: Vec3, high: Vec3, middle: [Vec3; 2]| [low, middle[0], high, middle[1]];
        let back = [point(0.5, 0.0, -0.5), point(-0.5, 1.0, -0.5)];
        one.facet(rect(point(-0.5, 0.0, -0.5), point(0.5, 1.0, -0.5), back), inside, colour);
        let below = [point(0.5, 0.0, -0.5), point(-0.5, 0.0, 0.5)];
        one.facet(rect(point(-0.5, 0.0, -0.5), point(0.5, 0.0, 0.5), below), inside, colour);
        self.lay(one, &Transform::IDENTITY);
    }

    fn fence(&mut self, joins: &[Face]) {
        let thick = self.look.choose(0.075, 0.095);
        self.board([Vec3::new(-thick, 0.0, -thick), Vec3::new(thick, 1.06, thick)], Vec3::Y);
        let cap = thick + 0.02;
        self.board([Vec3::new(-cap, 1.05, -cap), Vec3::new(cap, 1.10, cap)], Vec3::X);
        for side in joins {
            let along = side.way();
            let across = Vec3::new(along.z, 0.0, along.x).abs() * thick * 0.45;
            for high in [0.42, 0.82] {
                let ends = [Vec3::ZERO, along * 0.5];
                let low = ends[0].min(ends[1]) - across + Vec3::Y * (high - 0.065);
                let top = ends[0].max(ends[1]) + across + Vec3::Y * (high + 0.065);
                self.board([low, top], along.abs());
            }
        }
    }

    fn door(&mut self) {
        for number in 0_u8..4 {
            let x = -0.5 + f32::from(number) * LAYER;
            let space = [Vec3::new(x, 0.02, 0.38), Vec3::new(x + LAYER, 1.98, 0.45)];
            self.board(space, Vec3::Y);
        }
        for high in [0.3, 1.0, 1.7] {
            let colour = self.wood() * 0.72;
            for z in [0.35, 0.45] {
                let space =
                    [Vec3::new(-0.46, high - 0.07, z), Vec3::new(0.46, high + 0.07, z + 0.03)];
                self.painted_board(space, Vec3::X, colour);
            }
        }
        self.shape.stuff = Stuff::Metal;
        for z in [0.32, 0.51] {
            let steel = paint(0x0050_5458);
            self.shape.ball((Vec3::new(0.36, 1.0, z), Vec3::new(0.035, 0.035, 0.03)), 9, |_| steel);
        }
    }

    fn ladder(&mut self) {
        let thick = self.look.choose(0.028, 0.038);
        for x in [-0.32, 0.32] {
            let space = [Vec3::new(x - thick, 0.0, -0.49), Vec3::new(x + thick, 1.0, -0.42)];
            self.board(space, Vec3::Y);
        }
        for rung in 0_u8..4 {
            let high = 0.125 + f32::from(rung) * LAYER;
            let space =
                [Vec3::new(-0.38, high - thick, -0.44), Vec3::new(0.38, high + thick, -0.39)];
            self.board(space, Vec3::X);
        }
    }

    fn torch(&mut self) {
        let wood = self.wood();
        let stick = Limb { from: Vec3::Y * -0.06, to: Vec3::Y * 0.5, thick: 0.03, thin: 0.036 };
        self.shape.stuff = Stuff::Wood;
        self.shape.limb(stick, 10, wood);
        self.shape.stuff = Stuff::Straw;
        let straw = paint(self.look.choose(0x0070_5030, 0x00A0_7038));
        let head = Limb { from: Vec3::Y * 0.46, to: Vec3::Y * 0.62, thick: 0.045, thin: 0.06 };
        self.shape.limb(head, 12, straw);
        self.shape.ball((Vec3::Y * 0.62, Vec3::new(0.06, 0.02, 0.06)), 8, |_| straw * 0.4);
    }
}

impl Maker {
    fn chest(&mut self) {
        let gap = 0.004;
        for low in [0.0, LAYER] {
            let space = [Vec3::new(-0.43, low, -0.34), Vec3::new(0.43, low + LAYER - gap, 0.34)];
            self.board(space, Vec3::X);
        }
        // The lid is a little wider, and lower towards the front and the back.
        for (low, deep, high) in [(0.5, 0.36, 0.12), (0.62, 0.27, 0.1)] {
            let colour = self.wood() * 0.86;
            let space = [Vec3::new(-0.45, low, -deep), Vec3::new(0.45, low + high, deep)];
            self.painted_board(space, Vec3::X, colour);
        }
        let iron = paint(self.look.choose(0x0054_585C, 0x0070_7884));
        for x in [-0.3, 0.3] {
            let low = Vec3::new(x - 0.035, 0.0, -0.375);
            self.brick([low, Vec3::new(x + 0.035, 0.625, 0.375)], Stuff::Metal, iron);
        }
        let lock = [Vec3::new(-0.07, 0.38, 0.33), Vec3::new(0.07, 0.56, 0.385)];
        self.brick(lock, Stuff::Metal, paint(0x00C8_9C48));
    }
}

impl Maker {
    /// A wooden mouth on a funnel, bound with iron.
    fn hopper(&mut self) {
        for (low, high) in [(0.5, 0.746), (0.75, 1.0)] {
            for (near, far) in [(-0.5, -0.41), (0.41, 0.5)] {
                self.board([Vec3::new(-0.5, low, near), Vec3::new(0.5, high, far)], Vec3::X);
                self.board([Vec3::new(near, low, -0.41), Vec3::new(far, high, 0.41)], Vec3::Z);
            }
        }
        // The funnel steps in towards the spout, as deep boards would be cut.
        for (low, wide) in [(0.4, 0.42), (0.3, 0.33), (0.2, 0.24)] {
            let colour = self.wood() * 0.8;
            let space = [Vec3::new(-wide, low, -wide), Vec3::new(wide, low + 0.1, wide)];
            self.painted_board(space, Vec3::X, colour);
        }
        let iron = paint(self.look.choose(0x0054_585C, 0x0070_7884));
        self.brick([Vec3::new(-0.13, 0.0, -0.13), Vec3::new(0.13, 0.2, 0.13)], Stuff::Metal, iron);
        for side in [-0.515, 0.435] {
            for along in [-0.36, 0.36] {
                let low = Vec3::new(along - 0.03, 0.5, side);
                self.brick([low, low + Vec3::new(0.06, 0.5, 0.08)], Stuff::Metal, iron);
            }
        }
    }
}

/// How high over the foot of a torch its flame begins.
pub const FLAME: f32 = 0.62;

/// The flame of a torch, with its lower end at the origin.
#[must_use]
pub fn flame(look: Look) -> Shape {
    let mut shape = Shape::default();
    let wide = look.choose(0.045, 0.065);
    let (low, high) = (paint(0x00FF_E890), paint(0x00FF_8020));
    shape.ball((Vec3::Y * 0.08, Vec3::new(wide, 0.11, wide)), 12, |way| {
        low.lerp(high, way.y * 0.5 + 0.5)
    });
    // Drawn out to a point above.
    shape.bend(|at| {
        let rise = (at.y / 0.19).clamp(0.0, 1.0);
        Vec3::new(at.x * (1.0 - rise * 0.6), at.y * (1.0 + rise * 0.35), at.z * (1.0 - rise * 0.6))
    });
    shape
}

/// The sides on which a turned piece is joined, as the piece itself sees them.
#[must_use]
pub fn seen_from_piece(joins: impl Iterator<Item = Face>, turn: u8) -> Vec<Face> {
    let back = quarter(turn).inverse();
    let own = |side: Face| {
        let way = back * side.way();
        Face::ALL.into_iter().find(|one| one.way().dot(way) > 0.9)
    };
    joins.filter_map(own).collect()
}
