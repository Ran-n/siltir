/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:14.785609
+ Revised: 	2026/12/27 19:49:14.785609
*/

//! The small things on the ground: tall grass, flowers, mushrooms, sticks and pebbles.
//!
//! There is at most one on each square metre, so its square is its name. Whatever is drawn on the
//! ground comes from here, because a player can take all of it.

use crate::cell::Ground;
use crate::landform::WATER_LEVEL;
use crate::noise::{layered, plane, ramp};
use crate::scatter::Scatter;
use crate::seed::{mix, unit_at};
use crate::strata::{Column, Strata};
use glam::{IVec2, Vec2, Vec3};

/// A wild flower.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bloom {
    Daisy,
    Buttercup,
    Poppy,
    Violet,
    Mallow,
}

impl Bloom {
    /// Every flower.
    pub const ALL: [Self; 5] =
        [Self::Daisy, Self::Buttercup, Self::Poppy, Self::Violet, Self::Mallow];
}

/// What a small thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WildKind {
    TallGrass,
    Flower(Bloom),
    Mushroom,
    Stick,
    Pebble,
}

impl WildKind {
    /// Whether it needs living turf under it.
    #[must_use]
    pub const fn needs_turf(self) -> bool {
        !matches!(self, Self::Stick | Self::Pebble)
    }

    /// Whether there is a new one some days after it was taken.
    #[must_use]
    pub const fn comes_back(self) -> bool {
        !matches!(self, Self::Pebble)
    }
}

/// One small thing in its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wild {
    pub kind: WildKind,
    /// The square metre it is on.
    pub spot: IVec2,
    pub at: Vec3,
    pub size: f32,
    /// The turn around its own axis, in radians.
    pub turn: f32,
}

impl Wild {
    /// How far it reaches above the ground, in metres.
    #[must_use]
    pub fn height(&self) -> f32 {
        let height = match self.kind {
            WildKind::TallGrass => 0.75,
            WildKind::Flower(_) => 0.42,
            WildKind::Mushroom => 0.16,
            WildKind::Stick => 0.06,
            WildKind::Pebble => 0.09,
        };
        height * self.size
    }
}

impl Scatter {
    /// The small thing that belongs on a square metre, if there is one.
    #[must_use]
    pub fn wild(&self, strata: &Strata, spot: IVec2) -> Option<Wild> {
        let number = |purpose: u64| unit_at(self.places ^ mix(100 + purpose), spot.x, spot.y);
        let chance = number(3);
        // Most squares are plain, and saying so early spares the work of finding their ground.
        if chance > MOST {
            return None;
        }
        let aside = Vec2::new(number(1), number(2)) - 0.5;
        let place = spot.as_vec2() + 0.5 + aside * 0.7;
        let column = strata.column(place);
        if column.form.height < WATER_LEVEL + 0.35 || column.steepness > 0.75 {
            return None;
        }
        let kind = match strata.top(&column) {
            Ground::Turf => self.on_turf(&column, place, chance)?,
            Ground::Snow => return None,
            _ => (chance < 0.025).then_some(WildKind::Pebble)?,
        };
        let at = Vec3::new(place.x, column.form.height, place.y);
        let turn = number(5) * std::f32::consts::TAU;
        Some(Wild { kind, spot, at, size: 0.75 + number(4) * 0.5, turn })
    }

    fn on_turf(&self, column: &Column, place: Vec2, chance: f32) -> Option<WildKind> {
        let moisture = column.form.moisture;
        let grove = self.grove(place);
        let meadow = ramp(plane(self.looks ^ 77, place / 11.0), 0.08, 0.55) * moisture;
        let rank = ramp(layered(self.looks ^ 78, place / 10.0, 2), 0.0, 0.4) * moisture;
        let mut left = chance;
        let mut falls = |share: f32| {
            left -= share;
            left < 0.0
        };
        if falls(0.005 + grove * 0.035) {
            Some(WildKind::Stick)
        } else if falls(grove * moisture * 0.03) {
            Some(WildKind::Mushroom)
        } else if falls(0.006) {
            Some(WildKind::Pebble)
        } else if falls(0.006 + meadow * 0.34) {
            Some(WildKind::Flower(self.bloom(place, chance)))
        } else if falls(rank * 0.36) {
            Some(WildKind::TallGrass)
        } else {
            None
        }
    }

    /// Flowers of one kind keep together, with a few strangers among them.
    fn bloom(&self, place: Vec2, chance: f32) -> Bloom {
        let kinds = Bloom::ALL;
        let along = plane(self.looks ^ 79, place / 24.0) * 3.6 + 2.5 + (chance * 97.0).fract();
        let nearest = (0_u8..5).min_by(|a, b| {
            let away = |kind: u8| (f32::from(kind) + 0.5 - along.rem_euclid(5.0)).abs();
            away(*a).total_cmp(&away(*b))
        });
        kinds[usize::from(nearest.unwrap_or(0))]
    }
}

/// No square with a higher number has anything on it.
const MOST: f32 = 0.8;
