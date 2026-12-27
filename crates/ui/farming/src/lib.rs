/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:17.225511
+ Revised: 	2026/12/27 19:49:17.225511
*/

//! Draws tilled soil and the crops on it.

pub mod crops;
pub mod rows;

use bevy::prelude::*;

/// Shows the fields as they grow.
pub struct FarmingPlugin;

impl Plugin for FarmingPlugin {
    fn build(&self, app: &mut App) {
        rows::build(app);
    }
}
