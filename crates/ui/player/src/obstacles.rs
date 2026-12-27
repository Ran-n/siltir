/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.217660
+ Revised: 	2026/12/27 22:49:19.401449
*/

//! Tree trunks and rocks, which nobody can walk through.

use bevy::prelude::*;
use siltir_building::{Builds, Part};
use siltir_player::Solid;
use siltir_realm::Realm;
use siltir_ui_shared::style::renewed;
use siltir_ui_shared::{Homeland, LandChanged, Me, WildChanged, world_is_open};
use siltir_world::scatter::{Kind, PATCH, Scatter, Thing};
use siltir_world::{CELL, Land};

/// The trees and rocks around the player.
#[derive(Resource, Default)]
pub struct Obstacles {
    patch: Option<IVec2>,
    pub things: Vec<Thing>,
}

/// The land together with what stands on it.
pub struct Standing<'a> {
    pub land: &'a Land,
    pub obstacles: &'a Obstacles,
    pub builds: &'a Builds,
    /// The parts of pieces close to the body.
    parts: Vec<Part>,
}

impl<'a> Standing<'a> {
    /// What a body near a point can bump into.
    #[must_use]
    pub fn around(point: Vec3, realm: &'a Realm, obstacles: &'a Obstacles) -> Self {
        let parts = realm.builds.parts_around(point).collect();
        Self { land: &realm.land, obstacles, builds: &realm.builds, parts }
    }
}

impl Solid for Standing<'_> {
    fn density(&self, point: Vec3) -> f32 {
        let around = |thing: &Thing| density_of(thing, point);
        let things = self.obstacles.things.iter().map(around);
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
pub fn density_of(thing: &Thing, point: Vec3) -> f32 {
    let away = point - thing.at;
    let distance = if thing.kind == Kind::Rock {
        (away - Vec3::Y * 0.1).length()
    } else if (-1.0..5.0).contains(&away.y) {
        away.xz().length()
    } else {
        return 0.0;
    };
    ((thing.girth() - distance) / CELL + 0.5).clamp(0.0, 1.0)
}

pub fn build(app: &mut App) {
    renewed::<Obstacles>(app);
    app.add_systems(FixedPreUpdate, look_around.run_if(world_is_open));
}

fn look_around(
    mut obstacles: ResMut<Obstacles>,
    mut changes: (MessageReader<LandChanged>, MessageReader<WildChanged>),
    homeland: Res<Homeland>,
    me: Res<Me>,
) {
    let patch = (me.body.feet.xz() / PATCH).floor().as_ivec2();
    let changed = changes.0.read().count() + changes.1.read().count() > 0;
    if obstacles.patch == Some(patch) && !changed {
        return;
    }
    let land = &homeland.0.land;
    let (strata, scatter) = (land.strata(), Scatter::new(land.seed()));
    let things = (0..9)
        .map(|index| patch + IVec2::new(index % 3 - 1, index / 3 - 1))
        .flat_map(|near| scatter.patch(&strata, near))
        .filter(|thing| homeland.0.stands(thing))
        .collect();
    *obstacles = Obstacles { patch: Some(patch), things };
}
