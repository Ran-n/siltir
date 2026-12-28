/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:15.052631
+ Revised: 	2026/12/28 04:18:33.359787
*/

use glam::{IVec3, Vec2, Vec3};
use siltir_world::cell::index_in_chunk;
use siltir_world::land::grow_chunk;
use siltir_world::scatter::{Scatter, starting_place};
use siltir_world::strata::Strata;
use siltir_world::{Cell, CellPos, ChunkPos, Ground, Land, Landforms, WATER_LEVEL, WorldSeed};
use std::collections::HashSet;

#[test]
fn a_typed_number_is_the_seed_itself_and_words_are_repeatable() {
    assert_eq!(WorldSeed::from_text(" 42 "), WorldSeed(42));
    assert_eq!(WorldSeed::from_text("meadow"), WorldSeed::from_text("meadow"));
    assert_ne!(WorldSeed::from_text("meadow"), WorldSeed::from_text("Meadow"));
}

#[test]
fn the_same_seed_gives_the_same_land_and_another_seed_does_not() {
    let heights = |seed| {
        let land = Landforms::new(WorldSeed(seed));
        (0..50_u8).map(|i| land.at(Vec2::splat(f32::from(i) * 37.0)).height).collect::<Vec<_>>()
    };
    assert_eq!(heights(7), heights(7));
    assert_ne!(heights(7), heights(8));
}

/// Saved worlds only hold what players changed, so the land itself may never drift.
#[test]
fn the_land_of_a_seed_never_changes_between_versions() {
    let land = Landforms::new(WorldSeed(2026));
    let found: Vec<i32> = [(0.0, 0.0), (310.5, -88.25), (-4021.0, 977.0), (15000.0, 15000.0)]
        .map(|(x, z)| in_millimetres(land.at(Vec2::new(x, z)).height))
        .to_vec();
    let golden = include_str!("golden/heights.txt");
    let expected: Vec<i32> = golden.lines().filter_map(|line| line.parse().ok()).collect();
    assert_eq!(found, expected);
}

/// The same for what is under the ground: caves, soil and ore.
#[test]
fn the_ground_under_a_seed_never_changes_between_versions() {
    let strata = Strata::new(WorldSeed(2026));
    let kinds = [ChunkPos(IVec3::new(3, -1, 5)), ChunkPos(IVec3::new(-40, -2, 12))].map(|pos| {
        let cells = strata.chunk(pos);
        let hollow = cells.iter().filter(|cell| !cell.is_solid()).count();
        let filled: usize = cells.iter().map(|cell| usize::from(cell.fill)).sum();
        format!("{hollow} {filled}")
    });
    let golden: Vec<&str> = include_str!("golden/ground.txt").lines().collect();
    assert_eq!(kinds.as_slice(), golden);
}

/// Beside water a cave narrows to nothing. It once ended there in a sheer wall three metres high,
/// a few steps from where this world begins.
#[test]
fn no_pit_opens_beside_the_water_where_a_world_begins() {
    for seed in [16_533_684_742_692_659_709, 1, 2, 3, 4, 5, 6, 7] {
        let land = Land::new(WorldSeed(seed));
        let start = starting_place(land.seed());
        for step in 0..81_u8 {
            let away = Vec2::new(f32::from(step % 9) - 4.0, f32::from(step / 9) - 4.0) * 1.5;
            let place = Vec2::new(start.x, start.z) + away;
            let height = land.strata().landforms.at(place).height;
            let under = Vec3::new(place.x, height - 1.0, place.y);
            assert!(land.density(under) > 0.5, "seed {seed} has a pit at {under}");
        }
    }
}

#[expect(clippy::cast_possible_truncation, reason = "heights are far below the limit")]
fn in_millimetres(height: f32) -> i32 {
    (height * 1000.0).round() as i32
}

#[test]
fn every_cell_belongs_to_one_place_in_one_chunk() {
    let before = CellPos(IVec3::new(-1, -33, 31));
    assert_eq!(before.chunk(), ChunkPos(IVec3::new(-1, -2, 0)));
    assert_eq!(before.index(), index_in_chunk(IVec3::new(31, 31, 31)));
    assert_eq!(CellPos::at(before.centre()), before);
}

#[test]
fn a_loaded_chunk_holds_what_a_single_look_finds() {
    let mut land = Land::new(WorldSeed(5));
    let start = starting_place(land.seed());
    let pos = ChunkPos::at(start);
    let looked: Vec<Cell> = (0..32)
        .map(|i| land.cell(CellPos(pos.first_cell() + IVec3::new(i, 31 - i, (i * 7) % 32))))
        .collect();
    land.keep(pos, grow_chunk(&land.strata(), pos, &land.edits_of(pos)));
    for (i, seen) in (0..32).zip(looked) {
        let place = CellPos(pos.first_cell() + IVec3::new(i, 31 - i, (i * 7) % 32));
        assert_eq!(land.cell(place), seen);
    }
}

#[test]
fn worlds_begin_on_dry_gentle_land_beside_water() {
    for seed in 0..12 {
        let landforms = Landforms::new(WorldSeed(seed));
        let start = starting_place(WorldSeed(seed));
        assert!((1.5..6.0).contains(&start.y), "seed {seed} begins at {start}");
        let steps = (0..24_u8).map(|i| f32::from(i) * std::f32::consts::TAU / 24.0);
        let water = steps
            .map(|angle| landforms.at(Vec2::new(start.x, start.z) + Vec2::from_angle(angle) * 34.0))
            .any(|form| form.height < WATER_LEVEL);
        assert!(water, "seed {seed} has no water near {start}");
    }
}

#[test]
fn the_deep_ground_holds_caves_and_every_ore() {
    let strata = Strata::new(WorldSeed(11));
    let mut kinds = HashSet::new();
    let mut hollow = 0;
    for x in 0..6 {
        for z in 0..6 {
            let height = strata.landforms.at(Vec2::new(x as f32, z as f32) * 48.0).height;
            let y = ((height - 26.0) / 16.0).floor() as i32;
            for cell in strata.chunk(ChunkPos(IVec3::new(x * 3, y, z * 3))) {
                kinds.insert(cell.ground);
                hollow += usize::from(!cell.is_solid());
            }
        }
    }
    assert!(hollow > 1000, "only {hollow} hollow cells");
    for ore in [Ground::Stone, Ground::Copper, Ground::Iron, Ground::Crystal] {
        assert!(kinds.contains(&ore), "{ore:?} is nowhere");
    }
}

#[test]
fn grass_grows_on_gentle_land_only_at_the_top() {
    let land = Land::new(WorldSeed(3));
    let start = starting_place(land.seed());
    let below = |metres: f32| land.cell(CellPos::at(start - Vec3::Y * metres)).ground;
    assert_eq!(below(0.3), Ground::Turf);
    assert_eq!(below(1.6), Ground::Soil);
}

#[test]
fn plants_stand_on_dry_land_and_come_back_the_same() {
    let strata = Strata::new(WorldSeed(21));
    let scatter = Scatter::new(WorldSeed(21));
    let patches = || (0..20).flat_map(|x| (0..20).map(move |z| glam::IVec2::new(x, z)));
    let once: Vec<_> = patches().flat_map(|patch| scatter.patch(&strata, patch)).collect();
    let twice: Vec<_> = patches().flat_map(|patch| scatter.patch(&strata, patch)).collect();
    assert_eq!(once, twice);
    assert!(once.len() > 200, "only {} things", once.len());
    assert!(once.iter().all(|thing| thing.at.y > WATER_LEVEL));
}
