/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:14.641806
+ Revised: 	2026/12/27 19:49:14.641806
*/

//! How warm it is, in degrees Celsius.
//!
//! The climate and the height set the average of a place and the hour moves it up and down. Deep
//! under the ground it is the same day and night.

use crate::landform::{Landform, WATER_LEVEL};
use crate::noise::{layered, lerp, ramp};
use crate::seed::WorldSeed;
use crate::strata::Strata;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

const MILD: f32 = 16.0;
/// Degrees lost with each metre up. Far more than on Earth, because the mountains are far lower.
const PER_METRE: f32 = 0.26;
const UNDERGROUND: f32 = 12.0;
/// The part of the day when it is warmest: three in the afternoon.
const WARMEST: f32 = 0.625;

/// The warmth of the land of one seed.
#[derive(Clone, Copy, Debug)]
pub struct Warmth {
    regions: u64,
}

impl Warmth {
    /// The warmth that belongs to `seed`.
    #[must_use]
    pub fn new(seed: WorldSeed) -> Self {
        Self { regions: seed.stream(8) }
    }

    /// The degrees at a point. `part_of_day` runs from 0 at midnight through a half at noon.
    #[must_use]
    pub fn at(&self, strata: &Strata, point: Vec3, part_of_day: f32) -> f32 {
        let place = Vec2::new(point.x, point.z);
        self.on(strata.landforms.at(place), point, part_of_day)
    }

    /// The same, where the land at the place is already known.
    #[must_use]
    pub fn on(&self, form: Landform, point: Vec3, part_of_day: f32) -> f32 {
        let place = Vec2::new(point.x, point.z);
        // Everyone begins in mild land; the cold and the hot regions are for those who travel.
        let abroad = ramp(place.length(), 250.0, 1500.0);
        let region = layered(self.regions, place / 1400.0, 2) * abroad;
        let dry = 1.0 - form.moisture;
        let average =
            MILD + region * 14.0 + dry * 5.0 - (point.y - WATER_LEVEL).max(0.0) * PER_METRE;
        let swing = (3.5 + dry * 3.0) * ((part_of_day - WARMEST) * TAU).cos();
        let deep = ramp(form.height - point.y, 1.5, 9.0);
        lerp(average + swing, UNDERGROUND, deep)
    }
}
