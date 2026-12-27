/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:44:13.640986
+ Revised: 	2026/12/28 00:20:41.678273
*/

//! One name for everything that can be carried or stored.

use crate::belongings::Belongings;
use crate::belt::Tool;
use crate::finds::Find;
use siltir_farming::Crop;
use siltir_world::{Ground, SPADE};

/// A kind of thing that can be carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Good {
    Earth(Ground),
    Seeds(Crop),
    Crop(Crop),
    Find(Find),
}

impl Good {
    /// Everything there is, in the order it is listed.
    pub fn every() -> impl Iterator<Item = Self> {
        let earths = Ground::ALL.into_iter().filter(|ground| ground.once_dug() == *ground);
        earths
            .map(Self::Earth)
            .chain(Crop::ALL.map(Self::Seeds))
            .chain(Crop::ALL.map(Self::Crop))
            .chain(Find::ALL.map(Self::Find))
    }

    /// The amount that is one whole thing.
    #[must_use]
    pub const fn one(self) -> u32 {
        if matches!(self, Self::Earth(_)) { SPADE } else { 1 }
    }

    /// What to hold in order to use it, if it can be held.
    #[must_use]
    pub fn tool(self) -> Option<Tool> {
        match self {
            Self::Earth(_) => Some(Tool::Spade),
            Self::Seeds(crop) => Some(Tool::Seeds(crop)),
            Self::Find(find) => find.wild_kind().map(|_| Tool::Find(find)),
            Self::Crop(_) => None,
        }
    }
}

impl Belongings {
    /// How much there is of something. Earth is counted in units, [`SPADE`] of them to a whole one.
    #[must_use]
    pub fn amount(&self, good: Good) -> u32 {
        match good {
            Good::Earth(ground) => self.bag.units(ground),
            Good::Seeds(crop) => u32::try_from(self.pouch.count(crop)).unwrap_or(u32::MAX),
            Good::Crop(crop) => self.crops(crop),
            Good::Find(find) => self.finds.get(&find).copied().unwrap_or(0),
        }
    }

    /// How many whole ones of something can be used.
    #[must_use]
    pub fn whole(&self, good: Good) -> u32 {
        self.amount(good) / good.one()
    }

    /// Puts in some of something. Seeds are not counted but each its own, so they are not put in
    /// this way.
    pub fn add(&mut self, good: Good, amount: u32) {
        match good {
            Good::Earth(ground) => self.bag.add(ground, amount),
            Good::Crop(crop) => *self.crops.entry(crop).or_default() += amount,
            Good::Find(find) => self.keep(find, amount),
            Good::Seeds(_) => {}
        }
    }

    /// Takes out some of something other than seeds. The answer is whether there was enough.
    pub fn remove(&mut self, good: Good, amount: u32) -> bool {
        match good {
            Good::Earth(ground) => self.bag.take(ground, amount),
            Good::Crop(crop) => match self.crops.get_mut(&crop) {
                Some(held) if *held > amount => {
                    *held -= amount;
                    true
                }
                Some(held) if *held == amount => {
                    self.crops.remove(&crop);
                    true
                }
                _ => false,
            },
            Good::Find(find) => self.spend(find, amount),
            Good::Seeds(_) => false,
        }
    }

    /// Everything there is some of.
    pub fn goods(&self) -> impl Iterator<Item = (Good, u32)> + '_ {
        Good::every().map(|good| (good, self.amount(good))).filter(|(_, amount)| *amount > 0)
    }
}
