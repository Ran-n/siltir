/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.956870
+ Revised: 	2026/12/27 22:19:56.307110
*/

use crate::begin;
use glam::{IVec2, Vec3};
use siltir_realm::{Deed, Edge, Find, News, Realm};
use siltir_world::scatter::Thing;
use siltir_world::{Ground, Wild};

pub fn around(place: Vec3, reach: i32) -> impl Iterator<Item = IVec2> {
    let middle = IVec2::new(place.x.floor() as i32, place.z.floor() as i32);
    (-reach..=reach).flat_map(move |x| (-reach..=reach).map(move |z| middle + IVec2::new(x, z)))
}

pub fn find_wild(realm: &Realm, near: Vec3, wanted: impl Fn(&Wild) -> bool) -> Wild {
    let mut wilds = around(near, 60).filter_map(|spot| realm.wild(spot));
    wilds.find(wanted).expect("one grows near the start")
}

fn find_thing(realm: &Realm, near: Vec3, wanted: impl Fn(&Thing) -> bool) -> Thing {
    let mut things = around(near / 2.67, 60).filter_map(|spot| realm.thing(spot));
    things.find(wanted).expect("one stands near the start")
}

#[test]
fn what_is_picked_is_carried_and_gone_until_it_grows_back() {
    let (mut realm, mut own, top) = begin();
    let wild = find_wild(&realm, top, |wild| wild.kind.comes_back());
    let outcome = realm.perform(Deed::Gather(wild.spot), &mut own);
    let find = Find::from(wild.kind);
    assert_eq!(outcome.news, Some(News::Gathered { find, amount: 1 }));
    assert!(!outcome.grown.is_empty());
    assert_eq!(own.finds[&find], 1);
    assert_eq!(realm.wild(wild.spot), None);
    assert_eq!(realm.perform(Deed::Gather(wild.spot), &mut own).news, None);
    (0..3).for_each(|_| realm.pass(1200.0));
    assert_eq!(realm.wild(wild.spot), None, "three days are too few");
    realm.pass(1300.0);
    assert_eq!(realm.wild(wild.spot), Some(wild));
}

#[test]
fn a_tree_falls_to_the_axe_alone_and_gives_wood() {
    let (mut realm, mut own, top) = begin();
    let tree = find_thing(&realm, top, |thing| thing.kind.is_tree());
    let blunt = realm.perform(Deed::Strike(tree.spot, Edge::Other), &mut own);
    assert_eq!(blunt.news, Some(News::NeedsAxe));
    for _ in 0..4 {
        let blow = realm.perform(Deed::Strike(tree.spot, Edge::Axe), &mut own);
        assert_eq!(blow.news, Some(News::Struck));
    }
    let last = realm.perform(Deed::Strike(tree.spot, Edge::Axe), &mut own);
    assert!(matches!(last.news, Some(News::Gathered { find: Find::Wood, .. })));
    assert!(own.finds[&Find::Wood] >= 3 && own.finds[&Find::Stick] == 2);
    assert_eq!(realm.thing(tree.spot), None);
}

#[test]
fn a_rock_breaks_into_whole_earths_of_stone() {
    let (mut realm, mut own, top) = begin();
    let rock = find_thing(&realm, top, |thing| !thing.kind.is_tree());
    let blows = (0..5).map(|_| realm.perform(Deed::Strike(rock.spot, Edge::Other), &mut own).news);
    let last = blows.last().flatten();
    let stones = own.bag.earths(Ground::Stone);
    assert!(stones >= 2);
    assert_eq!(last, Some(News::Broken { stones }));
}

#[test]
fn digging_or_tilling_under_a_plant_gives_it_to_the_farmer() {
    let (mut realm, mut own, top) = begin();
    let wild = find_wild(&realm, top, |wild| wild.kind.needs_turf());
    for _ in 0..4 {
        realm.perform(Deed::Dig(wild.at), &mut own);
    }
    assert_eq!(realm.wild(wild.spot), None);
    assert!(own.finds.get(&Find::from(wild.kind)).is_some_and(|count| *count >= 1));

    let before: u32 = own.finds.values().sum();
    let tilled = around(top, 30).find(|spot| {
        let Some(wild) = realm.wild(*spot) else { return false };
        realm.perform(Deed::Till(wild.at), &mut own).news == Some(News::Tilled)
    });
    assert_eq!(realm.wild(tilled.expect("some of it is good soil")), None);
    assert!(own.finds.values().sum::<u32>() > before);
}
