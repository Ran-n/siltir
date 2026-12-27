/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:44:13.609329
+ Revised: 	2026/12/27 22:49:18.441545
*/

//! What a player can hold, and the nine places of the belt that hold it ready.

use crate::finds::Find;
use serde::{Deserialize, Serialize};
use siltir_building::Piece;
use siltir_farming::Crop;

/// Something to hold and use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    #[default]
    Spade,
    Rake,
    Hoe,
    WateringCan,
    Axe,
    Seeds(Crop),
    /// Something found, to put down again.
    Find(Find),
    /// Something to build.
    Piece(Piece),
}

impl Tool {
    /// The tools every player has.
    pub const OWNED: [Self; 5] = [Self::Spade, Self::Rake, Self::Hoe, Self::WateringCan, Self::Axe];

    /// Everything that can be held.
    pub fn every() -> impl Iterator<Item = Self> {
        let finds = Find::ALL.into_iter().filter(|find| find.wild_kind().is_some());
        Self::OWNED
            .into_iter()
            .chain(Crop::ALL.map(Self::Seeds))
            .chain(finds.map(Self::Find))
            .chain(Piece::every().map(Self::Piece))
    }

    /// Whether it works on one plot of a field and not on the shape of the land.
    #[must_use]
    pub const fn is_for_fields(self) -> bool {
        matches!(self, Self::Hoe | Self::WateringCan | Self::Seeds(_))
    }
}

/// How many places there are on the belt, one for each of the keys 1 to 9.
pub const PLACES: usize = 9;

/// The nine things a player has ready, and which of them is in the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Belt {
    places: [Tool; PLACES],
    chosen: usize,
}

impl Default for Belt {
    fn default() -> Self {
        let [spade, rake, hoe, can, axe] = Tool::OWNED;
        let [wheat, cabbage, pumpkin, duskbell] = Crop::ALL.map(Tool::Seeds);
        Self { places: [spade, rake, hoe, can, axe, wheat, cabbage, pumpkin, duskbell], chosen: 0 }
    }
}

impl Belt {
    /// What each place holds.
    #[must_use]
    pub const fn places(&self) -> &[Tool; PLACES] {
        &self.places
    }

    /// The number of the chosen place, from 0. A damaged save cannot lead outside the belt.
    #[must_use]
    pub const fn chosen(&self) -> usize {
        if self.chosen < PLACES { self.chosen } else { 0 }
    }

    /// What is in the hand.
    #[must_use]
    pub const fn tool(&self) -> Tool {
        self.places[self.chosen()]
    }

    /// Takes the thing of a place into the hand. A place that does not exist changes nothing.
    pub const fn choose(&mut self, place: usize) {
        if place < PLACES {
            self.chosen = place;
        }
    }

    /// Goes some places along, round at the ends.
    pub fn step(&mut self, steps: isize) {
        self.chosen = (self.chosen() + PLACES).wrapping_add_signed(steps % 9) % PLACES;
    }

    /// Puts something in the chosen place. If another place had it, the two change places, so that
    /// nothing is ever there twice.
    pub fn put(&mut self, tool: Tool) {
        let here = self.chosen();
        if let Some(there) = self.places.iter().position(|one| *one == tool) {
            self.places.swap(here, there);
        } else {
            self.places[here] = tool;
        }
    }

    /// Takes something into the hand from wherever it is.
    pub fn take(&mut self, tool: Tool) {
        match self.places.iter().position(|one| *one == tool) {
            Some(there) => self.chosen = there,
            None => self.put(tool),
        }
    }
}
