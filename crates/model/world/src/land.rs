/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:10.988097
+ Revised: 	2026/12/27 19:49:10.988097
*/

//! The land as it is now: what grew from the seed, plus every change the players made.

use crate::cell::{CELL, CHUNK, Cell, CellPos, ChunkPos, FULL, Ground, index_in_chunk};
use crate::landform::WATER_LEVEL;
use crate::seed::WorldSeed;
use crate::spade::{Bag, Candidate, REACH, SPADE, Work, share_out};
use crate::strata::Strata;
use glam::{IVec3, Vec2, Vec3};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// The changed cells of one chunk, by their place in it.
pub type ChunkEdits = BTreeMap<usize, Cell>;

/// The whole cells of one chunk.
pub type ChunkCells = Arc<Vec<Cell>>;

/// The land of one world.
#[derive(Clone, Debug)]
pub struct Land {
    seed: WorldSeed,
    strata: Arc<Strata>,
    edits: HashMap<ChunkPos, ChunkEdits>,
    loaded: HashMap<ChunkPos, ChunkCells>,
}

impl Land {
    /// Untouched land.
    #[must_use]
    pub fn new(seed: WorldSeed) -> Self {
        Self {
            seed,
            strata: Arc::new(Strata::new(seed)),
            edits: HashMap::new(),
            loaded: HashMap::new(),
        }
    }

    /// The seed it grew from.
    #[must_use]
    pub const fn seed(&self) -> WorldSeed {
        self.seed
    }

    /// The untouched ground, which background work can share.
    #[must_use]
    pub fn strata(&self) -> Arc<Strata> {
        Arc::clone(&self.strata)
    }

    /// Every change, chunk by chunk.
    pub fn edits(&self) -> impl Iterator<Item = (ChunkPos, &ChunkEdits)> {
        self.edits.iter().map(|(pos, edits)| (*pos, edits))
    }

    /// Puts back a saved change.
    pub fn restore(&mut self, pos: ChunkPos, index: usize, cell: Cell) {
        self.edits.entry(pos).or_default().insert(index, cell);
        self.loaded.remove(&pos);
    }

    /// The changes of one chunk, for background work.
    #[must_use]
    pub fn edits_of(&self, pos: ChunkPos) -> ChunkEdits {
        self.edits.get(&pos).cloned().unwrap_or_default()
    }

    /// The cells of a chunk if they are in memory.
    #[must_use]
    pub fn loaded(&self, pos: ChunkPos) -> Option<ChunkCells> {
        self.loaded.get(&pos).map(Arc::clone)
    }

    /// Keeps a chunk in memory. Changes made while it was being worked out are laid over it.
    pub fn keep(&mut self, pos: ChunkPos, mut cells: ChunkCells) {
        if let Some(edits) = self.edits.get(&pos) {
            lay_over(Arc::make_mut(&mut cells).as_mut_slice(), edits);
        }
        self.loaded.insert(pos, cells);
    }

    /// Drops chunks from memory. Their changes stay.
    pub fn forget_unless(&mut self, wanted: impl Fn(ChunkPos) -> bool) {
        self.loaded.retain(|pos, _| wanted(*pos));
    }

    /// What one cell holds.
    #[must_use]
    pub fn cell(&self, pos: CellPos) -> Cell {
        let chunk = pos.chunk();
        if let Some(cells) = self.loaded.get(&chunk) {
            return cells[pos.index()];
        }
        if let Some(cell) = self.edits.get(&chunk).and_then(|edits| edits.get(&pos.index())) {
            return *cell;
        }
        let point = pos.centre();
        self.strata.cell(&self.strata.column(Vec2::new(point.x, point.z)), point)
    }

    /// How much ground is around a point, from 0 to 1. The surface is where it is a half.
    #[must_use]
    pub fn density(&self, point: Vec3) -> f32 {
        let scaled = point / CELL - 0.5;
        let base = scaled.floor();
        let part = scaled - base;
        let mut sum = 0.0;
        for corner in 0..8 {
            let step = IVec3::new(corner & 1, (corner >> 1) & 1, corner >> 2);
            let near = step.as_vec3();
            let weight = (Vec3::ONE - near) * (Vec3::ONE - part) + near * part;
            let fill = self.cell(CellPos(base.as_ivec3() + step)).fill;
            sum += weight.element_product() * f32::from(fill);
        }
        sum / f32::from(FULL)
    }

    /// The first surface point along a line of sight, if any is within `reach` metres.
    #[must_use]
    pub fn aim(&self, eye: Vec3, direction: Vec3, reach: f32) -> Option<Vec3> {
        const STEP: f32 = 0.12;
        let mut travelled = 0.0;
        while travelled < reach {
            let point = eye + direction * travelled;
            if self.density(point) >= 0.5 {
                return Some(self.sharpen(point - direction * STEP, point));
            }
            travelled += STEP;
        }
        None
    }

