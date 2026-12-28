/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.763134
+ Revised: 	2026/12/28 02:18:29.669291
*/

//! What grows and lies on the land by itself, and how a player gets it.

use crate::belongings::Belongings;
use crate::clock::DAY;
use crate::deed::{Edge, News, Outcome, Realm};
use crate::finds::Find;
use glam::{IVec2, Vec2, Vec3};
use siltir_farming::PlotPos;
use siltir_world::scatter::{Kind, SPACING, Scatter, Thing};
use siltir_world::{CHUNK_METRES, CellPos, ChunkPos, Ground, Land, SPADE, Wild};
use std::collections::HashSet;

/// Days until a plant that was picked is back.
const REGROWTH: f64 = 4.0;

/// How far from the aim, in metres, a spade can take the ground from under something small.
const STIRRED: i32 = 3;

/// The column of chunks a place is in.
#[must_use]
pub fn column_of(place: Vec2) -> IVec2 {
    (place / CHUNK_METRES).floor().as_ivec2()
}

/// The columns whose drawing a thing at a point can be part of. Close to an edge that is two or
/// more, because drawn ground reaches a little over it.
pub(crate) fn columns_at(point: Vec3) -> HashSet<IVec2> {
    let place = Vec2::new(point.x, point.z);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
    corners.iter().map(|(x, z)| column_of(place + Vec2::new(*x, *z) * 0.6)).collect()
}

/// Whether the ground a small thing grew on is still there, and where its top is now.
fn footing(land: &Land, wild: &Wild) -> Option<f32> {
    if land.edits_of(ChunkPos::at(wild.at)).is_empty() {
        return Some(wild.at.y);
    }
    let floor = land.floor_below(wild.at + Vec3::Y * 0.9, 1.5)?;
    let under = land.cell(CellPos::at(wild.at.with_y(floor - 0.2)));
    let lives = !wild.kind.needs_turf() || under.ground == Ground::Turf;
    ((floor - wild.at.y).abs() < 0.45 && lives).then_some(floor)
}

/// Everything that stood around a place before the ground there was changed.
pub struct Rooted {
    wilds: Vec<Wild>,
    things: Vec<Thing>,
}

impl Realm {
    /// The small thing on a square metre, if it has one that nobody took.
    #[must_use]
    pub fn wild(&self, spot: IVec2) -> Option<Wild> {
        let plot = PlotPos { x: spot.x, z: spot.y };
        if self.field.plot(plot).is_some() {
            return None;
        }
        let wild = self.laid.wild(spot).or_else(|| self.grown_wild(spot))?;
        let floor = footing(&self.land, &wild)?;
        // Nothing grows through a floor.
        if self.builds.covers(wild.at.with_y(floor + 0.1)) {
            return None;
        }
        Some(Wild { at: wild.at.with_y(floor), ..wild })
    }

    /// What grew by itself on a square metre and was not taken, whatever was put there since.
    fn grown_wild(&self, spot: IVec2) -> Option<Wild> {
        if self.taken.has_wild(spot) {
            return None;
        }
        Scatter::new(self.land.seed()).wild(&self.land.strata(), spot)
    }

    /// The tree or rock of a square, if it has one that still stands.
    #[must_use]
    pub fn thing(&self, spot: IVec2) -> Option<Thing> {
        let thing = Scatter::new(self.land.seed()).thing(&self.land.strata(), spot)?;
        self.stands(&thing).then_some(thing)
    }

    /// Whether nobody felled a tree or rock, or dug the ground away from under it.
    #[must_use]
    pub fn stands(&self, thing: &Thing) -> bool {
        let untouched = || self.land.edits_of(ChunkPos::at(thing.at)).is_empty();
        !self.taken.has_felled(thing.spot) && (untouched() || thing.stands(&self.land))
    }

    pub(crate) fn gather(&mut self, spot: IVec2, own: &mut Belongings) -> Outcome {
        let Some(wild) = self.wild(spot) else { return Outcome::default() };
        let find = self.pick(&wild, own);
        let grown = columns_at(wild.at);
        Outcome { news: Some(News::Gathered { find, amount: 1 }), grown, ..Outcome::default() }
    }

    fn pick(&mut self, wild: &Wild, own: &mut Belongings) -> Find {
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "136 years")]
        let back = (self.clock.seconds() + REGROWTH * DAY) as u32;
        self.laid.lift(wild.spot);
        // Under something put down, the plant of that place may have grown back meanwhile. It goes
        // too, or a second one would seem to come out of nowhere.
        if let Some(grown) = self.grown_wild(wild.spot) {
            self.taken.take(wild.spot, grown.kind.comes_back().then_some(back));
        }
        let find = Find::from(wild.kind);
        own.keep(find, 1);
        find
    }

    pub(crate) fn strike(&mut self, spot: IVec2, edge: Edge, own: &mut Belongings) -> Outcome {
        let Some(thing) = self.thing(spot) else { return Outcome::default() };
        if thing.kind.is_tree() && edge != Edge::Axe {
            return Outcome { news: Some(News::NeedsAxe), ..Outcome::default() };
        }
        if !self.taken.strike(spot) {
            return Outcome { news: Some(News::Struck), ..Outcome::default() };
        }
        let news = self.bring_down(&thing, own);
        let grown = columns_at(thing.at);
        Outcome { news: Some(news), grown, ..Outcome::default() }
    }

    fn bring_down(&mut self, thing: &Thing, own: &mut Belongings) -> News {
        self.taken.fell(thing.spot);
        self.loose.stir(thing.at);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "small")]
        let amount = |each: f32| (each * thing.size).round().max(1.0) as u32;
        if thing.kind == Kind::Rock {
            own.bag.add(Ground::Stone, amount(6.0) * SPADE);
            return News::Broken { stones: amount(6.0) };
        }
        let wood = amount(if thing.kind == Kind::Pine { 30.0 } else { 20.0 });
        own.keep(Find::Wood, wood);
        own.keep(Find::Stick, 4);
        News::Gathered { find: Find::Wood, amount: wood }
    }

    /// Everything close enough to a point to lose its ground when a spade goes in there.
    pub(crate) fn rooted_at(&self, aim: Vec3) -> Rooted {
        let place = Vec2::new(aim.x, aim.z);
        let around = |middle: IVec2, far: i32| {
            (-far..=far).flat_map(move |x| (-far..=far).map(move |z| middle + IVec2::new(x, z)))
        };
        let metre = place.floor().as_ivec2();
        let wilds = around(metre, STIRRED).filter_map(|spot| self.wild(spot)).collect();
        let square = (place / SPACING).floor().as_ivec2();
        let things = around(square, 1).filter_map(|spot| self.thing(spot)).collect();
        Rooted { wilds, things }
    }

    /// Gives the player what lost its ground, so that no spade ever destroys anything. The answer
    /// is where the land looks different.
    pub(crate) fn save_uprooted(&mut self, before: Rooted, own: &mut Belongings) -> HashSet<IVec2> {
        let mut grown = HashSet::new();
        for wild in before.wilds {
            if self.wild(wild.spot).is_none() {
                self.pick(&wild, own);
                grown.extend(columns_at(wild.at));
            }
        }
        for thing in before.things {
            if !self.stands(&thing) {
                self.bring_down(&thing, own);
                grown.extend(columns_at(thing.at));
            }
        }
        grown
    }
}
