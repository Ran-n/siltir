/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:16.075897
+ Revised: 	2026/12/29 11:13:05.183927
*/

//! Where the game keeps things on this computer, and its settings.

mod installer;

pub use installer::{InstallerLanguage, Pick};

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

/// The variable that names another folder for everything the game keeps, for trying things out.
const OTHER_FOLDER: &str = "SILTIR_DATA_DIR";
const SETTINGS: &str = "settings.json";
const WORLDS: &str = "worlds";
const PICTURES: &str = "pictures";

/// What a person chose, remembered between games.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The code of the language, once someone chose one.
    pub language: Option<String>,
    /// The last pick in the installer that was taken over, by its time.
    pub installer_pick: Option<String>,
    /// Whether the camera is behind the farmer.
    pub from_behind: bool,
    /// The name of the look of the game, once someone chose one.
    pub look: Option<String>,
    /// Whether the game runs in a window instead of filling the screen.
    pub windowed: bool,
    /// The field of view in degrees, once someone chose one.
    pub field_of_view: Option<u8>,
    pub updates: Updates,
}

/// What is remembered about new versions of the game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    /// Whether the game looks for new versions by itself.
    pub check_automatically: bool,
    /// When it last got an answer, in seconds since the epoch.
    pub last_check: Option<i64>,
    /// The version that is not to be offered.
    pub skipped_version: Option<String>,
    /// The version that ran last, which tells the first run after an update.
    pub last_run_version: Option<String>,
    /// What went wrong while closing for an update, for the next start to say.
    pub update_failed: Option<String>,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            check_automatically: true,
            last_check: None,
            skipped_version: None,
            last_run_version: None,
            update_failed: None,
        }
    }
}

/// The settings in use, shared by everything that reads or changes them. Every clone is the same.
#[derive(Clone, Debug, Default)]
pub struct Remembered {
    /// Without one, nothing is written.
    storage: Option<Storage>,
    settings: Arc<Mutex<Settings>>,
}

impl Remembered {
    /// Settings that begin as `settings` and are written to `storage` whenever they change.
    #[must_use]
    pub fn new(storage: Option<Storage>, settings: Settings) -> Self {
        Self { storage, settings: Arc::new(Mutex::new(settings)) }
    }

    /// Looks something up.
    pub fn read<T>(&self, look: impl FnOnce(&Settings) -> T) -> T {
        look(&self.settings.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Changes something, and writes it down if it is any different.
    ///
    /// # Errors
    /// When the disk refuses. The change still holds until the game ends.
    pub fn change(&self, edit: impl FnOnce(&mut Settings)) -> io::Result<()> {
        let mut settings = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        let before = settings.clone();
        edit(&mut settings);
        match &self.storage {
            Some(storage) if *settings != before => storage.remember(&settings),
            _ => Ok(()),
        }
    }
}

/// The folder that holds settings and worlds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Storage {
    folder: PathBuf,
}

impl Storage {
    /// The folder that was named to keep everything in for this run, if one was.
    #[must_use]
    pub fn chosen_folder() -> Option<PathBuf> {
        std::env::var_os(OTHER_FOLDER).map(PathBuf::from)
    }

    /// The usual folder for games of the person signed in, if the system names one.
    #[must_use]
    pub fn of_this_user() -> Option<Self> {
        if let Some(chosen) = Self::chosen_folder() {
            return Some(Self::at(&chosen));
        }
        let folders = directories::ProjectDirs::from("", "", "Siltir")?;
        Some(Self::at(folders.data_dir()))
    }

    /// The folder for downloads that can be made again, if the system names one.
    #[must_use]
    pub fn cache_of_this_user() -> Option<PathBuf> {
        if let Some(chosen) = Self::chosen_folder() {
            return Some(chosen.join("cache"));
        }
        let folders = directories::ProjectDirs::from("", "", "Siltir")?;
        Some(folders.cache_dir().to_owned())
    }

    /// Another folder, for trying things out.
    #[must_use]
    pub fn at(folder: &Path) -> Self {
        Self { folder: folder.to_owned() }
    }

    /// The folder itself.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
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

    /// Makes a folder for a new world. It is numbered, because a name can hold anything.
    ///
    /// # Errors
    /// When the disk refuses.
    pub fn fresh_world(&self) -> io::Result<PathBuf> {
        let worlds = self.folder.join(WORLDS);
        fs::create_dir_all(&worlds)?;
        let mut number = 1_u32;
        loop {
            let folder = worlds.join(format!("world-{number}"));
            match fs::create_dir(&folder) {
                Ok(()) => return Ok(folder),
                // Another running game may have been quicker.
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                Err(error) => return Err(error),
            }
        }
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
        let Ok(text) = fs::read_to_string(self.folder.join(SETTINGS)) else {
            return Settings::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            tracing::warn!("the settings are damaged and count as never chosen: {error}");
            Settings::default()
        })
    }

    /// Remembers the settings.
    ///
    /// # Errors
    /// When the disk refuses.
    pub fn remember(&self, settings: &Settings) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let fresh = self.folder.join("settings.new");
        let file = fs::File::create(&fresh)?;
        io::Write::write_all(&mut &file, serde_json::to_string_pretty(settings)?.as_bytes())?;
        file.sync_all()?;
        drop(file);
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
