/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.494729
+ Revised: 	2026/12/27 19:49:24.494729
*/

//! What the player holds.

use bevy::prelude::*;
use siltir_farming::Crop;
use siltir_world::Ground;

/// Something to hold and use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tool {
    #[default]
    Spade,
    Rake,
    Hoe,
    WateringCan,
    Axe,
    Seeds(Crop),
}

impl Tool {
    /// Every tool, in the order of the keys 1 to 9.
    pub const ALL: [Self; 9] = [
        Self::Spade,
        Self::Rake,
        Self::Hoe,
        Self::WateringCan,
        Self::Axe,
        Self::Seeds(Crop::Wheat),
        Self::Seeds(Crop::Cabbage),
        Self::Seeds(Crop::Pumpkin),
        Self::Seeds(Crop::Duskbell),
    ];

    /// Whether it works on one plot of a field and not on the shape of the land.
    #[must_use]
    pub const fn is_for_fields(self) -> bool {
        !matches!(self, Self::Spade | Self::Rake | Self::Axe)
    }

    /// The tool some steps further along, going round at the ends.
    #[must_use]
    pub fn step(self, steps: i32) -> Self {
        let count = i32::try_from(Self::ALL.len()).unwrap_or(1);
        let here = Self::ALL.iter().position(|tool| *tool == self).unwrap_or(0);
        let next = (i32::try_from(here).unwrap_or(0) + steps).rem_euclid(count);
        Self::ALL[usize::try_from(next).unwrap_or(0)]
    }
}

/// The tool in hand, and the kind of ground the spade puts down.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hand {
    pub tool: Tool,
    pub ground: Ground,
}
