/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:42.743801
+ Revised: 	2026/12/28 11:19:17.819467
*/

//! What the page about the game says: who makes it, the addresses its links open, and the licences
//! of everything in the game that other people made.

/// The game's name as people read it: the window title, `--version`, Windows' installed apps.
pub const DISPLAY_NAME: &str = "Siltir";
/// Who makes it, and where to write to them.
pub const AUTHOR: &str = "Ran#";
pub const CONTACT: &str = "ran.hash@proton.me";
/// The main repository; GitLab mirrors it.
pub const REPOSITORY: &str = "https://github.com/Ran-n/siltir";
/// The publisher's site.
pub const WEBSITE: &str = "https://breren.com";
/// The game's own licence.
pub const LICENCE: &str = "PayBack License v2.1";

const FONT_LICENCE: &str = include_str!("../../../../assets/fonts/FiraSans-LICENSE.txt");
const CRATE_LICENCES: &str = include_str!("../../../../THIRD-PARTY-LICENSES.txt");

/// The links the page offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Website,
    Licence,
    Source,
    Releases,
    Changelog,
    Issues,
}

impl Link {
    pub const ALL: [Self; 6] =
        [Self::Website, Self::Licence, Self::Source, Self::Releases, Self::Changelog, Self::Issues];

    /// Where the link leads.
    #[must_use]
    pub fn address(self) -> String {
        match self {
            Self::Website => WEBSITE.to_owned(),
            Self::Licence => format!("{REPOSITORY}/blob/main/LICENSE"),
            Self::Source => REPOSITORY.to_owned(),
            Self::Releases => format!("{REPOSITORY}/releases"),
            Self::Changelog => format!("{REPOSITORY}/blob/main/CHANGELOG.md"),
            Self::Issues => format!("{REPOSITORY}/issues"),
        }
    }
}

/// The licences of the letters and of every library in the game, as one text.
#[must_use]
pub fn third_party() -> String {
    format!("Fira Sans and Fira Mono\n\n{FONT_LICENCE}\n=====\n{CRATE_LICENCES}")
}
