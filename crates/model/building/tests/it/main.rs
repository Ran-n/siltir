/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.254216
+ Revised: 	2026/12/27 22:49:20.470254
*/

//! Tests of pieces on the grid.

use glam::Vec3;
use siltir_building::{Builds, Built, Face, Form, Matter, Piece, Place};

const BLOCK: Piece = Piece::Plain(Form::Block, Matter::Wood);
const HOME: Place = Place { x: 2, y: 10, z: -3 };

fn built(piece: Piece, turn: u8) -> Built {
    Built { piece, turn, open: false }
}

fn with(pieces: &[(Place, Piece, u8)]) -> Builds {
    let mut builds = Builds::default();
    pieces.iter().for_each(|(place, piece, turn)| builds.put(*place, built(*piece, *turn)));
    builds
}

/// How far a point is from the nearest part.
fn distance(builds: &Builds, point: Vec3) -> f32 {
    builds.parts_around(point).map(|part| part.distance(point)).fold(f32::MAX, f32::min)
}

#[test]
fn a_place_holds_the_points_over_its_foot() {
    assert_eq!(Place::at(HOME.foot() + Vec3::new(0.49, 0.49, -0.49)), HOME);
    assert_eq!(Place::at(HOME.foot() + Vec3::Y * 0.51), HOME.up(1));
    assert_eq!(HOME.foot(), Vec3::new(2.5, 5.0, -2.5));
}

#[test]
fn pieces_keep_their_whole_height_free() {
    let builds = with(&[(HOME, Piece::Door, 0)]);
    assert_eq!(builds.holding(HOME.up(3)), Some((HOME, built(Piece::Door, 0))));
    assert_eq!(builds.holding(HOME.up(4)), None);
    assert!(!builds.has_room(BLOCK, HOME.up(-1)));
    assert!(builds.has_room(BLOCK, HOME.up(-2)) && builds.has_room(BLOCK, HOME.up(4)));
}

#[test]
fn slopes_rise_from_their_front_whichever_way_they_are_turned() {
    for (turn, side) in (0_u8..).zip(Face::ALL) {
        for form in [Form::Stairs, Form::Roof] {
            let builds = with(&[(HOME, Piece::Plain(form, Matter::Stone), turn)]);
            let at = |out: f32, up: f32| HOME.foot() + side.way() * out + Vec3::Y * up;
            assert!(distance(&builds, at(0.4, 0.3)) > 0.0, "low in front");
            assert!(distance(&builds, at(-0.4, 0.7)) < 0.0, "high at the back");
        }
    }
}

#[test]
fn an_open_door_lets_people_through() {
    let mut builds = with(&[(HOME, Piece::Door, 1)]);
    let threshold = HOME.foot() + Face::East.way() * 0.4 + Vec3::Y;
    assert!(distance(&builds, threshold) < 0.0);
    assert!(builds.swing(HOME));
    assert!(distance(&builds, threshold) > 0.3);
    assert!(!builds.swing(HOME.up(1)), "a door is known by its foot");
}

#[test]
fn fences_join_what_is_beside_them() {
    let beside = HOME.beside(Face::East);
    let builds = with(&[(HOME, Piece::Fence, 0), (beside, BLOCK, 0)]);
    assert_eq!(builds.fence_joins(HOME).collect::<Vec<_>>(), [Face::East]);
    let half_way = HOME.foot() + Vec3::new(0.3, 0.5, 0.0);
    assert!(distance(&builds, half_way) < 0.0);
    assert!(distance(&with(&[(HOME, Piece::Fence, 0)]), half_way) > 0.1);
}

#[test]
fn a_line_of_sight_finds_the_face_it_meets() {
    let builds = with(&[(HOME, BLOCK, 0)]);
    let middle = HOME.foot() + Vec3::Y * 0.4;
    for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::NEG_Y] {
        let hit = builds.aim(middle - way * 3.0, way, 5.0).expect("it is met");
        assert_eq!(hit.place, HOME);
        assert!(hit.out.dot(-way) > 0.9, "{way} meets {}", hit.out);
    }
    assert_eq!(builds.aim(middle + Vec3::Y * 3.0, Vec3::X, 5.0), None);
    assert_eq!(builds.aim(middle - Vec3::X * 3.0, Vec3::X, 2.0), None, "out of reach");
}

#[test]
fn every_piece_can_be_seen_and_most_can_be_bumped_into() {
    for piece in Piece::every() {
        let builds = with(&[(HOME, piece, 0)]);
        let from = HOME.foot() + Vec3::new(0.0, 0.3, 3.0);
        let found = builds.aim(from, Vec3::NEG_Z, 5.0);
        assert_eq!(found.map(|hit| hit.built.piece), Some(piece));
        assert_eq!(builds.parts_around(HOME.foot()).count() == 0, piece == Piece::Torch);
    }
}
