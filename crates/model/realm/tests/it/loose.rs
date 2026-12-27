/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 23:39:57.667985
+ Revised: 	2026/12/28 00:20:44.475568
*/

use crate::begin;
use glam::{Vec2, Vec3};
use siltir_building::{Built, Form, Matter, Piece, Place};
use siltir_farming::Crop;
use siltir_realm::chests::room_of;
use siltir_realm::{Belongings, Deed, Find, Good, News, Realm};
use siltir_world::scatter::starting_place;
use siltir_world::{Ground, SPADE, WATER_LEVEL, WorldSeed};

const POPPY: Good = Good::Find(Find::Poppy);

fn some(find: Find, amount: u32) -> Belongings {
    let mut own = Belongings::default();
    own.keep(find, amount);
    own
}

/// Seconds of work around a point, in the steps of a slow screen.
fn work(realm: &mut Realm, about: Vec3, seconds: u8) {
    (0..u32::from(seconds) * 10).for_each(|_| realm.work(0.1, &[about]));
}

fn put(realm: &mut Realm, place: Place, piece: Piece, turn: u8) {
    realm.builds.put(place, Built { piece, turn, open: false });
}

/// How many of something a chest or hopper holds.
fn held(realm: &Realm, place: Place, good: Good) -> u32 {
    realm.chests.inside(place).map_or(0, |inside| inside.amount(good))
}

fn lying(realm: &Realm, good: Good) -> u32 {
    realm.loose.iter().filter(|(_, pile)| pile.good == good).map(|(_, pile)| pile.amount()).sum()
}

#[test]
fn a_thrown_thing_comes_to_rest_and_is_picked_up_again() {
    let (mut realm, mut own, top) = begin();
    own.keep(Find::Poppy, 5);
    let path = (top + Vec3::Y * 1.4, Vec3::new(3.0, 1.0, 0.0));
    realm.perform(Deed::Throw(POPPY, 2, path), &mut own);
    assert_eq!((own.amount(POPPY), lying(&realm, POPPY)), (3, 2));
    assert_eq!(realm.perform(Deed::Collect(path.0), &mut own).news, None, "not at once");
    work(&mut realm, top, 12);
    let (_, pile) = realm.loose.iter().next().expect("it lies there");
    assert!(pile.rests(), "it still moves at {}", pile.at);
    let floor = realm.land.floor_below(pile.at + Vec3::Y, 3.0).expect("ground");
    assert!((pile.at.y - floor).abs() < 0.3, "{} over ground at {floor}", pile.at);
    let feet = pile.at;
    assert!(realm.loose.is_in_reach(feet));
    let news = realm.perform(Deed::Collect(feet), &mut own).news;
    assert_eq!(news, Some(News::Collected { good: POPPY, amount: 2 }));
    assert_eq!((own.amount(POPPY), realm.loose.iter().count()), (5, 0));
}

#[test]
fn where_a_thing_ends_up_does_not_depend_on_the_screen() {
    let ends = [1.0_f32, 0.25, 1.0 / 144.0].map(|frame| {
        let (mut realm, mut own, top) = begin();
        own.keep(Find::Poppy, 1);
        let path = (top + Vec3::Y * 1.4, Vec3::new(2.0, 2.0, 3.0));
        realm.perform(Deed::Throw(POPPY, 1, path), &mut own);
        let mut passed = 0.0;
        while passed < 20.0 {
            realm.work(frame, &[top]);
            passed += frame;
        }
        realm.loose.iter().next().expect("it lies there").1.at
    });
    assert_eq!(ends[0], ends[1]);
    assert_eq!(ends[0], ends[2]);
}

#[test]
fn things_roll_down_a_roof_and_lie_still_on_a_floor() {
    let (mut realm, _, top) = begin();
    let floor = Place::at(top + Vec3::Y * 3.0);
    let slab = Piece::Plain(Form::Slab, Matter::Wood);
    (0..5).for_each(|z| put(&mut realm, Place { z: floor.z + z, ..floor }, slab, 0));
    // The slope comes down towards the south, onto the slab after it.
    put(&mut realm, floor.up(1), Piece::Plain(Form::Roof, Matter::Wood), 0);
    let high = floor.up(1).foot() + Vec3::new(0.0, 1.0, -0.3);
    realm.loose.restore(some(Find::Poppy, 1), high);
    work(&mut realm, top, 8);
    let (_, pile) = realm.loose.iter().next().expect("it is there");
    assert!(pile.rests() && pile.at.z > high.z + 0.8, "it stays at {}", pile.at);

    let (mut realm, _, top) = begin();
    put(&mut realm, floor, slab, 0);
    let above = floor.foot() + Vec3::Y * 1.0;
    realm.loose.restore(some(Find::Poppy, 1), above);
    work(&mut realm, top, 4);
    let (_, pile) = realm.loose.iter().next().expect("it is there");
    assert!((pile.at.y - floor.foot().y - 0.62).abs() < 0.03, "{}", pile.at);
}

