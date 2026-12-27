/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.686392
+ Revised: 	2026/12/27 21:36:43.915748
*/

//! Tests of the shared parts that need no screen.

use bevy::prelude::*;
use siltir_ui_shared::canvas::Canvas;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Limb, Shape, Stuff};
use siltir_ui_shared::{Dice, Look, Tool, paint};

#[test]
fn tools_go_round_at_both_ends() {
    assert_eq!(Tool::Spade.step(-1), Tool::ALL[8]);
    assert_eq!(Tool::ALL[8].step(1), Tool::Spade);
    assert_eq!(Tool::Spade.step(1), Tool::Rake);
}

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
