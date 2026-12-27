/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.465497
+ Revised: 	2026/12/28 00:20:43.194344
*/

//! Moves the player's body in small even steps, whatever the speed of the screen.

use crate::keys::Wish;
use crate::obstacles::Obstacles;
use bevy::prelude::*;
use siltir_realm::Standing;
use siltir_ui_shared::style::renewed;
use siltir_ui_shared::{Homeland, Me, world_goes_on};

/// Where the feet were a step ago, to show the body in between.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Footprint(Option<Vec3>);

impl Footprint {
    /// Where to show the feet, `part` of the way from the last step to this one.
    #[must_use]
    pub fn between(&self, now: Vec3, part: f32) -> Vec3 {
        self.0.map_or(now, |before| before.lerp(now, part))
    }
}

pub fn build(app: &mut App) {
    renewed::<Footprint>(app);
    app.add_systems(FixedUpdate, walk.run_if(world_goes_on));
}

fn walk(
    time: Res<Time>,
    homeland: Res<Homeland>,
    around: (Res<Obstacles>, Res<Wish>),
    mut moved: (ResMut<Me>, ResMut<Footprint>),
) {
    let (me, footprint) = (&mut *moved.0, &mut *moved.1);
    footprint.0 = Some(me.body.feet);
    let standing = Standing::around(me.body.feet, &homeland.0, &around.0.things);
    me.body.step(&standing, (me.gaze.heading(), around.1.0), time.delta_secs());
}
