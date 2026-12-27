/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.206436
+ Revised: 	2026/12/27 22:19:54.949830
*/

//! What a player carries.

use crate::finds::Find;
use siltir_farming::{Crop, Seed, SeedPouch};
use siltir_heredity::{Chance, Heritage};
use siltir_world::Bag;
use std::collections::BTreeMap;

/// Everything one player carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Belongings {
    pub bag: Bag,
    pub pouch: SeedPouch,
    pub crops: BTreeMap<Crop, u32>,
    pub finds: BTreeMap<Find, u32>,
}

impl Belongings {
    /// What a new player starts with: a handful of wild seeds of every kind.
    #[must_use]
    pub fn to_start_with(chance: &mut Chance) -> Self {
        let mut belongings = Self::default();
        for crop in Crop::ALL {
            for _ in 0..12 {
                belongings.pouch.add(Seed { crop, heritage: Heritage::wild(chance) });
            }
        }
        belongings
    }

    /// Puts in something that was gathered.
    pub fn keep(&mut self, find: Find, amount: u32) {
        *self.finds.entry(find).or_default() += amount;
    }

    /// Takes out something that was gathered, if there is enough of it.
    #[must_use]
    pub fn spend(&mut self, find: Find, amount: u32) -> bool {
        let held = self.finds.get(&find).copied().unwrap_or(0);
        if held < amount {
            return false;
        }
        if held == amount {
            self.finds.remove(&find);
        } else {
            self.finds.insert(find, held - amount);
        }
        true
    }

    /// How many of a crop there are.
    #[must_use]
    pub fn crops(&self, crop: Crop) -> u32 {
        self.crops.get(&crop).copied().unwrap_or(0)
    }
}
