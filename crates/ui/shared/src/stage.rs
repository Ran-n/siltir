//! What the game is doing.

use bevy::prelude::*;

/// Whether the world is still growing, being played, or waiting behind the menu.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stage {
    #[default]
    Growing,
    Playing,
    Paused,
}
