/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.639762
+ Revised: 	2026/12/27 19:49:21.639762
*/

//! Tests of the keys, without a window.

use bevy::prelude::*;
use siltir_player::{Body, Gaze};
use siltir_realm::Belongings;
use siltir_ui_player::keys::next_ground;
use siltir_ui_shared::{Me, View};
use siltir_world::{Ground, SPADE};

fn carrying(kinds: &[(Ground, u32)]) -> Me {
    let mut belongings = Belongings::default();
    for (ground, units) in kinds {
        belongings.bag.add(*ground, *units);
    }
    let body = Body::standing(Vec3::ZERO);
    Me { body, gaze: Gaze::default(), belongings, view: View::default() }
}

#[test]
fn the_next_ground_is_one_there_is_a_whole_earth_of() {
    let me = carrying(&[(Ground::Soil, SPADE), (Ground::Sand, SPADE - 1), (Ground::Stone, SPADE)]);
    assert_eq!(next_ground(&me, Ground::Soil), Ground::Stone);
    assert_eq!(next_ground(&me, Ground::Stone), Ground::Soil);
    assert_eq!(next_ground(&me, Ground::Crystal), Ground::Soil);
}

#[test]
fn with_nothing_else_in_the_bag_the_ground_stays() {
    assert_eq!(next_ground(&carrying(&[]), Ground::Clay), Ground::Clay);
}
