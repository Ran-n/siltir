/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.386105
+ Revised: 	2026/12/27 19:49:18.386105
*/

//! Tests of which land is drawn and how, without a screen.

use bevy::prelude::*;
use siltir_ui_land::drape::{Sources, drape, water};
use siltir_ui_land::piece::{Surroundings, climate, mesh, neighbours};
use siltir_ui_land::tile::{Tile, choose};
use siltir_ui_shared::Look;
use siltir_world::land::grow_chunk;
use siltir_world::scatter::{Scatter, starting_place};
use siltir_world::strata::Strata;
use siltir_world::{ChunkPos, Land, WorldSeed};

fn covers(tile: Tile, place: Vec2) -> bool {
    let away = place - tile.corner();
    away.min_element() >= 0.0 && away.max_element() < tile.size()
}

/// Whatever is ready, every place near the player is drawn by exactly one square.
#[test]
fn squares_never_overlap_and_leave_no_hole() {
    let focus = Vec2::new(-130.5, 77.25);
    let stages: [&dyn Fn(Tile) -> bool; 4] =
        [&|_| true, &|_| false, &|tile| tile.level > 0, &|tile| tile.at.x % 3 != 0];
    for ready in stages {
        let choice = choose(focus, ready);
        for step in 0_u16..900 {
            let place =
                focus + Vec2::new(f32::from(step % 30) - 15.0, f32::from(step / 30) - 15.0) * 53.7;
            let count = choice.shown.iter().filter(|tile| covers(**tile, place)).count();
            assert_eq!(count, 1, "at {place}");
        }
    }
}

#[test]
fn land_at_the_feet_is_the_finest_once_it_is_ready() {
    let focus = Vec2::new(5.0, -3.0);
    let choice = choose(focus, |_| true);
    let under = choice.shown.iter().find(|tile| covers(**tile, focus)).expect("there is one");
    assert_eq!(under.level, 0);
    let waiting = choose(focus, |tile| tile.level > 0);
    assert!(waiting.shown.iter().all(|tile| tile.level > 0));
    assert!(waiting.needed.contains(under), "the finest is asked for while it is missing");
}

#[test]
fn a_chunk_is_drawn_only_with_all_its_neighbours() {
    let mut land = Land::new(WorldSeed(2026));
    let start = starting_place(land.seed());
    let pos = ChunkPos::at(start);
    for near in neighbours(pos).skip(1) {
        let cells = grow_chunk(&land.strata(), near, &land.edits_of(near));
        land.keep(near, cells);
    }
    assert!(Surroundings::gather(&land, pos).is_none());
    let last = neighbours(pos).next().expect("there are 27");
    let cells = grow_chunk(&land.strata(), last, &land.edits_of(last));
    land.keep(last, cells);
    let surface = Surroundings::gather(&land, pos).expect("all are there").surface();
    let climate = climate(&land.strata().landforms, pos.0.xz());
    let mesh = mesh(&surface, &climate, Look::Realistic).expect("the start is on the ground");
    assert_eq!(mesh.count_vertices(), surface.positions.len());
}

#[test]
fn far_land_is_as_high_as_the_land_itself() {
    let seed = WorldSeed(2026);
    let (strata, scatter) = (Strata::new(seed), Scatter::new(seed));
    let tile = Tile { level: 2, at: IVec2::new(1, -2) };
    let mesh = drape(Sources { strata: &strata, scatter: &scatter, look: Look::Cartoon }, tile);
    let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|all| all.as_float3());
    let near = positions.expect("there are positions").iter().filter(|at| {
        let height = strata.landforms.at(tile.corner() + Vec2::new(at[0], at[2])).height;
        (height - at[1]).abs() < 0.1
    });
    assert_eq!(near.count(), 33 * 33, "all but the hanging edge");
}

#[test]
fn water_lies_only_where_the_land_is_low() {
    let strata = Strata::new(WorldSeed(2026));
    let mut found = [false; 2];
    for step in 0..400 {
        let tile = Tile { level: 0, at: IVec2::new(step % 20, step / 20) };
        let sheet = water(&strata.landforms, tile);
        found[usize::from(sheet.is_some())] = true;
    }
    assert_eq!(found, [true, true], "some squares have water and some do not");
}
