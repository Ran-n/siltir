/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.914853
+ Revised: 	2026/12/27 19:49:18.914853
*/

//! Draws the sky and everything that grows by itself.
//!
//! Nothing here is only for show: flowers, tall grass, sticks, trees and rocks all come from the
//! world itself, and are gone once a player takes them.

pub mod foliage;
pub mod grass;
pub mod rocks;
pub mod sky;
pub mod small;
pub mod trees;
pub mod woods;

use bevy::prelude::*;

/// Sky, light, grass and trees.
pub struct NaturePlugin;

impl Plugin for NaturePlugin {
    fn build(&self, app: &mut App) {
        sky::build(app);
        grass::build(app);
        woods::build(app);
    }
}