    fn sharpen(&self, mut outside: Vec3, mut inside: Vec3) -> Vec3 {
        for _ in 0..6 {
            let middle = outside.midpoint(inside);
            if self.density(middle) >= 0.5 {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        outside.midpoint(inside)
    }

    /// Whether a point is in a river or lake. Caves and pits beside one stay dry.
    #[must_use]
    pub fn is_water(&self, point: Vec3) -> bool {
        point.y < WATER_LEVEL
            && self.strata.landforms.at(Vec2::new(point.x, point.z)).height < WATER_LEVEL
    }

    /// The highest ground below `from`, looking down at most `depth` metres.
    #[must_use]
    pub fn floor_below(&self, from: Vec3, depth: f32) -> Option<f32> {
        self.aim(from, Vec3::NEG_Y, depth).map(|point| point.y)
    }

    /// Takes one earth out of the land into the bag. Returns the chunks to draw again.
    pub fn dig(&mut self, aim: Vec3, bag: &mut Bag) -> HashSet<ChunkPos> {
        let candidates = self.around(aim, |_| true);
        self.take_out(aim, &candidates, bag)
    }

    /// Puts one earth of a kind from the bag into the land. Nothing happens without a whole one,
    /// or without room for it.
    pub fn fill(&mut self, aim: Vec3, ground: Ground, bag: &mut Bag) -> HashSet<ChunkPos> {
        let candidates = self.around(aim, |_| true);
        self.put_in((aim, &candidates), ground, bag)
    }

    /// One stroke towards level ground at `height`: takes what stands above it, and once nothing
    /// does, fills what lies below from the bag.
    pub fn level(&mut self, aim: Vec3, height: f32, bag: &mut Bag) -> HashSet<ChunkPos> {
        let middle = Vec3::new(aim.x, height, aim.z);
        let above = self.around(aim, |centre| centre.y > height);
        let changed = self.take_out(aim, &above, bag);
        if !changed.is_empty() {
            return changed;
        }
        let below = self.around(middle, |centre| centre.y < height);
        let kind = bag.iter().map(|(ground, _)| ground).find(|ground| !ground.is_hard());
        kind.map_or_else(HashSet::new, |ground| self.put_in((middle, &below), ground, bag))
    }

    fn around(&self, aim: Vec3, wanted: impl Fn(Vec3) -> bool) -> Vec<Candidate> {
        let middle = CellPos::at(aim).0;
        let span = -REACH..=REACH;
        span.clone()
            .flat_map(|z| span.clone().map(move |y| (y, z)))
            .flat_map(|(y, z)| span.clone().map(move |x| CellPos(middle + IVec3::new(x, y, z))))
            .filter(|pos| wanted(pos.centre()))
            .map(|pos| Candidate { pos, cell: self.cell(pos) })
            .collect()
    }

    fn take_out(
        &mut self,
        aim: Vec3,
        candidates: &[Candidate],
        bag: &mut Bag,
    ) -> HashSet<ChunkPos> {
        let shares = share_out(Work::Dig, aim, candidates, SPADE);
        let mut changed = HashSet::new();
        for (one, units) in candidates.iter().zip(shares).filter(|(_, units)| *units > 0) {
            bag.add(one.cell.ground, units);
            let fill = one.cell.fill - as_fill(units);
            self.change(one.pos, Cell { fill, ..one.cell }, &mut changed);
        }
        changed
    }

    fn put_in(
        &mut self,
        (aim, candidates): (Vec3, &[Candidate]),
        ground: Ground,
        bag: &mut Bag,
    ) -> HashSet<ChunkPos> {
        let shares = share_out(Work::Fill, aim, candidates, SPADE);
        let mut changed = HashSet::new();
        let units: u32 = shares.iter().sum();
        if units < SPADE || !bag.take(ground, units) {
            return changed;
        }
        for (one, units) in candidates.iter().zip(shares).filter(|(_, units)| *units > 0) {
            let fill = one.cell.fill + as_fill(units);
            let kind = if one.cell.is_solid() { one.cell.ground } else { ground };
            self.change(one.pos, Cell { fill, ground: kind }, &mut changed);
        }
        changed
    }

    fn change(&mut self, pos: CellPos, cell: Cell, changed: &mut HashSet<ChunkPos>) {
        let chunk = pos.chunk();
        self.edits.entry(chunk).or_default().insert(pos.index(), cell);
        if let Some(cells) = self.loaded.get_mut(&chunk) {
            Arc::make_mut(cells)[pos.index()] = cell;
        }
        // A cell on the edge of a chunk also shapes the surface of the chunks beside it.
        for z in -1..=1 {
            for y in -1..=1 {
                changed.extend((-1..=1).map(|x| CellPos(pos.0 + IVec3::new(x, y, z)).chunk()));
            }
        }
    }
}

/// The cells of a chunk with its changes in place.
#[must_use]
pub fn grow_chunk(strata: &Strata, pos: ChunkPos, edits: &ChunkEdits) -> ChunkCells {
    let mut cells = strata.chunk(pos);
    lay_over(&mut cells, edits);
    Arc::new(cells)
}

fn lay_over(cells: &mut [Cell], edits: &ChunkEdits) {
    for (index, cell) in edits {
        if let Some(place) = cells.get_mut(*index) {
            *place = *cell;
        }
    }
}

/// The number of cells in a chunk.
#[must_use]
pub fn cells_in_chunk() -> usize {
    index_in_chunk(IVec3::splat(CHUNK - 1)) + 1
}

fn as_fill(units: u32) -> u8 {
    u8::try_from(units).unwrap_or(FULL)
}
