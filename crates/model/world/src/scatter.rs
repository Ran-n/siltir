/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:12.372832
+ Revised: 	2026/12/27 19:49:12.372832
*/

//! Where trees and rocks stand. Like the land, they follow from the seed alone.
//!
//! The small things on the ground between them are in [`crate::wild`].

use crate::land::Land;
use crate::landform::{Landforms, WATER_LEVEL};
use crate::noise::{layered, ramp};
use crate::seed::{WorldSeed, mix, unit_at};
use crate::strata::{Column, Strata};
use glam::{IVec2, Vec2, Vec3};

/// The side of a patch, the square of land whose plants are worked out together, in metres.
pub const PATCH: f32 = 16.0;

/// How many trees or rocks fit along each side of a patch.
const STEPS: i32 = 6;

/// The side of the square each tree or rock has for itself, in metres.
pub const SPACING: f32 = 16.0 / 6.0;

/// Something that grows or lies on the land.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A round leafy tree.
    Broadleaf,
    /// The same, in blossom.
    Blossom,
    /// The same, in autumn gold, on dry land.
    Golden,
    Pine,
    Rock,
}

impl Kind {
    /// Whether it is a tree.
    #[must_use]
    pub const fn is_tree(self) -> bool {
        !matches!(self, Self::Rock)
    }
}

/// One tree or rock in its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    pub kind: Kind,
    /// The square it has for itself, which is also its name.
    pub spot: IVec2,
    pub at: Vec3,
    pub size: f32,
    /// The turn around its own axis, in radians.
    pub turn: f32,
    /// A repeatable number for choosing between looks.
    pub variant: u32,
}

impl Thing {
    /// Whether the ground it grew on is still under it and it is not buried.
    #[must_use]
    pub fn stands(&self, land: &Land) -> bool {
        land.density(self.at - Vec3::Y * 0.5) > 0.35 && land.density(self.at + Vec3::Y * 1.2) < 0.5
    }

    /// The radius of the part a player bumps into.
    #[must_use]
    pub fn girth(&self) -> f32 {
        match self.kind {
            Kind::Rock => 0.75 * self.size,
            Kind::Pine => 0.24 * self.size,
            Kind::Broadleaf | Kind::Blossom | Kind::Golden => 0.3 * self.size,
        }
    }
}

/// Works out what stands on the land of one seed.
#[derive(Clone, Copy, Debug)]
pub struct Scatter {
    pub(crate) places: u64,
    groves: u64,
    pub(crate) looks: u64,
}

impl Scatter {
    /// What grows from `seed`.
    #[must_use]
    pub fn new(seed: WorldSeed) -> Self {
        Self { places: seed.stream(40), groves: seed.stream(41), looks: seed.stream(42) }
    }

    /// The trees and rocks on one patch.
    #[must_use]
    pub fn patch(&self, strata: &Strata, patch: IVec2) -> Vec<Thing> {
        (0..STEPS)
            .flat_map(|z| (0..STEPS).map(move |x| patch * STEPS + IVec2::new(x, z)))
            .filter_map(|spot| self.thing(strata, spot))
            .collect()
    }

    /// The tree or rock that belongs on a square, if there is one.
    #[must_use]
    pub fn thing(&self, strata: &Strata, spot: IVec2) -> Option<Thing> {
        let number = |purpose: u64| unit_at(self.places ^ mix(purpose), spot.x, spot.y);
        let place = (spot.as_vec2() + Vec2::new(number(1), number(2)) * 0.85) * SPACING;
        let column = strata.column(place);
        if column.form.height < WATER_LEVEL + 0.9 || column.steepness > 0.8 {
            return None;
        }
        let kind = self.kind(&column, place, number(3))?;
        let size = 0.75 + number(4) * 0.7;
        let at = Vec3::new(place.x, column.form.height, place.y);
        let variant = u32::try_from(mix(self.looks ^ u64::from(number(5).to_bits())) >> 32);
        let turn = number(6) * std::f32::consts::TAU;
        Some(Thing { kind, spot, at, size, turn, variant: variant.unwrap_or(0) })
    }

    /// How much of the land around a place is wood, from 0 to 1.
    #[must_use]
    pub fn grove(&self, place: Vec2) -> f32 {
        ramp(layered(self.groves, place / 75.0, 3), 0.02, 0.4)
    }

    fn kind(&self, column: &Column, place: Vec2, chance: f32) -> Option<Kind> {
        let form = column.form;
        let grove = self.grove(place);
        let high = ramp(form.height, 24.0, 40.0).max(form.mountain);
        if form.height > 58.0 {
            return (chance < 0.015).then_some(Kind::Rock);
        }
        if chance < grove * 0.4 + high * 0.12 {
            return Some(self.tree(form.moisture, high, place));
        }
        (chance > 0.985).then_some(Kind::Rock)
    }

    fn tree(&self, moisture: f32, high: f32, place: Vec2) -> Kind {
        let family = layered(self.looks, place / 48.0, 2) + high * 0.9;
        if moisture < 0.3 {
            Kind::Golden
        } else if family > 0.3 {
            Kind::Pine
        } else if family < -0.24 {
            Kind::Blossom
        } else {
            Kind::Broadleaf
        }
    }
}

/// A pleasant place to begin: gentle green land with water close by. It is searched for outwards
/// from the middle of the map, so a seed always begins in the same place.
#[must_use]
pub fn starting_place(seed: WorldSeed) -> Vec3 {
    let landforms = Landforms::new(seed);
    let scatter = Scatter::new(seed);
    let is_open = |place: Vec2| {
        let around = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
        around.iter().all(|way| scatter.grove(place + *way * 14.0) < 0.02)
    };
    let spiral = |step: f32| {
        let angle = step * 2.399_963;
        Vec2::new(angle.cos(), angle.sin()) * 14.0 * step.sqrt()
    };
    let steps = || (0..6000_u16).map(f32::from).map(spiral);
    let place = steps()
        .find(|place| is_open(*place) && is_pleasant(&landforms, *place))
        .or_else(|| steps().find(|place| landforms.at(*place).height > WATER_LEVEL + 1.0))
        .unwrap_or_default();
    Vec3::new(place.x, landforms.at(place).height, place.y)
}

fn is_pleasant(landforms: &Landforms, place: Vec2) -> bool {
    let around = |distance: f32| {
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .map(|way| landforms.at(place + way * distance).height)
    };
    let here = landforms.at(place);
    let gentle = around(9.0).iter().all(|height| (height - here.height).abs() < 1.1);
    let water = around(34.0).iter().any(|height| *height < WATER_LEVEL);
    gentle && water && here.moisture > 0.5 && (1.5..6.0).contains(&here.height)
}
