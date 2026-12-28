/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 23:39:57.632762
+ Revised: 	2026/12/28 02:18:29.452094
*/

//! Hoppers: what falls into one, or lies in a chest over it, comes out below.

use crate::belongings::Belongings;
use crate::chests::room_of;
use crate::deed::Realm;
use crate::loose::{RADIUS, is_awake};
use glam::Vec3;
use siltir_building::{Piece, Place};

/// Steps between one thing and the next: 0.4 seconds.
const PACE: u32 = 8;

impl Realm {
    pub(crate) fn run_hoppers(&mut self, near: &[Vec3]) {
        self.catch_loose(near);
        if !self.steps().is_multiple_of(PACE) {
            return;
        }
        // From the lowest up in each stack, so that nothing goes through two of them at once.
        let hoppers: Vec<Place> = self
            .builds
            .iter()
            .filter(|(place, built)| built.piece == Piece::Hopper && is_awake(place.foot(), near))
            .map(|(place, _)| place)
            .collect();
        for place in hoppers {
            self.let_out(place);
            self.draw_in(place);
        }
    }

    /// Takes in whatever lies in the mouth of a hopper.
    fn catch_loose(&mut self, near: &[Vec3]) {
        let awake = self.loose.iter().filter(|(_, pile)| is_awake(pile.at, near));
        let mouths: Vec<Place> = awake.filter_map(|(_, pile)| self.mouth_at(pile.at)).collect();
        for mouth in mouths {
            let mut inside = self.chests.take(mouth);
            let room = room_of(Piece::Hopper);
            let is_in = |at: Vec3| {
                let place = Place::at(at - Vec3::Y * RADIUS);
                place == mouth.up(1) || place == mouth
            };
            self.loose.hand_over(&mut inside, room, |pile| is_in(pile.at));
            self.chests.put(mouth, inside);
        }
    }

    /// The hopper whose mouth holds a point.
    fn mouth_at(&self, point: Vec3) -> Option<Place> {
        let (foot, built) = self.builds.holding(Place::at(point - Vec3::Y * RADIUS))?;
        (built.piece == Piece::Hopper && point.y > foot.foot().y + 0.45).then_some(foot)
    }

    /// Passes one thing on to the chest or hopper below, or drops it where there is nothing.
    fn let_out(&mut self, place: Place) {
        if self.chests.inside(place).is_none() {
            return;
        }
        let below = place.up(-1);
        if let Some((foot, built)) = self.builds.holding(below) {
            if let Some(room) = room_of(built.piece) {
                self.pass_one((place, foot), room);
            }
            return;
        }
        let spout = place.foot() - Vec3::Y * (RADIUS + 0.02);
        if self.land.density(spout) >= 0.5 {
            return;
        }
        let mut inside = self.chests.take(place);
        let mut one = Belongings::default();
        inside.hand_over_one(&mut one, None);
        self.chests.put(place, inside);
        self.loose.put(one, (spout, Vec3::ZERO), 0.0);
    }

    /// Takes one thing out of the chest above. Another hopper there lets things out by itself.
    fn draw_in(&mut self, place: Place) {
        let above = self.builds.holding(place.up(Piece::Hopper.height()));
        if let Some((foot, built)) = above
            && built.piece == Piece::Chest
            && let Some(room) = room_of(Piece::Hopper)
        {
            self.pass_one((foot, place), room);
        }
    }

    /// Moves one thing from one place that keeps things to another.
    fn pass_one(&mut self, (from, to): (Place, Place), room: u32) {
        let (mut giving, mut taking) = (self.chests.take(from), self.chests.take(to));
        giving.hand_over_one(&mut taking, Some(room));
        self.chests.put(from, giving);
        self.chests.put(to, taking);
    }
}

impl Belongings {
    /// Hands over one whole thing, the first kind that still fits there.
    fn hand_over_one(&mut self, to: &mut Self, room: Option<u32>) {
        let goods: Vec<_> = self.goods().map(|(good, _)| (good, good.one())).collect();
        goods.into_iter().any(|one| self.hand_over(to, one, room) > 0);
    }
}
