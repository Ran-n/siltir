/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:11.091389
+ Revised: 	2026/12/28 00:20:42.144215
*/

//! The shape of the land seen from above: hills, mountains, rivers and climate.

use crate::noise::{crests, layered, lerp, plane, ramp};
use crate::seed::WorldSeed;
use glam::Vec2;

/// The height of every river and lake.
pub const WATER_LEVEL: f32 = 0.0;

/// How fast the middle of a river runs, in metres a second.
const FLOW: f32 = 1.4;

/// The land at one place on the map, before caves and before anyone dug.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landform {
    /// Height of the ground.
    pub height: f32,
    /// How much the land belongs to a mountain chain, from 0 to 1.
    pub mountain: f32,
    /// How green the place is, from 0 (dry gold grass) to 1 (lush).
    pub moisture: f32,
}

/// The land of one seed.
#[derive(Clone, Debug)]
pub struct Landforms {
    hills: u64,
    detail: u64,
    chains: u64,
    peaks: u64,
    rivers: u64,
    cliffs: u64,
    climate: u64,
}

impl Landforms {
    /// The land that grows from `seed`.
    #[must_use]
    pub fn new(seed: WorldSeed) -> Self {
        Self {
            hills: seed.stream(1),
            detail: seed.stream(2),
            chains: seed.stream(3),
            peaks: seed.stream(4),
            rivers: seed.stream(5),
            cliffs: seed.stream(6),
            climate: seed.stream(7),
        }
    }

    /// The land at a place, given as `(x, z)`.
    #[must_use]
    pub fn at(&self, place: Vec2) -> Landform {
        let mountain = ramp(layered(self.chains, place / 900.0, 3), 0.08, 0.42);
        let moisture = ramp(layered(self.climate, place / 650.0, 3), -0.32, 0.18);
        let river = self.river(place);
        let height = lerp(self.dry_height(place, mountain), -2.6, river * (1.0 - 0.75 * mountain));
        Landform { height, mountain, moisture }
    }

    fn dry_height(&self, place: Vec2, mountain: f32) -> f32 {
        let rolling = layered(self.hills, place / 210.0, 4);
        let bumps = layered(self.detail, place / 24.0, 3) * (0.35 + mountain * 1.8);
        let low = 4.4 + rolling * 8.5 + self.cliff(place) + bumps;
        let peaks = crests(self.peaks, place / 340.0, 5);
        low + mountain * (10.0 + 105.0 * peaks * peaks)
    }

    /// Steps of bare rock that rise out of the meadows here and there.
    fn cliff(&self, place: Vec2) -> f32 {
        let edge = layered(self.cliffs, place / 120.0, 3) + plane(self.detail, place / 9.0) * 0.012;
        ramp(edge, 0.21, 0.245) * 7.0 + ramp(edge, 0.33, 0.36) * 6.0
    }

    /// How much a place is river bed: 1 in the middle, 0 past the banks.
    fn river(&self, place: Vec2) -> f32 {
        1.0 - ramp(self.beside_river(place).abs(), 0.012, 0.075)
    }

    /// Zero along the middle of every river, below it on one side and above it on the other.
    fn beside_river(&self, place: Vec2) -> f32 {
        let bend = plane(self.detail, place / 60.0) * 0.016;
        layered(self.rivers, place / 560.0, 2) + bend
    }

    /// Which way the water runs at a place, in metres a second. Lakes stand still.
    ///
    /// The higher side is always on the same hand, so a river never turns against itself.
    #[must_use]
    pub fn current(&self, place: Vec2) -> Vec2 {
        const STEP: f32 = 1.5;
        let strength = self.river(place);
        if strength <= 0.0 {
            return Vec2::ZERO;
        }
        let rise = |way: Vec2| {
            self.beside_river(place + way * STEP) - self.beside_river(place - way * STEP)
        };
        Vec2::new(rise(Vec2::X), rise(Vec2::Y)).normalize_or_zero().perp() * strength * FLOW
    }
}
