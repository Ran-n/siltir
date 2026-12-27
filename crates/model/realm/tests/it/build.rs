/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.403516
+ Revised: 	2026/12/27 22:49:20.567547
*/

use crate::begin;
use glam::{IVec2, Vec3};
use siltir_building::{Built, Face, Form, Matter, Piece, Place};
use siltir_realm::build::{Site, cost, turn_towards};
use siltir_realm::{Belongings, Deed, Find, Good, News, Realm};
use siltir_world::{Ground, SPADE};

const BLOCK: Piece = Piece::Plain(Form::Block, Matter::Wood);
const SLAB: Piece = Piece::Plain(Form::Slab, Matter::Stone);

fn on_land(point: Vec3) -> Site {
    Site { point, out: Vec3::Y, onto: None }
}

fn rich(own: &mut Belongings) {
    own.keep(Find::Wood, 50);
    own.keep(Find::Stick, 50);
    own.keep(Find::Grass, 50);
    own.bag.add(Ground::Stone, 50 * SPADE);
}

fn onto(realm: &Realm, foot: Place, out: Vec3, point: Vec3) -> Site {
    Site { point, out, onto: realm.builds.holding(foot) }
}

#[test]
fn every_piece_costs_what_it_gives_back() {
    let (mut realm, mut own, top) = begin();
    realm.perform(Deed::Gather(IVec2::new(top.x.floor() as i32, top.z.floor() as i32)), &mut own);
    rich(&mut own);
    let before = own.clone();
    for piece in Piece::every() {
        let place = on_land(top).place(&realm, piece);
        let outcome = realm.perform(Deed::Build(place, piece, 5), &mut own);
        assert_eq!((outcome.news, outcome.built), (Some(News::Built), Some(place)), "{piece:?}");
        assert_eq!(realm.builds.holding(place).map(|(_, built)| built.turn), Some(1));
        assert_ne!(own, before, "{piece:?} is not free");
        assert_eq!(realm.perform(Deed::TakeDown(place), &mut own).news, Some(News::TakenDown));
        assert_eq!(own, before, "{piece:?} gives back everything");
    }
}

#[test]
fn the_right_materials_are_needed() {
    let (mut realm, mut own, top) = begin();
    let place = on_land(top).place(&realm, SLAB);
    let news = realm.perform(Deed::Build(place, SLAB, 0), &mut own).news;
    assert_eq!(news, Some(News::Missing { good: Good::Earth(Ground::Stone), amount: 1 }));
    assert_eq!((own.possible(SLAB), realm.builds.iter().count()), (0, 0));
    rich(&mut own);
    assert_eq!((own.possible(BLOCK), own.possible(SLAB)), (25, 50));
    assert!(Piece::every().all(|piece| cost(piece).iter().all(|(_, amount)| *amount > 0)));
}

#[test]
fn nothing_goes_where_something_is() {
    let (mut realm, mut own, top) = begin();
    rich(&mut own);
    let place = on_land(top).place(&realm, BLOCK);
    realm.perform(Deed::Build(place, BLOCK, 0), &mut own);
    let mut news = |deed| realm.perform(deed, &mut own).news;
    assert_eq!(news(Deed::Build(place, BLOCK, 0)), Some(News::NoRoom));
    assert_eq!(news(Deed::Build(place.up(1), SLAB, 0)), Some(News::NoRoom));
    assert_eq!(news(Deed::Build(place.up(-4), SLAB, 0)), Some(News::NoRoom), "in the ground");
    assert_eq!(news(Deed::Build(place.up(2), SLAB, 0)), Some(News::Built));
}

#[test]
fn pieces_go_where_someone_points() {
    let (mut realm, mut own, top) = begin();
    rich(&mut own);
    let foot = on_land(top).place(&realm, BLOCK);
    realm.perform(Deed::Build(foot, BLOCK, 0), &mut own);
    let middle = foot.foot();
    let above = onto(&realm, foot, Vec3::Y, middle + Vec3::Y);
    assert_eq!(above.place(&realm, BLOCK), foot.up(2));
    let below = onto(&realm, foot, Vec3::NEG_Y, middle);
    assert_eq!(below.place(&realm, SLAB), foot.up(-1));
    for side in Face::ALL {
        let point = middle + side.way() * 0.5 + Vec3::Y * 0.8;
        let beside = onto(&realm, foot, side.way(), point);
        assert_eq!(beside.place(&realm, BLOCK), foot.beside(side), "blocks line up");
        assert_eq!(beside.place(&realm, SLAB), foot.beside(side).up(1), "slabs go where one looks");
    }
}

#[test]
fn fronts_face_whoever_builds() {
    use std::f32::consts::{FRAC_PI_2, PI};
    let turns = [0.1, FRAC_PI_2, PI - 0.2, -FRAC_PI_2, 2.0 * PI - 0.1].map(turn_towards);
    assert_eq!(turns, [0, 1, 2, 3, 0]);
}

#[test]
fn a_door_opens_and_closes() {
    let (mut realm, mut own, top) = begin();
    rich(&mut own);
    let place = on_land(top).place(&realm, Piece::Door);
    realm.perform(Deed::Build(place, Piece::Door, 0), &mut own);
    for open in [true, false] {
        assert_eq!(realm.perform(Deed::Swing(place), &mut own).built, Some(place));
        let there = Built { piece: Piece::Door, turn: 0, open };
        assert_eq!(realm.builds.holding(place), Some((place, there)));
    }
    assert_eq!(realm.perform(Deed::Swing(place.up(9)), &mut own).built, None);
}
