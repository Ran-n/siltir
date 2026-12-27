//! Tests of the shared parts that need no screen.

use bevy::prelude::*;
use siltir_ui_shared::canvas::Canvas;
use siltir_ui_shared::shape::{Limb, Shape};
use siltir_ui_shared::{Dice, Tool, paint};

#[test]
fn tools_go_round_at_both_ends() {
    assert_eq!(Tool::Spade.step(-1), Tool::ALL[7]);
    assert_eq!(Tool::ALL[7].step(1), Tool::Spade);
    assert_eq!(Tool::Spade.step(1), Tool::Rake);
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
    ball.ball(Vec3::ZERO, Vec3::new(1.0, 2.0, 1.5), 8, |_| paint(0x00FF_FFFF));
    let mut limb = Shape::default();
    limb.limb(Limb { from: Vec3::NEG_Y, to: Vec3::Y, thick: 0.5, thin: 0.4 }, 8, Vec3::ONE);
    for (mesh, across) in [(ball.mesh(), Vec3::ONE), (limb.mesh(), Vec3::new(1.0, 0.0, 1.0))] {
        for triangle in mesh.triangles().expect("it has triangles") {
            let [a, b, c] = triangle.vertices;
            let facing = Vec3::from((b - a).cross(c - a));
            let middle = Vec3::from((a + b + c) / 3.0) * across;
            assert!(facing.length() < 1e-5 || facing.dot(middle) > 0.0, "at {middle}");
        }
    }
}

#[test]
fn far_pictures_stay_as_full_as_near_ones() {
    let mut canvas = Canvas::new(64, 64);
    canvas.ellipse(Color::WHITE, Vec2::splat(0.5), Vec2::new(0.2, 0.4), 0.3);
    let image = canvas.foliage();
    let bytes = image.data.expect("it is painted");
    let full = |from: usize, count: usize| {
        let dots = bytes[from..from + count * 4].chunks_exact(4);
        dots.filter(|dot| dot[3] > 127).count() as f32 / count as f32
    };
    let (large, small) = (full(0, 64 * 64), full((64 * 64 + 32 * 32) * 4, 16 * 16));
    assert!((large - small).abs() < 0.08, "{large} and {small}");
    assert_eq!(image.texture_descriptor.mip_level_count, 7);
}
