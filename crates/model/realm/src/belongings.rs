//! What a player carries.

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

    /// How many of a crop there are.
    #[must_use]
    pub fn crops(&self, crop: Crop) -> u32 {
        self.crops.get(&crop).copied().unwrap_or(0)
    }
}
