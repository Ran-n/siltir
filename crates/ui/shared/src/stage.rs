/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.280686
+ Revised: 	2026/12/28 11:19:19.061652
*/

//! What the game is doing.

use bevy::prelude::*;

/// Whether a world is being chosen, still growing, being played, or waiting behind the menu, or
/// nothing can be done before the game has a licence.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stage {
    /// The start screen. No world is open.
    #[default]
    Title,
    Growing,
    Playing,
    /// Looking into the bag, while the world goes on.
    Packing,
    Paused,
    /// Without a licence. A world that was open stays open behind it, and nothing happens in it.
    Locked,
}

/// Whether the page about the game lies over the menu.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AboutOpen(pub bool);

/// Whether a list, such as that of the languages, hangs open over the menu.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListOpen(pub bool);

impl Stage {
    /// Whether time passes in the world.
    #[must_use]
    pub const fn goes_on(self) -> bool {
        matches!(self, Self::Playing | Self::Packing)
    }
}

/// For systems that work while time passes in the world.
#[must_use]
pub fn world_goes_on(stage: Res<State<Stage>>) -> bool {
    stage.get().goes_on()
}
