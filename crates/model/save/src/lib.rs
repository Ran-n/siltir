/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:10.268476
+ Revised: 	2026/12/28 02:18:30.157498
*/

//! Worlds on disk.
//!
//! A world is a folder. `world.json` holds its seed, time, fields and player; `land-1.bin` holds
//! the ground that was dug or put down. The land itself is never saved, because it grows back from
//! the seed. Every save writes a land file with a new number, and `world.json` names the one it goes
//! with. Swapping in `world.json` is what makes the save count, so a crash at any moment leaves
//! either the whole old save or the whole new one.

mod ground;
mod record;

use glam::Vec3;
use siltir_player::Gaze;
use siltir_realm::{Belongings, Belt, Realm};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const WORLD: &str = "world.json";
const LAND: &str = "land-";
/// Held by the game that has the world open.
const MARK: &str = "in-use";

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
    /// Another running game has it open.
    InUse,
}

impl fmt::Display for SaveError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disk(error) => write!(out, "the disk refused: {error}"),
            Self::Unreadable(what) => write!(out, "the save is unreadable: {what}"),
            Self::TooNew(format) => write!(out, "the save has format {format}, which is newer"),
            Self::InUse => write!(out, "another running game has the world open"),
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
    let before = lands(folder)?;
    let newest = before.iter().map(|(number, _)| *number).max().unwrap_or(0);
    let land = format!("{LAND}{}.bin", newest + 1);
    let record = record::write(saved, &land)?;
    write(&folder.join(&land), &ground::write(&saved.realm.land))?;
    let fresh = folder.join("world.new");
    write(&fresh, record.as_bytes())?;
    fs::rename(&fresh, folder.join(WORLD))?;
    // The save counts now. An old land file that will not go is tried again next time.
    before.iter().for_each(|(_, old)| drop(fs::remove_file(old)));
    Ok(())
}

/// Every land file in a folder, with its number. The one of the first formats has none.
fn lands(folder: &Path) -> io::Result<Vec<(u64, PathBuf)>> {
    let number = |path: &Path| {
        let name = path.file_name()?.to_str()?;
        if name == record::FIRST_LAND {
            return Some(0);
        }
        name.strip_prefix(LAND)?.strip_suffix(".bin")?.parse().ok()
    };
    let paths = fs::read_dir(folder)?.map(|entry| Ok(entry?.path()));
    let paths: Vec<PathBuf> = paths.collect::<io::Result<_>>()?;
    Ok(paths.into_iter().filter_map(|path| Some((number(&path)?, path))).collect())
}

/// Keeps a world for one running game, until it is dropped or the game ends in any way.
#[derive(Debug)]
pub struct Claim(#[expect(dead_code, reason = "the system frees it when it closes")] fs::File);

/// Claims a world, so that two running games never write the same one.
///
/// # Errors
/// [`SaveError::InUse`] when another game has it, or when the disk refuses.
pub fn claim(folder: &Path) -> Result<Claim, SaveError> {
    let mark = fs::File::create(folder.join(MARK))?;
    match mark.try_lock() {
        Ok(()) => Ok(Claim(mark)),
        Err(fs::TryLockError::WouldBlock) => Err(SaveError::InUse),
        Err(fs::TryLockError::Error(error)) => Err(error.into()),
    }
}

/// Reads a world from its folder.
///
/// # Errors
/// When a file is missing, damaged or made by a newer version.
pub fn load(folder: &Path) -> Result<Saved, SaveError> {
    let (mut saved, land) = record::read(&fs::read_to_string(folder.join(WORLD))?)?;
    ground::read(&fs::read(folder.join(land))?, &mut saved.realm.land)?;
    Ok(saved)
}

/// Writes a file and waits until it is really on the disk.
fn write(path: &Path, content: &[u8]) -> io::Result<()> {
    let file = fs::File::create(path)?;
    io::Write::write_all(&mut &file, content)?;
    file.sync_all()
}
