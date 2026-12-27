/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:44:13.706485
+ Revised: 	2026/12/27 22:19:59.781409
*/

use crate::begin;
use crate::wilds::{around, find_wild};
use glam::{IVec2, Vec3};
use siltir_farming::PlotPos;
use siltir_realm::{Belt, Deed, Find, Good, News, Tool};
use siltir_world::WildKind;

fn spot_of(at: Vec3) -> IVec2 {
    let pos = PlotPos::at(at);
    IVec2::new(pos.x, pos.z)
}

#[test]
fn what_was_picked_can_be_put_down_and_picked_again() {
    let (mut realm, mut own, top) = begin();
    let flower = find_wild(&realm, top, |wild| matches!(wild.kind, WildKind::Flower(_)));
    let find = Find::from(flower.kind);
    realm.perform(Deed::Gather(flower.spot), &mut own);
    let empty = around(top, 20).find(|spot| realm.wild(*spot).is_none()).expect("a bare square");
    let at = Vec3::new(empty.x as f32 + 0.3, top.y, empty.y as f32 + 0.6);
    let at = at.with_y(realm.land.floor_below(at + Vec3::Y * 4.0, 9.0).expect("ground"));

    let before = own.clone();
    let outcome = realm.perform(Deed::Lay(at, find), &mut own);
    assert_eq!(outcome.news, Some(News::Laid));
    assert!(!outcome.grown.is_empty());
    assert_eq!(own.whole(Good::Find(find)), 0);
    let stands = realm.wild(spot_of(at)).expect("it stands there");
    assert!(stands.kind == flower.kind && stands.at.distance(at) < 0.01);

    own.keep(find, 1);
    assert_eq!(realm.perform(Deed::Lay(at, find), &mut own).news, None, "one on each square");
    assert!(own.spend(find, 1));
    realm.perform(Deed::Gather(spot_of(at)), &mut own);
    assert_eq!(own, before, "nothing is gained or lost");
    assert_eq!(realm.wild(spot_of(at)), None);
    assert_eq!(realm.laid.iter().count(), 0);
}

#[test]
fn nothing_can_be_put_down_that_nobody_has() {
    let (mut realm, mut own, top) = begin();
    let bare = around(top, 20).find(|spot| realm.wild(*spot).is_none()).expect("a bare square");
    let at = Vec3::new(bare.x as f32 + 0.5, top.y, bare.y as f32 + 0.5);
    let at = at.with_y(realm.land.floor_below(at + Vec3::Y * 4.0, 9.0).expect("ground"));
    let news = |outcome: siltir_realm::Outcome| outcome.news;
    assert_eq!(
        news(realm.perform(Deed::Lay(at, Find::Stick), &mut own)),
        Some(News::NoneLeft(Find::Stick))
    );
    own.keep(Find::Wood, 5);
    assert_eq!(news(realm.perform(Deed::Lay(at, Find::Wood), &mut own)), None);
    assert_eq!(own.whole(Good::Find(Find::Wood)), 5);
}

#[test]
fn flowers_need_turf_and_pebbles_do_not() {
    let (mut realm, mut own, top) = begin();
    for _ in 0..3 {
        realm.perform(Deed::Dig(top), &mut own);
    }
    let floor = realm.land.floor_below(top + Vec3::Y * 0.5, 9.0).expect("ground");
    own.keep(Find::Violet, 1);
    own.keep(Find::Pebble, 1);
    let at = top.with_y(floor);
    assert_eq!(realm.perform(Deed::Lay(at, Find::Violet), &mut own).news, Some(News::NeedsTurf));
    assert_eq!(realm.perform(Deed::Lay(at, Find::Pebble), &mut own).news, Some(News::Laid));
}

#[test]
fn digging_under_something_put_down_gives_it_back() {
    let (mut realm, mut own, top) = begin();
    own.keep(Find::Pebble, 1);
    realm.perform(Deed::Gather(spot_of(top)), &mut own);
    let pebbles = own.whole(Good::Find(Find::Pebble));
    assert_eq!(realm.perform(Deed::Lay(top, Find::Pebble), &mut own).news, Some(News::Laid));
    for _ in 0..4 {
        realm.perform(Deed::Dig(top), &mut own);
    }
    assert_eq!(realm.laid.iter().count(), 0);
    assert!(own.whole(Good::Find(Find::Pebble)) >= pebbles);
}

#[test]
fn the_belt_never_holds_a_thing_twice() {
    let mut belt = Belt::default();
    assert_eq!(belt.tool(), Tool::Spade);
    belt.step(-1);
    assert_eq!(belt.chosen(), 8);
    belt.step(1);
    assert_eq!(belt.tool(), Tool::Spade);
    belt.put(Tool::Axe);
    assert_eq!((belt.tool(), belt.places()[4]), (Tool::Axe, Tool::Spade));
    belt.choose(8);
    belt.take(Tool::Find(Find::Poppy));
    assert_eq!(belt.places()[8], Tool::Find(Find::Poppy));
    belt.take(Tool::Axe);
    assert_eq!(belt.chosen(), 0);
    belt.choose(9);
    assert_eq!(belt.chosen(), 0, "there is no tenth place");
}
