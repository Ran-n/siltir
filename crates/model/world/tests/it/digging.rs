/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:14.946213
+ Revised: 	2026/12/27 19:49:14.946213
*/

use glam::Vec3;
use proptest::prelude::*;
use siltir_world::scatter::starting_place;
use siltir_world::{Bag, CellPos, Ground, Land, SPADE, WorldSeed};

fn meadow() -> (Land, Vec3) {
    let land = Land::new(WorldSeed(9));
    let start = starting_place(land.seed());
    let top = land.aim(start + Vec3::Y * 4.0, Vec3::NEG_Y, 10.0).expect("there is ground");
    (land, top)
}

/// All the ground in a box around a place, in units.
fn ground_around(land: &Land, place: Vec3) -> u32 {
    let middle = CellPos::at(place).0;
    let span = || -9..=9;
    span()
        .flat_map(|x| span().flat_map(move |y| span().map(move |z| glam::IVec3::new(x, y, z))))
        .map(|step| u32::from(land.cell(CellPos(middle + step)).fill))
        .sum()
}

#[test]
fn one_spadeful_is_exactly_one_earth() {
    let (mut land, top) = meadow();
    let mut bag = Bag::default();
    let changed = land.dig(top, &mut bag);
    assert!(!changed.is_empty());
    assert_eq!(bag.units(Ground::Soil), SPADE);
    assert_eq!(bag.earths(Ground::Soil), 1);
}

#[test]
fn putting_earth_down_gives_back_the_same_amount_of_ground() {
    let (mut land, top) = meadow();
    let before = ground_around(&land, top);
    let mut bag = Bag::default();
    land.dig(top, &mut bag);
    assert_eq!(ground_around(&land, top), before - SPADE);
    land.fill(top + Vec3::X * 1.5, Ground::Soil, &mut bag);
    assert_eq!(ground_around(&land, top), before);
    assert_eq!(bag.units(Ground::Soil), 0);
}

#[test]
fn nothing_is_put_down_from_an_empty_bag() {
    let (mut land, top) = meadow();
    let before = ground_around(&land, top);
    assert!(land.fill(top, Ground::Soil, &mut Bag::default()).is_empty());
    assert_eq!(ground_around(&land, top), before);
}

#[test]
fn digging_into_the_air_changes_nothing() {
    let (mut land, top) = meadow();
    let mut bag = Bag::default();
    assert!(land.dig(top + Vec3::Y * 30.0, &mut bag).is_empty());
    assert_eq!(bag.iter().count(), 0);
}

#[test]
fn levelling_makes_a_bump_flat_and_keeps_the_earth() {
    let (mut land, top) = meadow();
    let mut bag = Bag::default();
    bag.add(Ground::Soil, SPADE * 2);
    let before = ground_around(&land, top) + SPADE * 2;
    land.fill(top, Ground::Soil, &mut bag);
    land.fill(top, Ground::Soil, &mut bag);
    let bump = land.floor_below(top + Vec3::Y * 4.0, 8.0).expect("ground");
    assert!(bump > top.y + 0.3);
    for _ in 0..12 {
        land.level(top, top.y, &mut bag);
    }
    let after = land.floor_below(top + Vec3::Y * 4.0, 8.0).expect("ground");
    assert!((after - top.y).abs() < 0.3, "{after} against {}", top.y);
    assert_eq!(ground_around(&land, top) + bag.units(Ground::Soil), before);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn no_ground_is_ever_made_or_lost(
        strokes in prop::collection::vec((any::<bool>(), -1.5_f32..1.5, -1.0_f32..1.0, -1.5_f32..1.5), 1..12)
    ) {
        let (mut land, top) = meadow();
        let mut bag = Bag::default();
        let before = ground_around(&land, top);
        for (dig, x, y, z) in strokes {
            let aim = top + Vec3::new(x, y, z);
            if dig {
                land.dig(aim, &mut bag);
            } else {
                land.fill(aim, Ground::Soil, &mut bag);
            }
        }
        let carried: u32 = bag.iter().map(|(_, units)| units).sum();
        prop_assert_eq!(ground_around(&land, top) + carried, before);
    }
}
