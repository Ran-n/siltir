/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:49.740096
+ Revised: 	2026/12/28 00:20:40.935414
*/

//! Everything built in one world.

use crate::part::{Part, quarter};
use crate::piece::{Form, Piece};
use glam::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A place on the building grid: whole metres east and south, half metres up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Place {
    /// The place that holds a point.
    #[must_use]
    pub fn at(point: Vec3) -> Self {
        let at = (point * Vec3::new(1.0, 2.0, 1.0)).floor().as_ivec3();
        Self { x: at.x, y: at.y, z: at.z }
    }

    /// The middle of its floor.
    #[must_use]
    pub fn foot(self) -> Vec3 {
        IVec3::new(self.x, self.y, self.z).as_vec3() * Vec3::new(1.0, 0.5, 1.0)
            + Vec3::new(0.5, 0.0, 0.5)
    }

    /// The place some steps up.
    #[must_use]
    pub const fn up(self, steps: i32) -> Self {
        Self { y: self.y + steps, ..self }
    }

    /// The place beside it on one of the four sides.
    #[must_use]
    pub const fn beside(self, side: Face) -> Self {
        match side {
            Face::East => Self { x: self.x + 1, ..self },
            Face::West => Self { x: self.x - 1, ..self },
            Face::South => Self { z: self.z + 1, ..self },
            Face::North => Self { z: self.z - 1, ..self },
        }
    }
}

/// A side of a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    South,
    East,
    North,
    West,
}

impl Face {
    /// The four sides, by the quarter turns that lead to them from the south.
    pub const ALL: [Self; 4] = [Self::South, Self::East, Self::North, Self::West];

    /// The way out.
    #[must_use]
    pub fn way(self) -> Vec3 {
        match self {
            Self::South => Vec3::Z,
            Self::East => Vec3::X,
            Self::North => Vec3::NEG_Z,
            Self::West => Vec3::NEG_X,
        }
    }
}

/// One piece that stands somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Built {
    pub piece: Piece,
    /// Quarter turns to the left. Without any, its front is to the south.
    pub turn: u8,
    /// Whether a door is open.
    #[serde(default)]
    pub open: bool,
}

/// What a line of sight meets first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub place: Place,
    pub built: Built,
    pub point: Vec3,
    /// The way the surface faces there.
    pub out: Vec3,
}

/// Everything built, by the lowest place of each piece.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Builds(BTreeMap<Place, Built>);

/// The highest piece, in half metres.
const TALLEST: i32 = 4;

/// The parts of a hopper: four walls round its mouth, the funnel under them and the spout.
const HOPPER: [[Vec3; 2]; 6] = [
    [Vec3::new(-0.5, 0.5, -0.5), Vec3::new(-0.4, 1.0, 0.5)],
    [Vec3::new(0.4, 0.5, -0.5), Vec3::new(0.5, 1.0, 0.5)],
    [Vec3::new(-0.4, 0.5, -0.5), Vec3::new(0.4, 1.0, -0.4)],
    [Vec3::new(-0.4, 0.5, 0.4), Vec3::new(0.4, 1.0, 0.5)],
    [Vec3::new(-0.3, 0.3, -0.3), Vec3::new(0.3, 0.5, 0.3)],
    [Vec3::new(-0.13, 0.0, -0.13), Vec3::new(0.13, 0.3, 0.13)],
];

impl Builds {
    /// The piece that fills a place, with its lowest place.
    #[must_use]
    pub fn holding(&self, place: Place) -> Option<(Place, Built)> {
        (0..TALLEST).find_map(|down| {
            let foot = place.up(-down);
            let built = *self.0.get(&foot)?;
            (built.piece.height() > down).then_some((foot, built))
        })
    }

    /// Whether a piece would have room.
    #[must_use]
    pub fn has_room(&self, piece: Piece, place: Place) -> bool {
        (0..piece.height()).all(|up| self.holding(place.up(up)).is_none())
    }

    /// Puts a piece somewhere. It checks nothing, so look at [`Self::has_room`] first.
    pub fn put(&mut self, place: Place, built: Built) {
        self.0.insert(place, built);
    }

    /// Takes a piece away, given its lowest place.
    pub fn take(&mut self, place: Place) -> Option<Built> {
        self.0.remove(&place)
    }

    /// Opens or closes a door, given its lowest place. The answer is whether there was one.
    pub fn swing(&mut self, place: Place) -> bool {
        match self.0.get_mut(&place) {
            Some(door) if door.piece == Piece::Door => {
                door.open = !door.open;
                true
            }
            _ => false,
        }
    }

