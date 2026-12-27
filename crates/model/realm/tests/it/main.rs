/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.858919
+ Revised: 	2026/12/28 00:20:41.917048
*/

//! Tests of deeds on real land.

mod build;
mod chests;
mod laid;
mod loose;
mod wilds;

use glam::Vec3;
use siltir_farming::{Crop, PlotPos};
use siltir_heredity::Chance;
use siltir_realm::{Belongings, Clock, Deed, News, Realm};
use siltir_world::scatter::starting_place;
use siltir_world::{Ground, WorldSeed};

pub fn begin() -> (Realm, Belongings, Vec3) {
    let realm = Realm::new(WorldSeed(9));
    let start = starting_place(realm.land.seed());
    let top = realm.land.aim(start + Vec3::Y * 4.0, Vec3::NEG_Y, 10.0).expect("ground");
    (realm, Belongings::to_start_with(&mut Chance::new(1)), top)
}

#[test]
fn a_crop_goes_from_seed_to_basket() {
    let (mut realm, mut own, top) = begin();
    assert_eq!(realm.perform(Deed::Sow(top, Crop::Wheat), &mut own).news, Some(News::NotTilled));
    assert_eq!(realm.perform(Deed::Till(top), &mut own).news, Some(News::Tilled));
    assert_eq!(realm.perform(Deed::Water(top), &mut own).news, Some(News::Watered));
    assert_eq!(
        realm.perform(Deed::Sow(top, Crop::Wheat), &mut own).news,
        Some(News::Sown(Crop::Wheat))
    );
    assert_eq!(own.pouch.count(Crop::Wheat), 11);
    assert_eq!(realm.perform(Deed::Harvest(top), &mut own).news, Some(News::NotRipe));
    (0..60).for_each(|_| realm.pass(60.0));
    let news = realm.perform(Deed::Harvest(top), &mut own).news;
    assert!(matches!(news, Some(News::Harvested { crop: Crop::Wheat, crossed: false, .. })));
    assert!(own.crops(Crop::Wheat) >= 3 && own.pouch.count(Crop::Wheat) >= 13);
}

#[test]
fn sowing_without_seeds_says_so() {
    let (mut realm, _, top) = begin();
    let mut empty = Belongings::default();
    realm.perform(Deed::Till(top), &mut empty);
    let news = realm.perform(Deed::Sow(top, Crop::Pumpkin), &mut empty).news;
    assert_eq!(news, Some(News::NoSeeds(Crop::Pumpkin)));
}

#[test]
fn digging_a_field_away_takes_its_plot() {
    let (mut realm, mut own, top) = begin();
    realm.perform(Deed::Till(top), &mut own);
    let outcome = realm.perform(Deed::Dig(top), &mut own);
    assert!(outcome.field_changed && !outcome.redraw.is_empty());
    assert!(realm.field.plot(PlotPos::at(top)).is_none());
}

#[test]
fn digging_far_from_a_field_leaves_it_alone() {
    let (mut realm, mut own, top) = begin();
    realm.perform(Deed::Till(top), &mut own);
    let outcome = realm.perform(Deed::Dig(top + Vec3::X * 5.0), &mut own);
    assert!(!outcome.field_changed);
    assert!(realm.field.plot(PlotPos::at(top)).is_some());
}

#[test]
fn filling_needs_a_whole_earth() {
    let (mut realm, mut own, top) = begin();
    let fill = Deed::Fill(top, Ground::Soil);
    assert_eq!(realm.perform(fill, &mut own).news, Some(News::NoEarth));
    realm.perform(Deed::Dig(top), &mut own);
    assert_eq!(realm.perform(fill, &mut own).news, Some(News::Filled));
}

#[test]
fn days_begin_at_midnight_and_the_first_one_in_the_morning() {
    let mut clock = Clock::default();
    assert_eq!((clock.day(), clock.hour_and_minute().0), (1, 7));
    clock.pass(1200.0);
    assert_eq!((clock.day(), clock.hour_and_minute().0), (2, 7));
}
