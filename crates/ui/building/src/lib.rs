/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.675362
+ Revised: 	2026/12/27 22:49:21.764052
*/

//! Draws what players build, and shows where the next piece would go.

pub mod ghost;
pub mod walls;

use bevy::prelude::*;

/// Shows everything built.
pub struct BuildingPlugin;

impl Plugin for BuildingPlugin {
    fn build(&self, app: &mut App) {
        walls::build(app);
        ghost::build(app);
    }
}
