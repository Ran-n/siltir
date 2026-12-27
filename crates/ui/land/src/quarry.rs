/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.132825
+ Revised: 	2026/12/27 19:49:18.132825
*/

//! Brings real ground into memory in the background, column by column.

use crate::palette::Climate;
use crate::piece::{Surroundings, climate, neighbours};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use siltir_world::land::{ChunkCells, grow_chunk};
use siltir_world::surface::Surface;
use siltir_world::{CHUNK_METRES, ChunkPos, Land, Landforms};
use std::collections::HashSet;

/// Chunks worked on at once. More would only fill memory, as there are fewer processor cores.
const GROWING: usize = 48;
const DRAWING: usize = 24;

/// One 16 metre square of real ground.
#[derive(Debug)]
pub struct Column {
    pub entity: Entity,
    pub climate: Climate,
    /// The rows of chunks its surface runs through.
    surface: std::ops::RangeInclusive<i32>,
    /// Those rows and any others wanted since, such as caves.
    rows: std::ops::RangeInclusive<i32>,
    /// What was drawn so far. A chunk without anything to see has no entity.
    pub drawn: HashMap<i32, Option<Entity>>,
}

impl Column {
    /// Plans the column at a place.
    #[must_use]
    pub fn plan(land: &Land, at: IVec2, entity: Entity) -> Self {
        let landforms = &land.strata().landforms;
        let mut rows = rows(landforms, at);
        for (pos, _) in land.edits().filter(|(pos, _)| (pos.0.x, pos.0.z) == (at.x, at.y)) {
            rows = *rows.start().min(&pos.0.y)..=*rows.end().max(&pos.0.y);
        }
        let climate = climate(landforms, at);
        Self { entity, climate, surface: rows.clone(), rows, drawn: HashMap::default() }
    }

    /// Whether its whole surface can be seen.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.surface.clone().all(|row| self.drawn.contains_key(&row))
    }

    /// Makes sure a row is drawn too, because the player is near it or changed it.
    pub fn include(&mut self, row: i32) {
        self.rows = *self.rows.start().min(&row)..=*self.rows.end().max(&row);
    }

    /// The same for a row next to those drawn already. Rows further off stay out, as everything
    /// in between would have to be drawn as well.
    pub fn include_if_near(&mut self, row: i32) {
        if (self.rows.start() - 2..=self.rows.end() + 1).contains(&row) {
            self.include(row);
        }
    }

    fn missing(&self, at: IVec2) -> impl Iterator<Item = ChunkPos> + '_ {
        self.rows
            .clone()
            .filter(|row| !self.drawn.contains_key(row))
            .map(move |row| ChunkPos(IVec3::new(at.x, row, at.y)))
    }
}

/// The rows of chunks that hold the untouched surface of a column.
fn rows(landforms: &Landforms, at: IVec2) -> std::ops::RangeInclusive<i32> {
    let corner = at.as_vec2() * CHUNK_METRES;
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for step in 0_u8..49 {
        let place = Vec2::new(f32::from(step % 7), f32::from(step / 7)) * (CHUNK_METRES / 6.0);
        let height = landforms.at(corner + place).height;
        (low, high) = (low.min(height), high.max(height));
    }
    let row = |height: f32| ChunkPos::at(Vec3::Y * height).0.y;
    row(low - 1.5)..=row(high + 1.5)
}

/// The work going on in the background.
#[derive(Default)]
pub struct Quarry {
    growing: HashMap<ChunkPos, Task<ChunkCells>>,
    drawing: HashMap<ChunkPos, Task<Surface>>,
    /// Chunks that changed while they were being drawn.
    outdated: HashSet<ChunkPos>,
}

fn in_background<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Task<T> {
    AsyncComputeTaskPool::get().spawn(async move { work() })
}

impl Quarry {
    /// Starts work on whatever the columns miss, in the order given.
    pub fn dig<'a>(&mut self, land: &Land, columns: impl Iterator<Item = (IVec2, &'a Column)>) {
        for pos in columns.flat_map(|(at, column)| column.missing(at)) {
            if self.growing.len() >= GROWING || self.drawing.len() >= DRAWING {
                return;
            }
            if self.drawing.contains_key(&pos) {
                continue;
            }
            if let Some(around) = Surroundings::gather(land, pos) {
                self.drawing.insert(pos, in_background(move || around.surface()));
            } else {
                self.grow_around(land, pos);
            }
        }
    }

    fn grow_around(&mut self, land: &Land, pos: ChunkPos) {
        for near in neighbours(pos).filter(|near| land.loaded(*near).is_none()) {
            self.growing.entry(near).or_insert_with(|| {
                let (strata, edits) = (land.strata(), land.edits_of(near));
                in_background(move || grow_chunk(&strata, near, &edits))
            });
        }
    }

    /// Notes that a chunk changed, so that a drawing of it under way is thrown away.
    pub fn outdate(&mut self, pos: ChunkPos) {
        if self.drawing.contains_key(&pos) {
            self.outdated.insert(pos);
        }
    }

    /// Puts finished chunks into the land and hands out finished surfaces.
    pub fn collect(&mut self, land: &mut Land) -> Vec<(ChunkPos, Surface)> {
        self.growing
            .retain(|pos, task| check_ready(task).map(|cells| land.keep(*pos, cells)).is_none());
        let mut surfaces = Vec::new();
        self.drawing.retain(|pos, task| {
            check_ready(task).map(|surface| surfaces.push((*pos, surface))).is_none()
        });
        surfaces.retain(|(pos, _)| !self.outdated.remove(pos));
        surfaces
    }
}
