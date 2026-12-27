/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:08.774998
+ Revised: 	2026/12/27 22:49:18.291200
*/

//! Walking, jumping, climbing slopes and swimming.

use glam::{Quat, Vec2, Vec3};
use siltir_world::{CELL, Land, WATER_LEVEL};

/// The height of the eyes over the feet, in metres.
pub const EYES: f32 = 1.62;
/// The radius of the body.
const GIRTH: f32 = 0.3;
const WALK: f32 = 4.6;
const RUN: f32 = 8.0;
const SNEAK: f32 = 1.5;
const SWIM: f32 = 3.0;
const JUMP: f32 = 7.4;
const GRAVITY: f32 = 21.0;
/// The highest thing one can step onto without a jump, in metres.
const STEP: f32 = 0.56;
/// How fast the feet rise on a step, and on a ladder.
const STEP_PACE: f32 = 6.0;
const CLIMB: f32 = 2.8;
const FASTEST_FALL: f32 = 40.0;
/// Ground steeper than this (the upward part of its normal) lets the feet slide.
const FOOTHOLD: f32 = 0.55;
/// How deep the feet are when a body starts to float.
const FLOATING: f32 = 1.15;

/// Something a body can stand on and bump into.
pub trait Solid {
    /// How much ground is around a point, from 0 to 1. The surface is where it is a half.
    fn density(&self, point: Vec3) -> f32;

    /// Whether a point is in water.
    fn is_water(&self, point: Vec3) -> bool;

    /// Whether there is something to climb at a point, such as a ladder.
    fn climbs(&self, _point: Vec3) -> bool {
        false
    }
}

impl Solid for Land {
    fn density(&self, point: Vec3) -> f32 {
        Self::density(self, point)
    }

    fn is_water(&self, point: Vec3) -> bool {
        Self::is_water(self, point)
    }
}

/// What a player wants to do right now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Intent {
    /// Right and forward, each from -1 to 1.
    pub walk: Vec2,
    pub jump: bool,
    pub run: bool,
    /// Walks slowly and carefully.
    pub sneak: bool,
}

/// A player's body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Body {
    pub feet: Vec3,
    pub velocity: Vec3,
    pub on_ground: bool,
    /// Whether the water is deep enough to float in.
    pub swims: bool,
}

impl Body {
    /// A body standing still.
    #[must_use]
    pub const fn standing(feet: Vec3) -> Self {
        Self { feet, velocity: Vec3::ZERO, on_ground: false, swims: false }
    }

    /// The point it sees from.
    #[must_use]
    pub fn eyes(&self) -> Vec3 {
        self.feet + Vec3::Y * EYES
    }

    /// Moves by one step of time, facing `heading`. Steps should be short: a sixtieth of a second is good.
    pub fn step(&mut self, land: &impl Solid, going: (Quat, Intent), seconds: f32) {
        let (heading, intent) = going;
        let deep = self.feet + Vec3::Y * FLOATING;
        self.swims = !self.on_ground && land.is_water(deep);
        self.steer(heading, intent, seconds);
        if self.swims {
            self.float(intent, seconds);
        } else if land.climbs(self.feet + Vec3::Y * 0.05) {
            self.climb(intent);
        } else {
            self.fall(intent, seconds);
        }
        let stood = std::mem::take(&mut self.on_ground);
        let moved = Vec3::new(self.velocity.x, 0.0, self.velocity.z) * seconds;
        if stood && self.velocity.y <= 0.0 && self.can_step_up(land, moved) {
            self.velocity.y = 0.0;
            self.feet += moved * 0.6 + Vec3::Y * STEP_PACE * seconds;
            self.on_ground = true;
            return;
        }
        self.feet += self.velocity * seconds;
        for _ in 0..4 {
            if !self.push_out(land) {
                break;
            }
        }
    }

    fn steer(&mut self, heading: Quat, intent: Intent, seconds: f32) {
        let pace = if self.swims {
            SWIM
        } else if intent.sneak {
            SNEAK
        } else if intent.run {
            RUN
        } else {
            WALK
        };
        let walk = intent.walk.clamp_length_max(1.0) * pace;
        let wanted = heading * Vec3::new(walk.x, 0.0, -walk.y);
        let grip = if self.on_ground { 14.0 } else { 4.5 };
        let share = 1.0 - (-grip * seconds).exp();
        self.velocity.x += (wanted.x - self.velocity.x) * share;
        self.velocity.z += (wanted.z - self.velocity.z) * share;
    }

