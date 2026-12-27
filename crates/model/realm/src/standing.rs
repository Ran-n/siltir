/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 23:39:57.560439
+ Revised: 	2026/12/28 00:20:44.402692
*/

//! The land together with everything that stands on it, for whatever moves about.

use crate::deed::Realm;
use glam::{IVec2, Vec2, Vec3};
use siltir_building::{Builds, Part};
use siltir_player::Solid;
use siltir_world::scatter::{Kind, SPACING, Thing};
use siltir_world::{CELL, Land};

/// Everything solid close to a point.
pub struct Standing<'a> {
    land: &'a Land,
    builds: &'a Builds,
    things: &'a [Thing],
    parts: Vec<Part>,
}

/// Where a ball touches something: the way out, and how deep it is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub out: Vec3,
    pub depth: f32,
}

impl<'a> Standing<'a> {
    /// What can be bumped into near a point. `things` are the trees and rocks around it.
    #[must_use]
    pub fn around(point: Vec3, realm: &'a Realm, things: &'a [Thing]) -> Self {
        let parts = realm.builds.parts_around(point).collect();
        Self { land: &realm.land, builds: &realm.builds, things, parts }
    }

    /// Where a small ball touches something, the deepest place first.
    #[must_use]
    pub fn touch(&self, middle: Vec3, radius: f32) -> Option<Touch> {
        let parts = self.parts.iter().map(|part| {
            let out = part.outward(middle).unwrap_or(Vec3::Y);
            Touch { out, depth: radius - part.distance(middle) }
        });
        let things = self.things.iter().map(|thing| {
            let depth = (density_of(thing, middle) - 0.5) * CELL + radius;
            Touch { out: away_from(thing, middle), depth }
        });
        let ground = self.land.density(middle);
        let depth = if ground > 0.0 { (ground - 0.5) * CELL + radius } else { 0.0 };
        let ground = (depth > 0.0).then(|| Touch { out: self.slope(middle), depth });
        let touched = parts.chain(things).filter(|touch| touch.depth > 0.0).chain(ground);
        touched.max_by(|one, other| one.depth.total_cmp(&other.depth))
    }

    /// The way out of the land.
    fn slope(&self, point: Vec3) -> Vec3 {
        let across = |axis: Vec3| {
            let step = axis * CELL * 0.5;
            self.land.density(point - step) - self.land.density(point + step)
        };
        let out = Vec3::new(across(Vec3::X), across(Vec3::Y), across(Vec3::Z));
        out.try_normalize().unwrap_or(Vec3::Y)
    }
}

impl Solid for Standing<'_> {
    fn density(&self, point: Vec3) -> f32 {
        let things = self.things.iter().map(|thing| density_of(thing, point));
        let parts = self.parts.iter().map(|part| 0.5 - part.distance(point) / CELL);
        things.chain(parts).fold(self.land.density(point), f32::max).min(1.0)
    }

    fn is_water(&self, point: Vec3) -> bool {
        self.land.is_water(point) && !self.builds.covers(point)
    }

    fn climbs(&self, point: Vec3) -> bool {
        self.builds.climbs(point)
    }
}

/// How much of a tree or rock is around a point, from 0 to 1.
#[must_use]
pub fn density_of(thing: &Thing, point: Vec3) -> f32 {
    let away = point - thing.at;
    let distance = if thing.kind == Kind::Rock {
        (away - Vec3::Y * 0.1).length()
    } else if (-1.0..5.0).contains(&away.y) {
        Vec2::new(away.x, away.z).length()
    } else {
        return 0.0;
    };
    ((thing.girth() - distance) / CELL + 0.5).clamp(0.0, 1.0)
}

fn away_from(thing: &Thing, point: Vec3) -> Vec3 {
    let away = point - thing.at;
    let away = if thing.kind == Kind::Rock { away - Vec3::Y * 0.1 } else { away.with_y(0.0) };
    away.normalize_or(Vec3::Y)
}

impl Realm {
    /// The trees and rocks that a small thing near a point could touch.
    #[must_use]
    pub fn things_around(&self, point: Vec3) -> Vec<Thing> {
        let square = square_of(point);
        (0..9)
            .filter_map(|index| self.thing(square + IVec2::new(index % 3 - 1, index / 3 - 1)))
            .collect()
    }
}

/// The square that a tree or rock at a point would belong to.
#[must_use]
pub fn square_of(point: Vec3) -> IVec2 {
    (Vec2::new(point.x, point.z) / SPACING).floor().as_ivec2()
}
