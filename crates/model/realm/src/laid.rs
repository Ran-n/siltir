/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:44:13.671748
+ Revised: 	2026/12/28 02:18:29.554410
*/

//! What players put back on the land.
//!
//! It follows the rule of everything small: at most one on each square metre, which is its name.

use crate::belongings::Belongings;
use crate::deed::{News, Outcome, Realm};
use crate::finds::Find;
use crate::wilds::columns_at;
use glam::{IVec2, Vec3};
use siltir_farming::PlotPos;
use siltir_world::{CellPos, Ground, Wild};
use std::collections::BTreeMap;

/// Everything players put down, by the square metre it is on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laid(BTreeMap<(i32, i32), (Find, Vec3)>);

impl Laid {
    /// What was put on a square metre.
    #[must_use]
    pub fn wild(&self, spot: IVec2) -> Option<Wild> {
        let (find, at) = self.0.get(&spot.into())?;
        // The turn has to come out the same on every computer and after every save.
        let turn = (at.x * 7.3 + at.z * 3.1).rem_euclid(std::f32::consts::TAU);
        Some(Wild { kind: find.wild_kind()?, spot, at: *at, size: 1.0, turn })
    }

    /// Everything put down, for drawing.
    pub fn wilds(&self) -> impl Iterator<Item = Wild> + '_ {
        self.0.keys().filter_map(|spot| self.wild(IVec2::from(*spot)))
    }

    /// Puts something down. Only a save may call it, as it checks nothing.
    pub fn restore(&mut self, find: Find, at: Vec3) {
        let pos = PlotPos::at(at);
        self.0.insert((pos.x, pos.z), (find, at));
    }

    /// Takes something up again. The answer is whether there was anything.
    pub(crate) fn lift(&mut self, spot: IVec2) -> bool {
        self.0.remove(&spot.into()).is_some()
    }

    /// Everything put down, for saving.
    pub fn iter(&self) -> impl Iterator<Item = (Find, Vec3)> + '_ {
        self.0.values().copied()
    }
}

impl Realm {
    /// Puts something found back on the ground, close to a point.
    pub(crate) fn lay(&mut self, aim: Vec3, find: Find, own: &mut Belongings) -> Outcome {
        let Some(kind) = find.wild_kind() else { return Outcome::default() };
        let pos = PlotPos::at(aim);
        let spot = IVec2::new(pos.x, pos.z);
        let floor = self.land.floor_below(aim + Vec3::Y * 0.9, 1.5);
        let is_free = self.wild(spot).is_none()
            // It may be out of sight, but it is still somebody's.
            && self.laid.wild(spot).is_none()
            && self.field.plot(pos).is_none()
            && !self.builds.covers(aim + Vec3::Y * 0.1);
        let Some(floor) = floor.filter(|_| is_free) else { return Outcome::default() };
        let under = self.land.cell(CellPos::at(aim.with_y(floor - 0.2)));
        if kind.needs_turf() && under.ground != Ground::Turf {
            return Outcome { news: Some(News::NeedsTurf), ..Outcome::default() };
        }
        if !own.spend(find, 1) {
            return Outcome { news: Some(News::NoneLeft(find)), ..Outcome::default() };
        }
        let at = aim.with_y(floor);
        self.laid.restore(find, at);
        Outcome { news: Some(News::Laid), grown: columns_at(at), ..Outcome::default() }
    }
}
