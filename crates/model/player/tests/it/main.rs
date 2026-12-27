/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.043585
+ Revised: 	2026/12/27 22:49:18.340877
*/

//! Tests of how a body moves, on simple made-up ground and on real land.

use glam::{Quat, Vec2, Vec3};
use siltir_player::{Body, Gaze, Intent, Solid};
use siltir_world::scatter::starting_place;
use siltir_world::{CELL, Land, WorldSeed};

/// Ground whose height follows from the place.
struct Shape<F: Fn(Vec3) -> f32>(F);

impl<F: Fn(Vec3) -> f32> Solid for Shape<F> {
    fn density(&self, point: Vec3) -> f32 {
        ((self.0(point) - point.y) / CELL + 0.5).clamp(0.0, 1.0)
    }

    fn is_water(&self, point: Vec3) -> bool {
        point.y < 0.0 && self.0(point) < 0.0
    }
}

const FORWARD: Intent = Intent { walk: Vec2::Y, jump: false, run: false, sneak: false };

fn walk(land: &impl Solid, body: &mut Body, intent: Intent, seconds: f32) {
    let mut left = seconds;
    while left > 0.0 {
        body.step(land, (Quat::IDENTITY, intent), 1.0 / 60.0);
        left -= 1.0 / 60.0;
    }
}

#[test]
fn a_body_lands_and_stays_put() {
    let flat = Shape(|_| 2.0);
    let mut body = Body::standing(Vec3::new(0.0, 5.0, 0.0));
    walk(&flat, &mut body, Intent::default(), 2.0);
    assert!(body.on_ground);
    let settled = body.feet;
    walk(&flat, &mut body, Intent::default(), 2.0);
    assert!((body.feet - settled).length() < 0.02, "it crept from {settled} to {}", body.feet);
    assert!((body.feet.y - 2.0).abs() < 0.12);
}

#[test]
fn it_does_not_creep_down_a_gentle_slope() {
    let slope = Shape(|point| 3.0 + point.x * 0.5);
    let mut body = Body::standing(Vec3::new(0.0, 3.5, 0.0));
    walk(&slope, &mut body, Intent::default(), 1.0);
    let settled = body.feet;
    walk(&slope, &mut body, Intent::default(), 3.0);
    assert!((body.feet - settled).length() < 0.05, "it crept to {}", body.feet);
}

#[test]
fn walking_goes_forward_and_running_goes_further() {
    let flat = Shape(|_| 2.0);
    let distance = |run| {
        let mut body = Body::standing(Vec3::new(0.0, 2.1, 0.0));
        walk(&flat, &mut body, Intent { run, ..FORWARD }, 2.0);
        assert!(body.feet.x.abs() < 0.01);
        -body.feet.z
    };
    assert!(distance(false) > 7.0);
    assert!(distance(true) > distance(false) * 1.4);
}

#[test]
fn a_wall_stops_it_and_a_hill_does_not() {
    let wall = Shape(|point| if point.z < -3.0 { 12.0 } else { 2.0 });
    let mut body = Body::standing(Vec3::new(0.0, 2.1, 0.0));
    walk(&wall, &mut body, FORWARD, 3.0);
    assert!(body.feet.z > -3.1 && body.feet.y < 3.0, "it ended at {}", body.feet);

    let hill = Shape(|point| 2.0 - point.z * 0.6);
    let mut body = Body::standing(Vec3::new(0.0, 2.1, 0.0));
    walk(&hill, &mut body, FORWARD, 3.0);
    assert!(body.feet.y > 6.0, "it only climbed to {}", body.feet);
}

#[test]
fn jumping_clears_a_metre_and_needs_ground() {
    let flat = Shape(|_| 2.0);
    let mut body = Body::standing(Vec3::new(0.0, 2.1, 0.0));
    walk(&flat, &mut body, Intent::default(), 0.5);
    let jump = Intent { jump: true, ..Intent::default() };
    let mut highest = body.feet.y;
    for _ in 0..40 {
        body.step(&flat, (Quat::IDENTITY, jump), 1.0 / 60.0);
        highest = highest.max(body.feet.y);
    }
    assert!((3.0..3.8).contains(&highest), "it reached {highest}");
}

