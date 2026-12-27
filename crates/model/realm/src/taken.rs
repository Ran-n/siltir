/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.672212
+ Revised: 	2026/12/27 19:49:09.672212
*/

//! What players took from the land that grew by itself.
//!
//! Trees, rocks, flowers and grass follow from the seed, so only what is gone has to be known.

use glam::IVec2;
use std::collections::{BTreeMap, BTreeSet};

/// Blows it takes to fell a tree or break a rock.
pub const BLOWS: u8 = 5;

type Spot = (i32, i32);

/// Everything that is gone, by the square it had.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taken {
    /// Small things, with the second of the world's life at which they are back. Without one they
    /// never are.
    wild: BTreeMap<Spot, Option<u32>>,
    /// Trees and rocks.
    felled: BTreeSet<Spot>,
    /// The tree or rock being struck, and how often it was. Nobody remembers it for long, so it is
    /// not saved.
    struck: Option<(Spot, u8)>,
}

impl Taken {
    /// Whether the small thing of a square is gone.
    #[must_use]
    pub fn has_wild(&self, spot: IVec2) -> bool {
        self.wild.contains_key(&spot.into())
    }

    /// Whether the tree or rock of a square is gone.
    #[must_use]
    pub fn has_felled(&self, spot: IVec2) -> bool {
        self.felled.contains(&spot.into())
    }

    /// Takes a small thing, until some second or for good.
    pub fn take(&mut self, spot: IVec2, back: Option<u32>) {
        self.wild.insert(spot.into(), back);
    }

    /// Takes a tree or rock away.
    pub fn fell(&mut self, spot: IVec2) {
        self.felled.insert(spot.into());
        self.struck = None;
    }

    /// Counts a blow. The answer is whether it was the last one needed.
    pub fn strike(&mut self, spot: IVec2) -> bool {
        let spot = spot.into();
        let before = self.struck.filter(|(last, _)| *last == spot).map_or(0, |(_, blows)| blows);
        self.struck = Some((spot, before + 1));
        before + 1 >= BLOWS
    }

    /// Lets everything grow back whose time has come, and says where.
    pub fn grow_back(&mut self, now: u32) -> Vec<IVec2> {
        let due = |back: &Option<u32>| back.is_some_and(|back| back <= now);
        let back: Vec<Spot> =
            self.wild.iter().filter(|(_, back)| due(back)).map(|(spot, _)| *spot).collect();
        self.wild.retain(|_, back| !due(back));
        back.into_iter().map(IVec2::from).collect()
    }

    /// The small things that are gone, for saving.
    pub fn wild(&self) -> impl Iterator<Item = (IVec2, Option<u32>)> {
        self.wild.iter().map(|(spot, back)| (IVec2::from(*spot), *back))
    }

    /// The trees and rocks that are gone, for saving.
    pub fn felled(&self) -> impl Iterator<Item = IVec2> {
        self.felled.iter().map(|spot| IVec2::from(*spot))
    }
}
