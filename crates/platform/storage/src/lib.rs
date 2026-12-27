/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:16.075897
+ Revised: 	2026/12/27 21:36:43.043109
*/

//! Where the game keeps things on this computer, and its settings.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const SETTINGS: &str = "settings.json";
const WORLDS: &str = "worlds";
const PICTURES: &str = "pictures";

/// What a person chose, remembered between games.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The code of the language, once someone chose one.
    pub language: Option<String>,
    /// Whether the camera is behind the farmer.
    pub from_behind: bool,
    /// The name of the look of the game, once someone chose one.
    pub look: Option<String>,
    /// Whether the game runs in a window instead of filling the screen.
    pub windowed: bool,
}

/// The folder that holds settings and worlds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Storage {
    folder: PathBuf,
}

impl Storage {
    /// The usual folder for games of the person signed in, if the system names one.
    #[must_use]
    pub fn of_this_user() -> Option<Self> {
        let folders = directories::ProjectDirs::from("", "", "Siltir")?;
        Some(Self::at(folders.data_dir()))
    }

    /// Another folder, for trying things out.
    #[must_use]
    pub fn at(folder: &Path) -> Self {
        Self { folder: folder.to_owned() }
    }

    /// The folders of all worlds, the last one saved first.
    #[must_use]
    pub fn worlds(&self) -> Vec<PathBuf> {
        let Ok(found) = fs::read_dir(self.folder.join(WORLDS)) else { return Vec::new() };
        let folders = found.flatten().map(|entry| entry.path()).filter(|path| path.is_dir());
        let mut dated: Vec<_> = folders.map(|path| (last_change(&path), path)).collect();
        dated.sort_by(|a, b| b.cmp(a));
        dated.into_iter().map(|(_, path)| path).collect()
    }

    /// A folder for a new world. It is numbered, because a name can hold anything.
    #[must_use]
    pub fn fresh_world(&self) -> PathBuf {
        let worlds = self.folder.join(WORLDS);
        let numbered = (1_u32..).map(|number| worlds.join(format!("world-{number}")));
        numbered.into_iter().find(|path| !path.exists()).unwrap_or(worlds)
    }

    /// The file for a new picture of the game.
    #[must_use]
    pub fn fresh_picture(&self) -> PathBuf {
        let pictures = self.folder.join(PICTURES);
        let numbered = (1_u32..).map(|number| pictures.join(format!("siltir-{number}.png")));
        numbered.into_iter().find(|path| !path.exists()).unwrap_or(pictures)
    }

    /// Reads the settings. Missing or damaged ones count as never chosen.
    #[must_use]
    pub fn settings(&self) -> Settings {
        let read = fs::read_to_string(self.folder.join(SETTINGS)).ok();
        read.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    /// Remembers the settings.
    ///
    /// # Errors
    /// When the disk refuses.
    pub fn remember(&self, settings: &Settings) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let fresh = self.folder.join("settings.new");
        fs::write(&fresh, serde_json::to_string_pretty(settings)?)?;
        fs::rename(fresh, self.folder.join(SETTINGS))
    }
}

/// When anything in a folder last changed.
fn last_change(folder: &Path) -> Option<SystemTime> {
    let files = fs::read_dir(folder).ok()?.flatten();
    files.filter_map(|file| file.metadata().ok()?.modified().ok()).max()
}

/// The code of the system's language, such as `gl-ES`.
#[must_use]
pub fn system_language() -> String {
    sys_locale::get_locale().unwrap_or_default()
}
