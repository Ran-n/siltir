/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:15.679746
+ Revised: 	2026/12/27 19:49:15.679746
*/

use glam::{IVec3, Vec3};
use siltir_world::surface::{Block, draw_surface};
use siltir_world::{Cell, Ground};
use std::collections::HashMap;

fn ball(place: IVec3) -> Cell {
    let away = (place.as_vec3() + 0.5 - Vec3::splat(16.0)).length();
    let part = (9.0 - away + 0.5).clamp(0.0, 1.0);
    Cell { fill: (part * 255.0) as u8, ground: Ground::Stone }
}

#[test]
fn a_ball_of_ground_is_drawn_round_closed_and_facing_out() {
    let surface = draw_surface(&Block::read(ball));
    let middle = Vec3::splat(8.0);
    for (position, normal) in surface.positions.iter().zip(&surface.normals) {
        let away = *position - middle;
        assert!((away.length() - 4.5).abs() < 0.15, "a point {} away", away.length());
        assert!(normal.dot(away.normalize()) > 0.9);
    }
    let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
    for triangle in surface.indices.chunks(3) {
        let [a, b, c] = [triangle[0], triangle[1], triangle[2]];
        let at = |index: u32| surface.positions[index as usize];
        let facing = (at(b) - at(a)).cross(at(c) - at(a));
        assert!(facing.dot(at(a) - middle) > 0.0, "a triangle faces inwards");
        for (from, to) in [(a, b), (b, c), (c, a)] {
            *edges.entry((from.min(to), from.max(to))).or_default() += 1;
        }
    }
    assert!(edges.values().all(|sides| *sides == 2), "the surface has a gap");
}

#[test]
fn chunks_side_by_side_meet_without_a_gap() {
    let slope = |shift: i32| {
        move |place: IVec3| {
            let x = (place.x + shift) as f32;
            let part = (10.0 + x * 0.3 - place.y as f32).clamp(0.0, 1.0);
            Cell { fill: (part * 255.0) as u8, ground: Ground::Soil }
        }
    };
    let [left, right] = [0, 32].map(|shift| draw_surface(&Block::read(slope(shift))));
    let edge: Vec<Vec3> = left.positions.iter().copied().filter(|p| p.x > 15.8).collect();
    let shared = right
        .positions
        .iter()
        .map(|p| *p + Vec3::X * 16.0)
        .filter(|p| edge.iter().any(|other| other.distance(*p) < 1e-4))
        .count();
    assert!(shared >= 32, "only {shared} points in common");
}

#[test]
fn solid_and_empty_blocks_draw_nothing() {
    for fill in [0, 255] {
        let surface = draw_surface(&Block::read(|_| Cell { fill, ground: Ground::Stone }));
        assert!(surface.positions.is_empty() && surface.indices.is_empty());
    }
}
