/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:07.612491
+ Revised: 	2026/12/27 19:49:07.612491
*/

//! How living things pass on their traits.
//!
//! Each trait comes in two copies, one from each parent, as in real life. The stronger copy
//! shows more, so two plain-looking parents can have a remarkable child. Plants and animals share
//! these rules; what a trait does to a plant or an animal is decided by the crate that owns them.

use serde::{Deserialize, Serialize};

/// The strongest a copy of a trait can be.
pub const STRONGEST: u8 = 100;
/// One copy in this many comes out changed.
const CHANGE_ONE_IN: u64 = 6;

/// A quality that can be bred for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trait {
    /// How much one harvest or shearing gives.
    Bounty,
    /// How fast it grows.
    Vigour,
    /// How well it stands drought and cold, and how tough things made from it are.
    Hardiness,
    /// Its colour, from its kind's own (0) to the rarest ([`STRONGEST`]).
    Hue,
}

impl Trait {
    /// Every trait, in the order they are kept.
    pub const ALL: [Self; 4] = [Self::Bounty, Self::Vigour, Self::Hardiness, Self::Hue];
}

/// The two copies of one trait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct Pair(u8, u8);

impl Pair {
    /// What shows: mostly the stronger copy, and a little of the weaker one.
    fn shown(self) -> u8 {
        let (strong, weak) = (u16::from(self.0.max(self.1)), u16::from(self.0.min(self.1)));
        u8::try_from((strong * 3 + weak) / 4).unwrap_or(STRONGEST)
    }
}

/// Everything a living thing got from its parents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Heritage {
    pairs: [Pair; 4],
}

impl Heritage {
    /// A wild specimen: modest, and a little different every time.
    #[must_use]
    pub fn wild(chance: &mut Chance) -> Self {
        let mut pair = |most: u64| Pair(small(chance, most), small(chance, most));
        Self { pairs: [pair(36), pair(36), pair(36), pair(12)] }
    }

    /// How strongly a trait shows, from 0 to [`STRONGEST`].
    #[must_use]
    pub fn shows(&self, which: Trait) -> u8 {
        self.pairs[which as usize].shown()
    }

    /// The same as [`Self::shows`], as a part from 0 to 1.
    #[must_use]
    pub fn part(&self, which: Trait) -> f32 {
        f32::from(self.shows(which)) / f32::from(STRONGEST)
    }

    /// A child of two parents: one copy of each trait from each, now and then a changed one.
    #[must_use]
    pub fn child(&self, other: &Self, chance: &mut Chance) -> Self {
        let pairs = std::array::from_fn(|at| {
            Pair(pass_on(self.pairs[at], chance), pass_on(other.pairs[at], chance))
        });
        Self { pairs }
    }
}

fn small(chance: &mut Chance, limit: u64) -> u8 {
    u8::try_from(chance.below(limit)).unwrap_or(0)
}

fn pass_on(pair: Pair, chance: &mut Chance) -> u8 {
    let copy = if chance.below(2) == 0 { pair.0 } else { pair.1 };
    if chance.below(CHANGE_ONE_IN) != 0 {
        return copy;
    }
    // Changes lean upwards, so patient breeding gets somewhere.
    let (up, down) = (small(chance, 15), small(chance, 8));
    copy.saturating_add(up).saturating_sub(down).min(STRONGEST)
}

/// A repeatable source of luck. It is saved with the world, so everyone in it sees the same luck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chance(u64);

impl Chance {
    /// Luck that starts from a number.
    #[must_use]
    pub const fn new(start: u64) -> Self {
        Self(start)
    }

    /// The next whole number below `limit`, or 0 when the limit is 0.
    pub fn below(&mut self, limit: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)).checked_rem(limit).unwrap_or(0)
    }
}
