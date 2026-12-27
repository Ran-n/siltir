//! Draws the sky and everything that grows by itself: grass, trees, flowers and rocks.

pub mod foliage;
pub mod grass;
pub mod plants;
pub mod sky;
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