#[test]
fn it_floats_with_its_head_out_of_the_water() {
    let bed = Shape(|_| -9.0);
    let mut body = Body::standing(Vec3::new(0.0, -6.0, 0.0));
    walk(&bed, &mut body, Intent::default(), 8.0);
    assert!(body.eyes().y > 0.1, "the eyes are at {}", body.eyes().y);
    assert!(body.feet.y < 0.0);
}

#[test]
fn a_dry_pit_below_the_rivers_is_no_place_to_swim() {
    let pit = Shape(|point: Vec3| if point.x.abs() < 3.0 { -5.0 } else { 2.0 });
    let mut body = Body::standing(Vec3::new(0.0, -1.0, 0.0));
    walk(&Dry(pit), &mut body, Intent::default(), 2.0);
    assert!(!body.swims);
    assert!((body.feet.y + 5.0).abs() < 0.1, "the feet are at {}", body.feet.y);
}

struct Dry<S>(S);

impl<S: Solid> Solid for Dry<S> {
    fn density(&self, point: Vec3) -> f32 {
        self.0.density(point)
    }

    fn is_water(&self, _: Vec3) -> bool {
        false
    }
}

#[test]
fn it_walks_over_real_land_without_falling_through() {
    let land = Land::new(WorldSeed(9));
    let start = starting_place(land.seed());
    let mut body = Body::standing(start + Vec3::Y);
    walk(&land, &mut body, FORWARD, 4.0);
    let form = land.strata().landforms.at(Vec2::new(body.feet.x, body.feet.z));
    assert!(body.feet.y > form.height - 0.5, "{} under {}", body.feet.y, form.height);
}

#[test]
fn nobody_looks_past_straight_up() {
    let mut gaze = Gaze::default();
    gaze.turn(0.0, 9.0);
    assert!(gaze.direction().y > 0.99 && gaze.direction().z < 0.0);
    gaze.turn(-0.5, -99.0);
    assert!(gaze.direction().y < -0.99);
    assert!((0.0..std::f32::consts::TAU).contains(&gaze.yaw));
}

#[test]
fn low_steps_are_walked_up_and_high_ones_are_not() {
    for (high, gets_up) in [(0.5, true), (1.0, false)] {
        let step = Shape(move |point: Vec3| if point.z < -2.0 { 2.0 + high } else { 2.0 });
        let mut body = Body::standing(Vec3::new(0.0, 2.05, 0.0));
        walk(&step, &mut body, FORWARD, 1.5);
        assert_eq!(body.feet.y > 2.0 + high - 0.15, gets_up, "{high} m high: at {}", body.feet);
        assert_eq!(body.feet.z < -3.0, gets_up);
    }
}

/// A wall with a ladder on it.
struct Ladder;

impl Solid for Ladder {
    fn density(&self, point: Vec3) -> f32 {
        let floor = -point.y;
        let wall = (-1.0 - point.z).min(3.0 - point.y);
        (floor.max(wall) / CELL + 0.5).clamp(0.0, 1.0)
    }

    fn is_water(&self, _: Vec3) -> bool {
        false
    }

    fn climbs(&self, point: Vec3) -> bool {
        (-1.0..0.0).contains(&point.z) && (0.0..3.0).contains(&point.y)
    }
}

#[test]
fn ladders_lead_up_over_the_edge() {
    let mut body = Body::standing(Vec3::new(0.0, 0.05, 0.0));
    walk(&Ladder, &mut body, FORWARD, 3.0);
    assert!(body.feet.y > 2.8 && body.feet.z < -1.5, "it is at {}", body.feet);
    let mut held = Body::standing(Vec3::new(0.0, 1.5, -0.5));
    walk(&Ladder, &mut held, Intent { sneak: true, ..Intent::default() }, 1.0);
    assert!((held.feet.y - 1.5).abs() < 0.1, "it holds on at {}", held.feet);
    walk(&Ladder, &mut held, Intent::default(), 2.0);
    assert!(held.feet.y < 0.2, "it comes down");
}
