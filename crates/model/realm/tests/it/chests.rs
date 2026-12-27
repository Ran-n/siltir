/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:52:09.185067
+ Revised: 	2026/12/27 23:27:30.531834
*/

use crate::begin;
use glam::Vec3;
use siltir_building::{Piece, Place};
use siltir_farming::Crop;
use siltir_realm::chests::ROOM;
use siltir_realm::{Belongings, Deed, Find, Good, News, Realm};
use siltir_world::{Ground, SPADE};

fn with_chest() -> (Realm, Belongings, Place) {
    let (mut realm, mut own, top) = begin();
    own.keep(Find::Wood, 4);
    let place = Place::at(top + Vec3::Y * 0.6);
    assert_eq!(
        realm.perform(Deed::Build(place, Piece::Chest, 0), &mut own).news,
        Some(News::Built)
    );
    (realm, own, place)
}

#[test]
fn a_chest_gives_back_exactly_what_went_in() {
    let (mut realm, mut own, place) = with_chest();
    own.keep(Find::Poppy, 9);
    own.bag.add(Ground::Clay, SPADE * 2 + 17);
    *own.crops.entry(Crop::Pumpkin).or_default() += 5;
    let before = own.clone();
    let goods: Vec<_> = own.goods().collect();
    for goods in &goods {
        let deed = Deed::Store(place, goods.0, u32::MAX);
        assert_eq!(realm.perform(deed, &mut own).news, Some(News::Stored));
    }
    assert_eq!(own, Belongings::default(), "everything went in");
    for goods in goods {
        realm.perform(Deed::Withdraw(place, goods.0, u32::MAX), &mut own);
    }
    assert_eq!(own.goods().collect::<Vec<_>>(), before.goods().collect::<Vec<_>>());
    assert_eq!(realm.chests.iter().count(), 0, "empty chests are not kept");
    // Bred seeds are each their own, so they must come out as they went in.
    for crop in Crop::ALL {
        let (mut one, mut other) = (own.pouch.clone(), before.pouch.clone());
        while let Some(seed) = one.take_best(crop) {
            assert_eq!(Some(seed.heritage), other.take_best(crop).map(|seed| seed.heritage));
        }
    }
}

#[test]
fn single_things_can_be_moved() {
    let (mut realm, mut own, place) = with_chest();
    own.keep(Find::Stick, 3);
    let stick = Good::Find(Find::Stick);
    realm.perform(Deed::Store(place, stick, 1), &mut own);
    assert_eq!(own.amount(stick), 2);
    assert_eq!(realm.chests.inside(place).map(|inside| inside.amount(stick)), Some(1));
}

#[test]
fn a_full_chest_takes_no_more() {
    let (mut realm, mut own, place) = with_chest();
    let (stick, stone) = (Good::Find(Find::Stick), Good::Earth(Ground::Stone));
    own.keep(Find::Stick, ROOM - 2);
    own.bag.add(Ground::Stone, SPADE * 5);
    realm.perform(Deed::Store(place, stick, u32::MAX), &mut own);
    realm.perform(Deed::Store(place, stone, u32::MAX), &mut own);
    assert_eq!(own.amount(stone), SPADE * 3, "two whole ones still fitted");
    assert_eq!(realm.chests.inside(place).map(Belongings::size), Some(ROOM));
    let again = realm.perform(Deed::Store(place, stone, u32::MAX), &mut own);
    assert_eq!(again.news, Some(News::ChestFull));
    assert_eq!(own.amount(stone), SPADE * 3);
}

#[test]
fn taking_a_chest_down_gives_back_what_is_in_it() {
    let (mut realm, mut own, place) = with_chest();
    own.keep(Find::Violet, 7);
    let violet = Good::Find(Find::Violet);
    realm.perform(Deed::Store(place, violet, u32::MAX), &mut own);
    assert_eq!(realm.perform(Deed::TakeDown(place), &mut own).news, Some(News::TakenDown));
    assert_eq!((own.amount(violet), own.amount(Good::Find(Find::Wood))), (7, 4));
    assert_eq!(realm.chests.iter().count(), 0);
}

#[test]
fn only_a_chest_can_hold_things() {
    let (mut realm, mut own, place) = with_chest();
    own.keep(Find::Stick, 1);
    let deed = Deed::Store(place.up(5), Good::Find(Find::Stick), 1);
    assert_eq!(realm.perform(deed, &mut own).news, None);
    assert_eq!(own.amount(Good::Find(Find::Stick)), 1);
}
