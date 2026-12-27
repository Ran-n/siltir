/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.484331
+ Revised: 	2026/12/27 19:49:09.484331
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
