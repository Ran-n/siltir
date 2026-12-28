/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:08.774998
+ Revised: 	2026/12/28 19:51:06.589995
*/

//! Walking, jumping, climbing slopes and swimming.

use glam::{Quat, Vec2, Vec3};
use siltir_world::{CELL, Land, WATER_LEVEL};

/// The height of the eyes over the feet, in metres.
const EYES: f32 = 1.62;
/// How much lower they are in a crouch, and how fast one gets there and back, in crouches a second.
const CROUCH: f32 = 0.35;
const BENDING: f32 = 7.0;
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
/// How far down a crouching body still steps, in metres.
const STEP_DOWN: f32 = 0.6;
/// How far past an edge its middle goes, so that the side of what it stands on can be seen.
const LEAN: f32 = 0.14;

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
    /// Crouches: walks slowly, sees from lower down and does not walk off an edge.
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
    /// How far into a crouch it is, from 0 to 1.
    pub crouch: f32,
}

impl Body {
    /// A body standing still.
    #[must_use]
    pub const fn standing(feet: Vec3) -> Self {
        Self { feet, velocity: Vec3::ZERO, on_ground: false, swims: false, crouch: 0.0 }
    }

    /// The point it sees from.
    #[must_use]
    pub fn eyes(&self) -> Vec3 {
        self.feet + Vec3::Y * (EYES - CROUCH * self.crouch)
    }

    /// Moves by one step of time, facing `heading`. Steps should be short: a sixtieth of a second is good.
    pub fn step(&mut self, land: &impl Solid, going: (Quat, Intent), seconds: f32) {
        let before = *self;
        // A push out of a slope leaves a little speed upwards; a jump leaves much more.
        let careful = going.1.sneak && !going.1.jump && self.velocity.y < 1.0;
        let held = careful && has_footing(land, self.feet);
        self.go(land, going, seconds);
        // The round foot of the body may still have been pushed off the edge it stands on.
        if held && !self.swims && !has_footing(land, self.feet) {
            *self = Self { velocity: Vec3::ZERO, crouch: self.crouch, ..before };
        }
    }

    fn go(&mut self, land: &impl Solid, going: (Quat, Intent), seconds: f32) {
        let (heading, intent) = going;
        let deep = self.feet + Vec3::Y * FLOATING;
        self.swims = !self.on_ground && land.is_water(deep);
        self.bend(intent, seconds);
        self.steer(heading, intent, seconds);
        if self.swims {
            self.float(intent, seconds);
        } else if land.climbs(self.feet + Vec3::Y * 0.05) {
            self.climb(intent);
        } else {
            self.fall(intent, seconds);
        }
        if intent.sneak && !intent.jump && !self.swims {
            self.keep_footing(land, seconds);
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

    /// Goes into a crouch or comes out of it.
    fn bend(&mut self, intent: Intent, seconds: f32) {
        let down = intent.sneak && !self.swims;
        let change = if down { BENDING } else { -BENDING } * seconds;
        self.crouch = (self.crouch + change).clamp(0.0, 1.0);
    }

    /// Takes away whatever part of the movement would lead off an edge. Along the edge it goes on.
    fn keep_footing(&mut self, land: &impl Solid, seconds: f32) {
        if !has_footing(land, self.feet) {
            return;
        }
        let ways = [Vec3::ONE, Vec3::X, Vec3::Z, Vec3::ZERO];
        let is_safe = |way: &Vec3| {
            let moved = self.velocity * *way * seconds;
            has_footing(land, self.feet + moved.with_y(0.0))
        };
        let way = ways.into_iter().find(is_safe).unwrap_or_default();
        self.velocity.x *= way.x;
        self.velocity.z *= way.z;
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

/// Whether feet here would stand on something level enough, no more than a step below them.
fn has_footing(land: &impl Solid, feet: Vec3) -> bool {
    let around = [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
    around.into_iter().any(|aside| {
        let depths = (0_u8..=14).map(|step| f32::from(step).mul_add(0.05, -0.1));
        let mut points = depths
            .take_while(|depth| *depth <= STEP_DOWN)
            .map(|depth| feet + aside * LEAN - Vec3::Y * depth);
        let floor = points.find(|point| land.density(*point) >= 0.5);
        // Looked at closely: over more of it every steep slope seems to be one of 45 degrees.
        floor.is_some_and(|floor| way_out(land, floor, CELL * 0.15).y > FOOTHOLD)
    })
}

/// The way out of the ground at a point: towards where there is less of it.
fn outward(land: &impl Solid, point: Vec3) -> Vec3 {
    way_out(land, point, CELL * 0.6)
}

/// The same, told from the ground up to `reach` metres away.
fn way_out(land: &impl Solid, point: Vec3, reach: f32) -> Vec3 {
    let across =
        |axis: Vec3| land.density(point - axis * reach) - land.density(point + axis * reach);
    Vec3::new(across(Vec3::X), across(Vec3::Y), across(Vec3::Z)).try_normalize().unwrap_or(Vec3::Y)
}
