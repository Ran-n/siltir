/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:52:08.945328
+ Revised: 	2026/12/27 23:27:30.270915
*/

//! Chests, and moving things in and out of them.

use crate::belongings::Belongings;
use crate::deed::{News, Outcome, Realm};
use crate::goods::Good;
use siltir_building::{Piece, Place};
use siltir_world::SPADE;
use std::collections::BTreeMap;

/// How many things a chest holds. Earth counts by the whole one, begun ones too.
pub const ROOM: u32 = 1728;

/// What is in every chest, by the place of its foot. An empty one is not listed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chests(BTreeMap<Place, Belongings>);

impl Chests {
    /// What is in the chest of a place.
    #[must_use]
    pub fn inside(&self, place: Place) -> Option<&Belongings> {
        self.0.get(&place)
    }

    /// Fills a chest from a save.
    pub fn restore(&mut self, place: Place, inside: Belongings) {
        self.0.insert(place, inside);
    }

    /// Every chest that is not empty, for saving.
    pub fn iter(&self) -> impl Iterator<Item = (Place, &Belongings)> {
        self.0.iter().map(|(place, inside)| (*place, inside))
    }
}

/// How much of one whole thing there is in an amount.
const fn unit(good: Good) -> u32 {
    if matches!(good, Good::Earth(_)) { SPADE } else { 1 }
}

impl Belongings {
    /// How much room everything takes.
    #[must_use]
    pub fn size(&self) -> u32 {
        self.goods().map(|(good, amount)| amount.div_ceil(unit(good))).sum()
    }

    /// Hands over up to `amount` of something, as far as `room` things fit there in all. The answer
    /// is how much went over.
    pub fn hand_over(
        &mut self,
        to: &mut Self,
        (good, amount): (Good, u32),
        room: Option<u32>,
    ) -> u32 {
        let there = to.amount(good);
        let others = to.size() - there.div_ceil(unit(good));
        let most = room.map_or(u32::MAX, |room| {
            (room.saturating_sub(others) * unit(good)).saturating_sub(there)
        });
        let goes = amount.min(self.amount(good)).min(most);
        if let Good::Seeds(crop) = good {
            self.pouch.hand_over(&mut to.pouch, crop, goes as usize);
        } else if goes > 0 && self.remove(good, goes) {
            to.add(good, goes);
        }
        goes
    }

    /// Hands over everything there is.
    pub fn hand_over_all(&mut self, to: &mut Self) {
        for (good, amount) in self.goods().collect::<Vec<_>>() {
            self.hand_over(to, (good, amount), None);
        }
    }
}

impl Realm {
    /// The chest that has its foot in a place.
    fn is_chest(&self, place: Place) -> bool {
        let there = self.builds.holding(place);
        there.is_some_and(|(foot, built)| foot == place && built.piece == Piece::Chest)
    }

    pub(crate) fn store(
        &mut self,
        place: Place,
        goods: (Good, u32),
        own: &mut Belongings,
    ) -> Outcome {
        if !self.is_chest(place) || own.amount(goods.0) == 0 {
            return Outcome::default();
        }
        let inside = self.chests.0.entry(place).or_default();
        let went = own.hand_over(inside, goods, Some(ROOM));
        let news = if went == 0 { News::ChestFull } else { News::Stored };
        Outcome { news: Some(news), ..Outcome::default() }
    }

    pub(crate) fn withdraw(
        &mut self,
        place: Place,
        goods: (Good, u32),
        own: &mut Belongings,
    ) -> Outcome {
        let Some(inside) = self.chests.0.get_mut(&place) else { return Outcome::default() };
        inside.hand_over(own, goods, None);
        if inside.size() == 0 {
            self.chests.0.remove(&place);
        }
        Outcome { news: Some(News::Stored), ..Outcome::default() }
    }

    /// Gives someone everything from a chest that is going away.
    pub(crate) fn empty_chest(&mut self, place: Place, own: &mut Belongings) {
        if let Some(mut inside) = self.chests.0.remove(&place) {
            inside.hand_over_all(own);
        }
    }
}
