/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.484331
+ Revised: 	2026/12/27 22:19:55.059153
*/

//! What a player gathers from the land itself.

use serde::{Deserialize, Serialize};
use siltir_world::{Bloom, WildKind};

/// Something gathered that did not come from a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Find {
    Wood,
    Stick,
    Pebble,
    Grass,
    Mushroom,
    Daisy,
    Buttercup,
    Poppy,
    Violet,
    Mallow,
}

impl Find {
    /// Everything there is to find, in the order it is listed.
    pub const ALL: [Self; 10] = [
        Self::Wood,
        Self::Stick,
        Self::Pebble,
        Self::Grass,
        Self::Mushroom,
        Self::Daisy,
        Self::Buttercup,
        Self::Poppy,
        Self::Violet,
        Self::Mallow,
    ];

    /// What it is once it stands on the land, if it can.
    #[must_use]
    pub const fn wild_kind(self) -> Option<WildKind> {
        Some(match self {
            Self::Wood => return None,
            Self::Stick => WildKind::Stick,
            Self::Pebble => WildKind::Pebble,
            Self::Grass => WildKind::TallGrass,
            Self::Mushroom => WildKind::Mushroom,
            Self::Daisy => WildKind::Flower(Bloom::Daisy),
            Self::Buttercup => WildKind::Flower(Bloom::Buttercup),
            Self::Poppy => WildKind::Flower(Bloom::Poppy),
            Self::Violet => WildKind::Flower(Bloom::Violet),
            Self::Mallow => WildKind::Flower(Bloom::Mallow),
        })
    }
}

impl From<WildKind> for Find {
    fn from(kind: WildKind) -> Self {
        match kind {
            WildKind::TallGrass => Self::Grass,
            WildKind::Mushroom => Self::Mushroom,
            WildKind::Stick => Self::Stick,
            WildKind::Pebble => Self::Pebble,
            WildKind::Flower(Bloom::Daisy) => Self::Daisy,
            WildKind::Flower(Bloom::Buttercup) => Self::Buttercup,
            WildKind::Flower(Bloom::Poppy) => Self::Poppy,
            WildKind::Flower(Bloom::Violet) => Self::Violet,
            WildKind::Flower(Bloom::Mallow) => Self::Mallow,
        }
    }
}
