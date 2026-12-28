/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:33:39.764760
+ Revised: 	2026/12/28 19:51:07.300257
*/

//! What the installer wrote down about the language it ran in. `packaging/windows/siltir.iss` writes the
//! file; the choice made inside the game lives in `Settings`.

use crate::{Remembered, Settings};
use std::fs;
use std::io;
use std::path::Path;

const FILE: &str = "siltir-language.txt";

/// The language of an installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallerLanguage {
    /// Its code, such as `gl`.
    pub code: String,
    /// Who picked it and when. A silent installation picks nothing.
    pub pick: Option<Pick>,
}

/// One time somebody picked a language in the installer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    /// When, year first, so that later ones sort after earlier ones.
    pub when: String,
    /// The Windows account of the person at the screen.
    pub who: String,
}

impl InstallerLanguage {
    /// What stands beside the running program. A portable copy has nothing there.
    #[must_use]
    pub fn of_this_copy() -> Option<Self> {
        Self::in_folder(std::env::current_exe().ok()?.parent()?)
    }

    /// What stands in a folder: the code, then when and who on lines of their own.
    #[must_use]
    pub fn in_folder(folder: &Path) -> Option<Self> {
        let text = fs::read_to_string(folder.join(FILE)).ok()?;
        // The installer begins its files with a byte order mark.
        let mut lines = text.trim_start_matches('\u{feff}').lines().map(str::trim);
        let code = lines.next().filter(|code| !code.is_empty())?.to_owned();
        let pick = lines.next().zip(lines.next());
        let pick = pick.map(|(when, who)| Pick { when: when.to_owned(), who: who.to_owned() });
        Some(Self { code, pick })
    }
}

impl Remembered {
    /// Takes over a language picked in the installer, once for each time `me` picked one. What is chosen in
    /// the game afterwards stays, and so does the choice of everyone else on the computer.
    ///
    /// # Errors
    /// When the disk refuses. The language still holds until the game ends.
    pub fn follow_installer(&self, installer: &InstallerLanguage, me: &str) -> io::Result<()> {
        let Some(pick) = &installer.pick else { return Ok(()) };
        if pick.who.to_lowercase() != me.to_lowercase() {
            return Ok(());
        }
        self.change(|settings| take_over(settings, &installer.code, &pick.when))
    }
}

fn take_over(settings: &mut Settings, code: &str, when: &str) {
    // Older ones come up too: from a second copy, installed before this one.
    if settings.installer_pick.as_deref().is_none_or(|last| last < when) {
        settings.language = Some(code.to_owned());
        settings.installer_pick = Some(when.to_owned());
    }
}
