/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:52:08.945328
+ Revised: 	2026/12/28 00:20:41.522806
*/

//! Chests and hoppers, and moving things in and out of them.

use crate::belongings::Belongings;
use crate::deed::{News, Outcome, Realm};
use crate::goods::Good;
use siltir_building::{Piece, Place};
use std::collections::BTreeMap;

/// How many things a chest holds. Earth counts by the whole one, begun ones too.
pub const ROOM: u32 = 1728;

/// How many things a piece holds, if it keeps any.
#[must_use]
pub const fn room_of(piece: Piece) -> Option<u32> {
    match piece {
        Piece::Chest => Some(ROOM),
        Piece::Hopper => Some(320),
        _ => None,
    }
}

/// What is in every chest and hopper, by the place of its foot. An empty one is not listed.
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

    /// Takes out everything that is in one.
    pub(crate) fn take(&mut self, place: Place) -> Belongings {
        self.0.remove(&place).unwrap_or_default()
    }

    /// Puts everything back that [`Self::take`] took out, more or less by now.
    pub(crate) fn put(&mut self, place: Place, inside: Belongings) {
        if inside.size() > 0 {
            self.0.insert(place, inside);
        }
    }

    /// Every chest that is not empty, for saving.
    pub fn iter(&self) -> impl Iterator<Item = (Place, &Belongings)> {
        self.0.iter().map(|(place, inside)| (*place, inside))
    }
}

impl Belongings {
    /// How much room everything takes.
    #[must_use]
    pub fn size(&self) -> u32 {
        self.goods().map(|(good, amount)| amount.div_ceil(good.one())).sum()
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
        let others = to.size() - there.div_ceil(good.one());
        let most = room.map_or(u32::MAX, |room| {
            (room.saturating_sub(others) * good.one()).saturating_sub(there)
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
    /// How many things fit into what has its foot in a place, if it keeps any.
    fn room_at(&self, place: Place) -> Option<u32> {
        let (foot, built) = self.builds.holding(place)?;
        room_of(built.piece).filter(|_| foot == place)
    }

    pub(crate) fn store(
        &mut self,
        place: Place,
        goods: (Good, u32),
        own: &mut Belongings,
    ) -> Outcome {
        let Some(room) = self.room_at(place).filter(|_| own.amount(goods.0).min(goods.1) > 0)
        else {
            return Outcome::default();
        };
        let mut inside = self.chests.take(place);
        let went = own.hand_over(&mut inside, goods, Some(room));
        self.chests.put(place, inside);
        let news = if went == 0 { News::ChestFull } else { News::Stored };
        Outcome { news: Some(news), ..Outcome::default() }
    }

    pub(crate) fn withdraw(
        &mut self,
        place: Place,
        goods: (Good, u32),
        own: &mut Belongings,
    ) -> Outcome {
        if self.chests.inside(place).is_none() {
            return Outcome::default();
        }
        let mut inside = self.chests.take(place);
        inside.hand_over(own, goods, None);
        self.chests.put(place, inside);
        Outcome { news: Some(News::Stored), ..Outcome::default() }
    }

    /// Gives someone everything from a chest that is going away.
    pub(crate) fn empty_chest(&mut self, place: Place, own: &mut Belongings) {
        self.chests.take(place).hand_over_all(own);
    }
}