#[test]
fn a_hopper_takes_what_falls_in_and_fills_the_chest_below() {
    let (mut realm, mut own, top) = begin();
    let chest = Place::at(top + Vec3::Y * 1.0);
    let hopper = chest.up(2);
    put(&mut realm, chest, Piece::Chest, 0);
    put(&mut realm, hopper, Piece::Hopper, 0);
    // Seeds are each their own, and a begun earth counts too.
    own.bag.add(Ground::Clay, SPADE + 17);
    let clay = Good::Earth(Ground::Clay);
    let seeds = Good::Seeds(Crop::Wheat);
    let before = own.pouch.clone();
    let path = (hopper.foot() + Vec3::Y * 1.5, Vec3::ZERO);
    for good in [seeds, clay] {
        realm.perform(Deed::Throw(good, u32::MAX, path), &mut own);
    }
    work(&mut realm, top, 9);
    assert_eq!(realm.loose.iter().count(), 0);
    assert_eq!(held(&realm, chest, clay), SPADE + 17);
    assert_eq!(held(&realm, chest, seeds), 12);
    realm.perform(Deed::Withdraw(chest, seeds, u32::MAX), &mut own);
    let (mut one, mut other) = (own.pouch.clone(), before);
    while let Some(seed) = other.take_best(Crop::Wheat) {
        assert_eq!(one.take_best(Crop::Wheat).map(|seed| seed.heritage), Some(seed.heritage));
    }
}

#[test]
fn a_hopper_empties_the_chest_above_one_by_one_onto_the_ground() {
    let (mut realm, _, top) = begin();
    let hopper = Place::at(top + Vec3::Y * 2.0);
    put(&mut realm, hopper, Piece::Hopper, 0);
    put(&mut realm, hopper.up(2), Piece::Chest, 0);
    realm.chests.restore(hopper.up(2), some(Find::Poppy, 10));
    work(&mut realm, top, 2);
    let left = held(&realm, hopper.up(2), POPPY);
    assert!((4..7).contains(&left), "{left} are left after two seconds");
    work(&mut realm, top, 8);
    assert_eq!(lying(&realm, POPPY), 10);
    assert_eq!(realm.chests.iter().count(), 0);
    assert_eq!(realm.loose.iter().count(), 1, "alike things join");
}

#[test]
fn nothing_is_lost_when_everything_is_full() {
    let (mut realm, _, top) = begin();
    let hopper = Place::at(top + Vec3::Y * 1.0);
    let room = room_of(Piece::Hopper).expect("it keeps things");
    put(&mut realm, hopper.up(-2), Piece::Plain(Form::Block, Matter::Stone), 0);
    put(&mut realm, hopper, Piece::Hopper, 0);
    realm.loose.restore(some(Find::Poppy, room + 30), hopper.foot() + Vec3::Y * 1.4);
    work(&mut realm, top, 5);
    assert_eq!(held(&realm, hopper, POPPY), room);
    assert_eq!(lying(&realm, POPPY), 30);
}

#[test]
fn far_from_every_player_nothing_moves() {
    let (mut realm, _, top) = begin();
    let high = top + Vec3::Y * 3.0;
    realm.loose.restore(some(Find::Poppy, 1), high);
    work(&mut realm, top + Vec3::X * 150.0, 3);
    assert_eq!(realm.loose.iter().next().expect("it is there").1.at, high);
}

#[test]
fn taking_the_floor_away_lets_things_fall() {
    let (mut realm, mut own, top) = begin();
    let floor = Place::at(top + Vec3::Y * 2.0);
    put(&mut realm, floor, Piece::Plain(Form::Slab, Matter::Wood), 0);
    realm.loose.restore(some(Find::Poppy, 1), floor.foot() + Vec3::Y * 0.7);
    work(&mut realm, top, 2);
    let at = |realm: &Realm| realm.loose.iter().next().expect("it is there").1.at;
    let before = at(&realm);
    realm.perform(Deed::TakeDown(floor), &mut own);
    work(&mut realm, top, 2);
    assert!(at(&realm).y < before.y - 1.0);
}

/// The middle of a river, found by walking outwards.
fn river() -> (Realm, Vec2) {
    let realm = Realm::new(WorldSeed(9));
    let start = starting_place(realm.land.seed());
    let forms = &realm.land.strata().landforms;
    let place = (0..40_000_u16)
        .map(|step| {
            let step = f32::from(step);
            let angle = step * 2.4;
            Vec2::new(start.x, start.z) + Vec2::from_angle(angle) * step.sqrt() * 3.0
        })
        .find(|place| forms.current(*place).length() > 1.35 && forms.at(*place).height < -1.5)
        .expect("there is a river");
    (realm, place)
}

#[test]
fn a_river_carries_what_floats_and_not_what_sinks() {
    let (mut realm, place) = river();
    let high = Vec3::new(place.x, WATER_LEVEL + 0.5, place.y);
    let flow = realm.land.strata().landforms.current(place);
    realm.loose.restore(some(Find::Stick, 1), high);
    realm.loose.restore(some(Find::Pebble, 1), high);
    work(&mut realm, high, 10);
    for (_, pile) in realm.loose.iter() {
        let away = Vec2::new(pile.at.x, pile.at.z) - place;
        if pile.good.floats() {
            assert!(away.dot(flow) > 5.0, "the stick got only {away}");
            assert!((pile.at.y - WATER_LEVEL).abs() < 0.1, "it swims at {}", pile.at.y);
        } else {
            assert!(away.length() < 1.5 && pile.at.y < -1.0, "the pebble is at {}", pile.at);
        }
    }
}

/// A river that turned against itself would pile everything up in one place.
#[test]
fn a_river_runs_on_without_turning_back() {
    let (realm, mut place) = river();
    let strata = realm.land.strata();
    let mut last = strata.landforms.current(place).normalize();
    for step in 0..400 {
        let flow = strata.landforms.current(place);
        assert!(flow.length() > 0.5, "it stops after {step} metres");
        assert!(flow.normalize().dot(last) > 0.3, "it turns back after {step} metres");
        last = flow.normalize();
        place += last;
    }
}