    fn fall(&mut self, intent: Intent, seconds: f32) {
        if self.on_ground && intent.jump {
            self.velocity.y = JUMP;
        } else {
            self.velocity.y = (self.velocity.y - GRAVITY * seconds).max(-FASTEST_FALL);
        }
    }

    /// Up while going forward, slowly down otherwise, and held by sneaking.
    fn climb(&mut self, intent: Intent) {
        self.velocity.y = if intent.jump || intent.walk.y > 0.0 {
            CLIMB
        } else if intent.sneak {
            0.0
        } else {
            self.velocity.y.clamp(-CLIMB, 0.0) - 0.3
        };
    }

    /// Whether something low is in the way with room above it, such as a slab.
    fn can_step_up(&self, land: &impl Solid, moved: Vec3) -> bool {
        let Some(way) = moved.try_normalize() else { return false };
        let is_free = |high: f32| {
            let point = self.feet + Vec3::Y * high + way * (GIRTH + 0.08);
            land.density(point) < 0.5
        };
        let low = self.feet + Vec3::Y * 0.12 + way * (GIRTH + 0.03);
        // A slope is walked up and not climbed like a step: its face leans back.
        land.density(low) > 0.5
            && outward(land, low).y < FOOTHOLD
            && [STEP, 1.0, 1.4, 1.8].into_iter().all(is_free)
            && land.density(self.feet + Vec3::Y * 2.1) < 0.5
    }

    fn float(&mut self, intent: Intent, seconds: f32) {
        let depth = WATER_LEVEL - FLOATING - self.feet.y;
        let wanted = if intent.jump { JUMP * 0.6 } else { (depth * 3.0).clamp(-1.0, 2.4) };
        self.velocity.y += (wanted - self.velocity.y) * (1.0 - (-6.0 * seconds).exp());
    }

    /// Pushes the body out of the ground around it. Returns whether it touched any.
    fn push_out(&mut self, land: &impl Solid) -> bool {
        let mut touched = false;
        let spots = [GIRTH, 0.95, 1.55].into_iter();
        for spot in spots.flat_map(|height| WAYS.map(|way| (height, way))) {
            let (height, way) = spot;
            let point = self.feet + Vec3::Y * height + way.normalize() * GIRTH;
            let depth = (land.density(point) - 0.5) * CELL;
            if depth > 0.0 {
                touched = true;
                self.leave(outward(land, point), depth);
            }
        }
        touched
    }

    fn leave(&mut self, out: Vec3, depth: f32) {
        // Ground good enough to stand on lifts the body straight up, so it does not creep.
        let push = if out.y > FOOTHOLD { Vec3::Y } else { out };
        self.on_ground |= out.y > FOOTHOLD && self.velocity.y <= 0.5;
        self.feet += push * depth;
        let into = self.velocity.dot(push);
        if into < 0.0 {
            self.velocity -= push * into;
        }
    }
}

/// The points of the body's round parts that are checked against the ground.
const WAYS: [Vec3; 13] = [
    Vec3::NEG_Y,
    Vec3::X,
    Vec3::NEG_X,
    Vec3::Z,
    Vec3::NEG_Z,
    Vec3::new(1.0, 0.0, 1.0),
    Vec3::new(-1.0, 0.0, 1.0),
    Vec3::new(1.0, 0.0, -1.0),
    Vec3::new(-1.0, 0.0, -1.0),
    Vec3::new(1.0, -1.0, 0.0),
    Vec3::new(-1.0, -1.0, 0.0),
    Vec3::new(0.0, -1.0, 1.0),
    Vec3::new(0.0, -1.0, -1.0),
];

/// The way out of the ground at a point: towards where there is less of it.
fn outward(land: &impl Solid, point: Vec3) -> Vec3 {
    let across = |axis: Vec3| {
        land.density(point - axis * CELL * 0.6) - land.density(point + axis * CELL * 0.6)
    };
    Vec3::new(across(Vec3::X), across(Vec3::Y), across(Vec3::Z)).try_normalize().unwrap_or(Vec3::Y)
}
