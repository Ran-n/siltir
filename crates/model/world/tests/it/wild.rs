/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:15.903546
+ Revised: 	2026/12/27 19:49:15.903546
*/

use glam::{IVec2, Vec2};
use siltir_world::scatter::Scatter;
use siltir_world::strata::Strata;
use siltir_world::{Ground, WATER_LEVEL, Wild, WildKind, WorldSeed};
use std::collections::HashSet;

fn field(seed: u64) -> (Strata, Vec<Wild>) {
    let (strata, scatter) = (Strata::new(WorldSeed(seed)), Scatter::new(WorldSeed(seed)));
    let spots = (-150..150).flat_map(|x| (-150..150).map(move |z| IVec2::new(x, z)));
    let wilds = spots.filter_map(|spot| scatter.wild(&strata, spot)).collect();
    (strata, wilds)
}

#[test]
fn small_things_come_back_the_same_and_stay_on_their_own_square() {
    let (_, once) = field(4);
    assert_eq!(once, field(4).1);
    assert!(once.len() > 2000, "only {}", once.len());
    for wild in once {
        assert_eq!(Vec2::new(wild.at.x, wild.at.z).floor().as_ivec2(), wild.spot);
        assert!(wild.at.y > WATER_LEVEL && wild.height() > 0.0);
    }
}

#[test]
fn plants_grow_on_turf_only() {
    let (strata, wilds) = field(21);
    for wild in wilds.iter().filter(|wild| wild.kind.needs_turf()) {
        let column = strata.column(Vec2::new(wild.at.x, wild.at.z));
        assert_eq!(strata.top(&column), Ground::Turf, "{wild:?}");
    }
}

#[test]
fn every_kind_and_every_flower_can_be_found() {
    let kinds: HashSet<WildKind> =
        [1, 2, 3].into_iter().flat_map(|seed| field(seed).1).map(|wild| wild.kind).collect();
    assert_eq!(kinds.len(), 9, "{kinds:?}");
}
