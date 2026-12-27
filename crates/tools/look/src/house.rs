/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.469324
+ Revised: 	2026/12/28 00:20:42.238630
*/

//! A small house, to look at every piece in one picture.

use bevy::prelude::*;
use siltir_building::{Built, Form, Matter, Piece, Place};
use siltir_realm::Realm;

const fn plain(form: Form, matter: Matter) -> Piece {
    Piece::Plain(form, matter)
}

/// Builds the house some metres north of a place.
pub fn build(realm: &mut Realm, near: Vec3) {
    let middle = near + Vec3::new(0.0, 0.0, -8.0);
    let corner = Place::at(middle.with_y(near.y + 0.3) - Vec3::new(3.0, 0.0, 2.0));
    let mut put = |x: i32, y: i32, z: i32, (piece, turn): (Piece, u8)| {
        let place = Place { x: corner.x + x, y: corner.y + y, z: corner.z + z };
        realm.builds.put(place, Built { piece, turn, open: false });
    };
    // Stone below, wood above, and a doorway in the middle of the front.
    for (x, z) in (0..7).flat_map(|x| (0..5).map(move |z| (x, z))) {
        put(x, -1, z, (plain(Form::Slab, Matter::Stone), 0));
        if x % 6 != 0 && z % 4 != 0 {
            continue;
        }
        let is_window = (x == 1 || x == 5) && z == 4;
        for level in 0..3 {
            let matter = if level == 0 { Matter::Stone } else { Matter::Wood };
            let is_open = x == 3 && z == 4 && level < 2 || is_window && level == 1;
            if !is_open {
                put(x, level * 2, z, (plain(Form::Block, matter), 0));
            }
        }
    }
    put(3, 0, 4, (Piece::Door, 0));
    for x in -1..8 {
        for step in 0..3 {
            put(x, 5 + step * 2, 5 - step, (plain(Form::Roof, Matter::Wood), 0));
            put(x, 5 + step * 2, step - 1, (plain(Form::Roof, Matter::Stone), 2));
        }
        put(x, 10, 2, (plain(Form::Slab, Matter::Wood), 0));
    }
    put(3, -1, 5, (plain(Form::Stairs, Matter::Stone), 0));
    for x in [2, 4] {
        put(x, 0, 5, (Piece::Torch, 0));
    }
    for x in (-3..3).chain(5..9) {
        put(x, 0, 8, (Piece::Fence, 0));
    }
    put(-2, 0, 7, (Piece::Chest, 0));
    (0..3).for_each(|level| put(-1, level * 2, 2, (Piece::Ladder, 3)));
}

/// Builds a slope some metres north of a place that comes down towards it, with a hopper over a
/// chest at its foot.
pub fn build_chute(realm: &mut Realm, near: Vec3) {
    let top = Place::at(near + Vec3::new(0.0, 0.3, -7.0));
    let mut put = |x: i32, y: i32, z: i32, (piece, turn): (Piece, u8)| {
        let place = Place { x: top.x + x, y: top.y + y, z: top.z + z };
        realm.builds.put(place, Built { piece, turn, open: false });
    };
    for step in 0..3 {
        let high = 8 - step * 2;
        put(0, high - 2, step, (plain(Form::Roof, Matter::Stone), 0));
        (0..high / 2 - 1).for_each(|level| {
            put(0, level * 2, step, (plain(Form::Block, Matter::Wood), 0));
        });
        for x in [-1, 1] {
            (0..high / 2).for_each(|level| put(x, level * 2, step, (Piece::Fence, 0)));
        }
    }
    put(0, 0, 3, (Piece::Chest, 0));
    put(0, 2, 3, (Piece::Hopper, 0));
    for (x, z) in [(-1, 3), (1, 3), (0, 4)] {
        put(x, 2, z, (Piece::Fence, 0));
    }
}
