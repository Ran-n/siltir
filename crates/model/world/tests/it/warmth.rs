/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:15.812670
+ Revised: 	2026/12/27 19:49:15.812670
*/

//! Tests of how warm it is.

use glam::Vec3;
use siltir_world::strata::Strata;
use siltir_world::{Warmth, WorldSeed};

const NOON: f32 = 0.5;

#[test]
fn it_is_cooler_uphill_and_at_night() {
    let seed = WorldSeed(4);
    let (strata, warmth) = (Strata::new(seed), Warmth::new(seed));
    for step in 0_u8..40 {
        let place = Vec3::new(f32::from(step) * 97.0, 0.0, f32::from(step) * -61.0);
        let ground = strata.landforms.at(place.truncate().with_y(place.z)).height;
        let at = |up: f32, hour: f32| warmth.at(&strata, place.with_y(ground.max(0.0) + up), hour);
        assert!(at(30.0, NOON) < at(0.0, NOON));
        assert!(at(0.0, 0.15) < at(0.0, 0.625));
        assert!((-60.0..45.0).contains(&at(0.0, NOON)), "{} degrees", at(0.0, NOON));
    }
}

#[test]
fn deep_ground_is_the_same_day_and_night() {
    let seed = WorldSeed(4);
    let (strata, warmth) = (Strata::new(seed), Warmth::new(seed));
    let deep = Vec3::new(10.0, -40.0, 10.0);
    let (day, night) = (warmth.at(&strata, deep, 0.625), warmth.at(&strata, deep, 0.125));
    assert!((day - night).abs() < 0.01);
}
