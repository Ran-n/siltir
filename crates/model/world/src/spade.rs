/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:13.725903
+ Revised: 	2026/12/27 23:27:29.377567
*/

//! Digging and filling by exact amounts.
//!
//! One spadeful is always [`SPADE`] units of ground, whatever the shape of the surface. The hole
//! is a smooth bowl: its size is searched for, then the rounding is settled unit by unit, so what
//! leaves the land is exactly what enters the bag.

use crate::cell::{CELL, Cell, CellPos, FULL, Ground};
use glam::Vec3;
use std::collections::BTreeMap;

/// Units of ground in one earth. A full cell holds 255 units, so this is four cells: half a
/// cubic metre.
pub const SPADE: u32 = 4 * FULL as u32;

/// How far from the aimed point a spade can reach, in cells.
pub const REACH: i32 = 4;

/// Ground carried by a player, in exact units.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bag {
    units: BTreeMap<Ground, u32>,
}

impl Bag {
    /// Adds units of one kind.
    pub fn add(&mut self, ground: Ground, units: u32) {
        if units > 0 {
            let held = self.units.entry(ground.once_dug()).or_default();
            *held = held.saturating_add(units);
        }
    }

    /// Takes out units of one kind, if there are that many.
    #[must_use]
    pub fn take(&mut self, ground: Ground, units: u32) -> bool {
        let held = self.units(ground);
        if held < units {
            return false;
        }
        if held == units {
            self.units.remove(&ground.once_dug());
        } else {
            self.units.insert(ground.once_dug(), held - units);
        }
        true
    }

    /// The units held of one kind.
    #[must_use]
    pub fn units(&self, ground: Ground) -> u32 {
        self.units.get(&ground.once_dug()).copied().unwrap_or(0)
    }

    /// How many whole earths of one kind can be put down.
    #[must_use]
    pub fn earths(&self, ground: Ground) -> u32 {
        self.units(ground) / SPADE
    }

    /// Every kind held, with its units.
    pub fn iter(&self) -> impl Iterator<Item = (Ground, u32)> + '_ {
        self.units.iter().filter(|(_, units)| **units > 0).map(|(ground, units)| (*ground, *units))
    }
}

/// A cell a spade could change.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub pos: CellPos,
    pub cell: Cell,
}

impl Candidate {
    fn distance(&self, aim: Vec3) -> f32 {
        self.pos.centre().distance(aim) / CELL
    }
}

/// Which way ground moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    /// Out of the land.
    Dig,
    /// Into the land.
    Fill,
}

impl Work {
    fn room(self, cell: Cell) -> u32 {
        match self {
            Self::Dig => u32::from(cell.fill),
            Self::Fill => u32::from(FULL - cell.fill),
        }
    }
}

/// How many units each candidate gives or takes, adding up to `units`, or to all there is room
/// for when that is less. The list matches `candidates`.
#[must_use]
pub fn share_out(work: Work, aim: Vec3, candidates: &[Candidate], units: u32) -> Vec<u32> {
    let rooms: Vec<u32> = candidates.iter().map(|one| work.room(one.cell)).collect();
    let distances: Vec<f32> = candidates.iter().map(|one| one.distance(aim)).collect();
    let wanted = units.min(rooms.iter().sum());
    let radius = bowl_radius(&rooms, &distances, wanted);
    let mut shares = bowl(&rooms, &distances, radius);
    settle_rounding(&mut shares, &rooms, &distances, wanted);
    shares
}

/// The largest bowl that holds no more than `wanted` units.
fn bowl_radius(rooms: &[u32], distances: &[f32], wanted: u32) -> f32 {
    let (mut low, mut high) = (0.0_f32, 16.0_f32);
    for _ in 0..24 {
        let middle = f32::midpoint(low, high);
        if bowl(rooms, distances, middle).iter().sum::<u32>() > wanted {
            high = middle;
        } else {
            low = middle;
        }
    }
    low
}

/// The units inside a bowl whose edge fades over one cell.
fn bowl(rooms: &[u32], distances: &[f32], radius: f32) -> Vec<u32> {
    let inside = |distance: f32| (radius - distance + 0.5).clamp(0.0, 1.0);
    rooms.iter().zip(distances).map(|(room, distance)| part(*room, inside(*distance))).collect()
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a part of at most 255 units"
)]
fn part(room: u32, share: f32) -> u32 {
    ((room as f32 * share) as u32).min(room)
}

fn settle_rounding(shares: &mut [u32], rooms: &[u32], distances: &[f32], wanted: u32) {
    let mut missing = wanted.saturating_sub(shares.iter().sum());
    let mut nearest: Vec<usize> = (0..rooms.len()).collect();
    nearest.sort_by(|a, b| distances[*a].total_cmp(&distances[*b]));
    for index in nearest {
        let more = missing.min(rooms[index] - shares[index]);
        shares[index] += more;
        missing -= more;
    }
}
