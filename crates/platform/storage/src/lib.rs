//! Where the game keeps things on this computer, and its settings.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const SETTINGS: &str = "settings.json";

/// What a person chose, remembered between games.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The code of the language, once someone chose one.
    pub language: Option<String>,
    /// Whether the camera is behind the farmer.
    pub from_behind: bool,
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

    /// The folder of the world being played.
    #[must_use]
    pub fn world(&self) -> PathBuf {
        self.folder.join("worlds").join("home")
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

/// The code of the system's language, such as `gl-ES`.
#[must_use]
pub fn system_language() -> String {
    sys_locale::get_locale().unwrap_or_default()
}
