/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:07.272915
+ Revised: 	2026/12/27 23:27:28.819496
*/

//! Seeds, and the pouch they are carried in.

use crate::crop::Crop;
use serde::{Deserialize, Serialize};
use siltir_heredity::{Heritage, Trait};

/// A seed that will grow into a plant with this heritage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seed {
    pub crop: Crop,
    pub heritage: Heritage,
}

/// The seeds a player carries, in the order they were gathered.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedPouch {
    seeds: Vec<Seed>,
}

impl SeedPouch {
    /// Puts a seed in.
    pub fn add(&mut self, seed: Seed) {
        self.seeds.push(seed);
    }

    /// How many seeds of a kind there are.
    #[must_use]
    pub fn count(&self, crop: Crop) -> usize {
        self.seeds.iter().filter(|seed| seed.crop == crop).count()
    }

    /// Hands over some seeds of a kind, the first ones gathered first.
    pub fn hand_over(&mut self, to: &mut Self, crop: Crop, count: usize) {
        let mut left = count;
        self.seeds.retain(|seed| {
            let goes = left > 0 && seed.crop == crop;
            if goes {
                left -= 1;
                to.seeds.push(*seed);
            }
            !goes
        });
    }

    /// Takes the best seed of a kind: the one whose useful traits add up to the most.
    pub fn take_best(&mut self, crop: Crop) -> Option<Seed> {
        let promise = |seed: &Seed| {
            [Trait::Bounty, Trait::Vigour, Trait::Hardiness]
                .iter()
                .map(|which| u32::from(seed.heritage.shows(*which)))
                .sum::<u32>()
        };
        let of_kind = self.seeds.iter().enumerate().filter(|(_, seed)| seed.crop == crop);
        let best = of_kind.max_by_key(|(_, seed)| promise(seed)).map(|(at, _)| at)?;
        Some(self.seeds.remove(best))
    }
}
