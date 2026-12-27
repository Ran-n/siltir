/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.217660
+ Revised: 	2026/12/28 00:20:42.740527
*/

//! Tree trunks and rocks, which nobody can walk through.

use bevy::prelude::*;
use siltir_ui_shared::style::renewed;
use siltir_ui_shared::{Homeland, LandChanged, Me, WildChanged, world_is_open};
use siltir_world::scatter::{PATCH, Scatter, Thing};

/// The trees and rocks around the player.
#[derive(Resource, Default)]
pub struct Obstacles {
    patch: Option<IVec2>,
    pub things: Vec<Thing>,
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
