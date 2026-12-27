/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:10.268476
+ Revised: 	2026/12/27 22:19:56.337739
*/

//! Worlds on disk.
//!
//! A world is a folder. `world.json` holds its seed, time, fields and player; `land.bin` holds the
//! ground that was dug or put down. The land itself is never saved, because it grows back from the
//! seed. Both files are written beside the old ones and then swapped in, so a crash while saving
//! leaves the last good save.

mod ground;
mod record;

use glam::Vec3;
use siltir_player::Gaze;
use siltir_realm::{Belongings, Belt, Realm};
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

const WORLD: &str = "world.json";
const LAND: &str = "land.bin";

/// A world and the player in it, as saved.
#[derive(Clone, Debug)]
pub struct Saved {
    /// What the player called it.
    pub name: String,
    pub realm: Realm,
    pub belongings: Belongings,
    pub feet: Vec3,
    pub gaze: Gaze,
    /// What the player has ready.
    pub belt: Belt,
}

/// Why a world could not be saved or read.
#[derive(Debug)]
pub enum SaveError {
    Disk(io::Error),
    /// A file is damaged, or not one of ours.
    Unreadable(String),
    /// It was made by a newer version of the game.
    TooNew(u32),
}

impl fmt::Display for SaveError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disk(error) => write!(out, "the disk refused: {error}"),
            Self::Unreadable(what) => write!(out, "the save is unreadable: {what}"),
            Self::TooNew(format) => write!(out, "the save has format {format}, which is newer"),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<io::Error> for SaveError {
    fn from(error: io::Error) -> Self {
        Self::Disk(error)
    }
}

/// Whether a folder holds a world.
#[must_use]
pub fn exists(folder: &Path) -> bool {
    folder.join(WORLD).is_file()
}

/// What a list of worlds shows of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub name: String,
    /// The day it is there, counted from 1.
    pub day: u32,
}

/// Reads only what a list of worlds needs.
///
/// # Errors
/// When the file is missing, damaged or made by a newer version.
pub fn summary(folder: &Path) -> Result<Summary, SaveError> {
    record::summary(&fs::read_to_string(folder.join(WORLD))?)
}

/// Writes a world into its folder.
///
/// # Errors
/// When the disk refuses. The save that was there before stays good.
pub fn save(folder: &Path, saved: &Saved) -> Result<(), SaveError> {
    fs::create_dir_all(folder)?;
    let record = record::write(saved)?;
    // The land goes first: with new land and an old record nothing is lost but the last minutes.
    replace(&folder.join(LAND), &ground::write(&saved.realm.land))?;
    replace(&folder.join(WORLD), record.as_bytes())
}

/// Reads a world from its folder.
///
/// # Errors
/// When a file is missing, damaged or made by a newer version.
pub fn load(folder: &Path) -> Result<Saved, SaveError> {
    let mut saved = record::read(&fs::read_to_string(folder.join(WORLD))?)?;
    ground::read(&fs::read(folder.join(LAND))?, &mut saved.realm.land)?;
    Ok(saved)
}

fn replace(path: &Path, content: &[u8]) -> Result<(), SaveError> {
    let fresh = path.with_extension("new");
    let file = fs::File::create(&fresh)?;
    io::Write::write_all(&mut &file, content)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&fresh, path)?;
    Ok(())
}
