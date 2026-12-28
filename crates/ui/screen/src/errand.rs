/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.016069
+ Revised: 	2026/12/28 02:18:31.692099
*/

//! What the menus ask of the game, and what they show of the saved worlds.

use bevy::prelude::*;
use siltir_language::Text as Words;
use std::path::PathBuf;

/// Something that concerns whole worlds, asked for with a button.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum Errand {
    /// Opens the world kept in a folder.
    Open(PathBuf),
    /// Grows a new world. The seed is what was typed: a number, words or nothing at all.
    Create { name: String, seed: String },
    /// Saves the open world and goes back to the start screen.
    Leave,
    /// Ends the game.
    Quit,
}

/// One saved world, as the start screen lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldLine {
    pub folder: PathBuf,
    /// Its name and the day it is there, or why the save cannot be read.
    pub told: Result<(String, u32), Words>,
}

/// Every saved world, the last one played first.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Worlds(pub Vec<WorldLine>);

pub fn build(app: &mut App) {
    app.add_message::<Errand>();
    app.init_resource::<Worlds>();
}
