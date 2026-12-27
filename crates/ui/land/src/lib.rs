/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:17.575543
+ Revised: 	2026/12/27 19:49:17.575543
*/

//! Draws the land: fine and diggable around the player, coarser towards the horizon.

pub mod drape;
pub mod material;
pub mod palette;
pub mod piece;
pub mod quarry;
pub mod terrain;
pub mod tile;

pub use piece::Piece;
pub use terrain::{LandDrawn, Terrain};

use bevy::prelude::*;

/// Loads, draws and forgets land as the player moves.
pub struct LandPlugin;

impl Plugin for LandPlugin {
    fn build(&self, app: &mut App) {
        material::build(app);
        terrain::build(app);
    }
}