    /// Everything built.
    pub fn iter(&self) -> impl Iterator<Item = (Place, Built)> + '_ {
        self.0.iter().map(|(place, built)| (*place, *built))
    }

    /// Whether a point is inside the space of a piece, even where the piece is hollow.
    #[must_use]
    pub fn covers(&self, point: Vec3) -> bool {
        self.holding(Place::at(point)).is_some()
    }

    /// The solid parts of a piece where it stands.
    #[must_use]
    pub fn parts(&self, place: Place, built: Built) -> Vec<Part> {
        let foot = place.foot();
        let part = |low: Vec3, high: Vec3| Part {
            middle: foot + quarter(built.turn) * low.midpoint(high),
            half: (high - low) / 2.0,
            turn: built.turn,
            is_wedge: false,
        };
        let full = |high: f32| part(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, high, 0.5));
        match built.piece {
            Piece::Plain(Form::Block, _) => vec![full(1.0)],
            Piece::Plain(Form::Slab, _) => vec![full(0.5)],
            // Feet glide over a slope and stumble over steps, so stairs feel like a slope.
            Piece::Plain(Form::Stairs | Form::Roof, _) => {
                vec![Part { is_wedge: true, ..full(1.0) }]
            }
            Piece::Fence => self.fence(place),
            Piece::Door if built.open => {
                vec![part(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(-0.38, 2.0, 0.5))]
            }
            Piece::Door => vec![part(Vec3::new(-0.5, 0.0, 0.32), Vec3::new(0.5, 2.0, 0.5))],
            Piece::Ladder => vec![part(Vec3::new(-0.4, 0.0, -0.5), Vec3::new(0.4, 1.0, -0.4))],
            Piece::Chest => vec![part(Vec3::new(-0.45, 0.0, -0.36), Vec3::new(0.45, 0.72, 0.36))],
            Piece::Hopper => HOPPER.map(|[low, high]| part(low, high)).to_vec(),
            Piece::Torch => vec![part(Vec3::new(-0.07, 0.0, -0.07), Vec3::new(0.07, 0.7, 0.07))],
        }
    }

    fn fence(&self, place: Place) -> Vec<Part> {
        let foot = place.foot();
        let block = |out: Vec3, half: Vec3| Part {
            middle: foot + out + Vec3::Y * half.y,
            half,
            turn: 0,
            is_wedge: false,
        };
        let post = block(Vec3::ZERO, Vec3::new(0.09, 0.55, 0.09));
        let rails = self.fence_joins(place).map(|side| {
            let out = side.way() * 0.25;
            block(out, out.abs().max(Vec3::new(0.05, 0.5, 0.05)))
        });
        std::iter::once(post).chain(rails).collect()
    }

    /// The sides on which a fence is joined to its neighbour.
    pub fn fence_joins(&self, place: Place) -> impl Iterator<Item = Face> + '_ {
        Face::ALL.into_iter().filter(move |side| {
            let beside = self.holding(place.beside(*side));
            beside.is_some_and(|(_, built)| match built.piece {
                Piece::Fence | Piece::Door | Piece::Plain(Form::Block, _) => true,
                Piece::Plain(..) | Piece::Ladder | Piece::Torch | Piece::Chest | Piece::Hopper => {
                    false
                }
            })
        })
    }

    /// Every solid part close to a point, for bodies to bump into. Torches are too small for that.
    pub fn parts_around(&self, point: Vec3) -> impl Iterator<Item = Part> + '_ {
        self.around(point)
            .filter(|(_, built)| built.piece != Piece::Torch)
            .flat_map(|(place, built)| self.parts(place, built))
    }

    fn around(&self, point: Vec3) -> impl Iterator<Item = (Place, Built)> + '_ {
        let middle = Place::at(point);
        (0..9).flat_map(move |side| {
            let (x, z) = (middle.x + side % 3 - 1, middle.z + side / 3 - 1);
            (-TALLEST..=2).filter_map(move |up| {
                let place = Place { x, y: middle.y + up, z };
                Some((place, *self.0.get(&place)?))
            })
        })
    }

    /// Whether there is a ladder to climb at a point.
    #[must_use]
    pub fn climbs(&self, point: Vec3) -> bool {
        self.holding(Place::at(point)).is_some_and(|(_, built)| built.piece == Piece::Ladder)
    }

    fn with_parts(&self, (place, built): (Place, Built)) -> Vec<(Place, Built, Part)> {
        self.parts(place, built).into_iter().map(|part| (place, built, part)).collect()
    }

    /// The first piece on a line of sight.
    #[must_use]
    pub fn aim(&self, from: Vec3, way: Vec3, reach: f32) -> Option<Hit> {
        const STEP: f32 = 0.02;
        if self.0.is_empty() {
            return None;
        }
        let steps = (0_u16..).map(|step| f32::from(step) * STEP).take_while(|away| *away <= reach);
        let mut here = None;
        let mut near: Vec<(Place, Built, Part)> = Vec::new();
        steps.map(|away| from + way * away).find_map(|point| {
            // What is close stays the same until the line enters the next place.
            if here.replace(Place::at(point)) != Some(Place::at(point)) {
                near = self.around(point).flat_map(|one| self.with_parts(one)).collect();
            }
            let (place, built, part) =
                near.iter().find(|(_, _, part)| part.distance(point) <= 0.0)?;
            let out = part.outward(point).unwrap_or(-way);
            Some(Hit { place: *place, built: *built, point, out })
        })
    }
}
