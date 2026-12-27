/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.311238
+ Revised: 	2026/12/27 19:49:18.311238
*/

//! Which squares of land to draw, and how finely.
//!
//! The land is a grid of large squares. A square near the player is drawn as sixteen smaller and
//! finer ones, and the smallest are columns of real, diggable ground. A square is only replaced
//! once all sixteen are ready, so no hole ever shows.

use bevy::prelude::*;
use std::collections::HashSet;

/// How far there is land to see, in metres.
const HORIZON: f32 = 9000.0;
/// How near the player must be for a square of each level to be split.
const SPLIT: [f32; 5] = [0.0, 44.0, 130.0, 460.0, 1900.0];
const LARGEST: u8 = 4;

/// A square of land. Level 0 is 16 metres wide and each level is four times wider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tile {
    pub level: u8,
    pub at: IVec2,
}

impl Tile {
    /// Its side, in metres.
    #[must_use]
    pub fn size(self) -> f32 {
        16.0 * 4.0_f32.powi(i32::from(self.level))
    }

    /// Its north-west corner, as `(x, z)`.
    #[must_use]
    pub fn corner(self) -> Vec2 {
        self.at.as_vec2() * self.size()
    }

    /// The sixteen squares it is made of.
    pub fn parts(self) -> impl Iterator<Item = Self> {
        let first = self.at * 4;
        let level = self.level.saturating_sub(1);
        (0..16).map(move |part| Self { level, at: first + IVec2::new(part % 4, part / 4) })
    }

    /// How far a place is from it. Zero inside.
    #[must_use]
    pub fn distance(self, place: Vec2) -> f32 {
        let low = self.corner();
        place.distance(place.clamp(low, low + self.size()))
    }
}

/// What to draw now and what to prepare.
#[derive(Clone, Debug, Default)]
pub struct Choice {
    pub shown: HashSet<Tile>,
    /// Everything shown or soon to be, the most urgent first.
    pub needed: Vec<Tile>,
}

/// Chooses the squares for a player at `focus`. `ready` says which can be drawn already.
#[must_use]
pub fn choose(focus: Vec2, ready: impl Fn(Tile) -> bool) -> Choice {
    let mut choice = Choice::default();
    let size = Tile { level: LARGEST, at: IVec2::ZERO }.size();
    let from = ((focus - HORIZON) / size).floor().as_ivec2();
    let to = ((focus + HORIZON) / size).floor().as_ivec2();
    for z in from.y..=to.y {
        for x in from.x..=to.x {
            let tile = Tile { level: LARGEST, at: IVec2::new(x, z) };
            if tile.distance(focus) < HORIZON {
                choice.needed.push(tile);
                choice.visit(tile, focus, &ready);
            }
        }
    }
    let urgency = |tile: &Tile| (u8::from(tile.level < LARGEST), tile.distance(focus));
    choice.needed.sort_by(|a, b| {
        let (a, b) = (urgency(a), urgency(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    choice
}

impl Choice {
    fn visit(&mut self, tile: Tile, focus: Vec2, ready: &impl Fn(Tile) -> bool) {
        if tile.distance(focus) >= SPLIT[usize::from(tile.level)] || tile.level == 0 {
            self.shown.insert(tile);
            return;
        }
        self.needed.extend(tile.parts());
        if tile.parts().all(ready) {
            tile.parts().for_each(|part| self.visit(part, focus, ready));
        } else {
            self.shown.insert(tile);
        }
    }
}
