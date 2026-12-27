/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.686392
+ Revised: 	2026/12/28 00:20:44.034180
*/

//! Tests of the shared parts that need no screen.

use bevy::prelude::*;
use siltir_building::{Face, Piece};
use siltir_realm::Good;
use siltir_ui_shared::canvas::Canvas;
use siltir_ui_shared::goods::good_shape;
use siltir_ui_shared::pieces::{Setting, piece_shape};
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Limb, Shape, Stuff};
use siltir_ui_shared::{Dice, Look, paint};

#[test]
fn looks_are_found_by_their_saved_names() {
    for look in Look::ALL {
        assert_eq!(Look::from_code(look.code()), look);
    }
    assert_eq!(Look::from_code("something else"), Look::default());
}

#[test]
fn dice_repeat_and_stay_in_range() {
    let rolls = |start| {
        let mut dice = Dice::new(start);
        (0..500).map(|_| dice.roll()).collect::<Vec<_>>()
    };
    assert_eq!(rolls(4), rolls(4));
    assert_ne!(rolls(4), rolls(5));
    assert!(rolls(4).iter().all(|roll| (0.0..1.0).contains(roll)));
}

/// Triangles that face inwards would be invisible from outside.
#[test]
fn balls_and_limbs_face_outwards() {
    let mut ball = Shape::default();
    ball.ball((Vec3::ZERO, Vec3::new(1.0, 2.0, 1.5)), 8, |_| paint(0x00FF_FFFF));
    let mut limb = Shape::default();
    limb.limb(Limb { from: Vec3::NEG_Y, to: Vec3::Y, thick: 0.5, thin: 0.4 }, 8, Vec3::ONE);
    let mut stem = Shape::default();
    stem.stem(&[Vec3::NEG_Y, Vec3::ZERO, Vec3::Y], (8, Vec3::ONE), |_, _| 0.5);
    let around = Vec3::new(1.0, 0.0, 1.0);
    for (mesh, across) in [(ball.mesh(), Vec3::ONE), (limb.mesh(), around), (stem.mesh(), around)] {
        for triangle in mesh.triangles().expect("it has triangles") {
            let [a, b, c] = triangle.vertices;
            let facing = (b - a).cross(c - a);
            let middle = (a + b + c) / 3.0 * across;
            assert!(facing.length() < 1e-5 || facing.dot(middle) > 0.0, "at {middle}");
        }
    }
}

#[test]
fn facets_face_away_from_the_inside_whichever_way_they_are_given() {
    let ring = [Vec3::ZERO, Vec3::X, Vec3::new(1.0, 1.0, 0.0), Vec3::Y];
    let turned = [ring[3], ring[2], ring[1], ring[0]];
    for ring in [ring, turned] {
        let mut shape = Shape::default();
        shape.facet(ring, Vec3::new(0.5, 0.5, -1.0), Vec3::ONE);
        for triangle in shape.mesh().triangles().expect("it has triangles") {
            let [a, b, c] = triangle.vertices;
            assert!((b - a).cross(c - a).z > 0.0);
        }
    }
}

/// Eyes, straps and collars are placed this way, and vanish if they end up under the skin.
#[test]
fn things_are_laid_on_a_sculpture_and_not_in_it() {
    let clay = (Vec3::ONE, Stuff::Plain);
    let ball = Sculpture { lumps: vec![Lump::ball(Vec3::Y, 0.5, clay)], folds: 0.0 };
    for near in [Vec3::new(0.1, 1.0, 0.0), Vec3::new(0.9, 1.4, -0.3)] {
        assert!((ball.on(near, 0.02).distance(Vec3::Y) - 0.52).abs() < 1e-3);
    }
    let touched = ball.touch(Vec3::new(0.0, 1.0, -0.8), Vec3::Z * 0.001);
    assert!((touched.z + 0.5).abs() < 2e-3);
}

/// Small things are painted by looking only around them, which must not cut anything off.
#[test]
fn lines_are_whole_wherever_they_are() {
    let ends = [Vec2::new(0.02, 0.9), Vec2::new(0.7, 0.31)];
    let (mut quick, mut slow) = (Canvas::new(64, 64), Canvas::new(64, 64));
    quick.line(Color::WHITE, ends, 0.09);
    slow.fill(Color::WHITE, |at| siltir_ui_shared::canvas::from_line(at, ends) - 0.045);
    assert_eq!(quick.picture().data, slow.picture().data);
}

#[test]
fn far_pictures_stay_as_full_as_near_ones() {
    let mut canvas = Canvas::new(64, 64);
    canvas.ellipse(Color::WHITE, (Vec2::splat(0.5), Vec2::new(0.2, 0.4)), 0.3);
    let image = canvas.foliage();
    let bytes = image.data.expect("it is painted");
    let full = |from: usize, count: usize| {
        let dots = bytes[from..from + count * 4].as_chunks::<4>().0.iter();
        dots.filter(|dot| dot[3] > 127).count() as f32 / count as f32
    };
    let (large, small) = (full(0, 64 * 64), full((64 * 64 + 32 * 32) * 4, 16 * 16));
    assert!((large - small).abs() < 0.08, "{large} and {small}");
    assert_eq!(image.texture_descriptor.mip_level_count, 7);
}

/// The volume inside a closed mesh, which comes out wrong when a side is missing or faces inwards.
fn volume(mesh: &Mesh) -> f32 {
    let triangles = mesh.triangles().expect("it is made of triangles");
    triangles.map(|one| one.vertices[0].dot(one.vertices[1].cross(one.vertices[2]))).sum::<f32>()
        / 6.0
}

#[test]
fn bricks_are_closed_and_lose_only_their_edges() {
    let mut brick = Shape::default();
    brick.brick((Vec3::new(2.0, 1.0, -3.0), Vec3::new(0.5, 0.25, 1.0)), 0.02, Vec3::ONE);
    let held = volume(&brick.mesh());
    assert!((0.98..1.0).contains(&held), "it holds {held} of 1");
}

#[test]
fn every_piece_has_a_shape_in_both_looks_that_stays_in_its_place() {
    for (piece, look) in Piece::every().flat_map(|piece| Look::ALL.map(|look| (piece, look))) {
        let setting = Setting { look, number: 5, joins: Face::ALL.to_vec() };
        let shape = piece_shape(piece, &setting);
        assert!((50..1500).contains(&shape.triangles()), "{piece:?}: {}", shape.triangles());
        let mesh = shape.worked();
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|all| all.as_float3());
        let high = 0.5 * piece.height() as f32;
        for [x, y, z] in places.expect("it has corners") {
            assert!(x.abs() < 0.54 && z.abs() < 0.58 && (-0.07..high + 0.12).contains(y));
        }
    }
}

#[test]
fn everything_that_can_be_carried_has_a_shape_of_its_size_in_both_looks() {
    for (good, look) in Good::every().flat_map(|good| Look::ALL.map(|look| (good, look))) {
        let shape = good_shape(good, look);
        assert!((50..5000).contains(&shape.triangles()), "{good:?}: {}", shape.triangles());
        let mesh = shape.worked();
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|all| all.as_float3());
        for at in places.expect("it has corners") {
            assert!(Vec3::from_array(*at).length() < 0.42, "{good:?} reaches {at:?}");
        }
    }
}
