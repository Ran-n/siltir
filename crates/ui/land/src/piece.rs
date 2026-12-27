/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.024582
+ Revised: 	2026/12/27 19:49:18.024582
*/

//! One chunk of real ground, turned into something to draw.

use crate::palette::{Climate, tone};
use bevy::prelude::*;
use siltir_ui_shared::Look;
use siltir_ui_shared::shape::{Corner, Shape};
use siltir_world::land::ChunkCells;
use siltir_world::surface::{Block, Surface, draw_surface};
use siltir_world::{CHUNK, CHUNK_METRES, CellPos, ChunkPos, Land, Landforms};
use std::sync::Arc;

/// Marks a drawn chunk, and keeps its surface for whatever grows on it.
#[derive(Component, Clone, Debug)]
pub struct Piece {
    pub pos: ChunkPos,
    pub surface: Arc<Surface>,
    pub climate: Climate,
}

/// A chunk and the 26 around it: all that is needed to draw it.
#[derive(Clone, Debug)]
pub struct Surroundings {
    pos: ChunkPos,
    cells: Vec<ChunkCells>,
}

/// The chunks that shape the surface of one, itself included.
pub fn neighbours(pos: ChunkPos) -> impl Iterator<Item = ChunkPos> {
    (0..27).map(move |index| {
        ChunkPos(pos.0 + IVec3::new(index % 3, index / 3 % 3, index / 9) - IVec3::ONE)
    })
}

impl Surroundings {
    /// Gathers them, if all are in memory.
    #[must_use]
    pub fn gather(land: &Land, pos: ChunkPos) -> Option<Self> {
        let cells = neighbours(pos).map(|near| land.loaded(near)).collect::<Option<Vec<_>>>()?;
        Some(Self { pos, cells })
    }

    /// The surface that runs through the middle chunk.
    #[must_use]
    pub fn surface(&self) -> Surface {
        draw_surface(&Block::read(|local| {
            let step = local.div_euclid(IVec3::splat(CHUNK)) + 1;
            let near = usize::try_from(step.x + (step.y + step.z * 3) * 3).unwrap_or(0);
            self.cells[near][CellPos(local).index()]
        }))
    }

    /// The chunk in the middle.
    #[must_use]
    pub const fn pos(&self) -> ChunkPos {
        self.pos
    }
}

/// How green the corners of a chunk are.
#[must_use]
pub fn climate(landforms: &Landforms, column: IVec2) -> Climate {
    let corner = column.as_vec2() * CHUNK_METRES;
    let at = |x: f32, z: f32| landforms.at(corner + Vec2::new(x, z) * CHUNK_METRES).moisture;
    Climate { corners: [at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0), at(1.0, 1.0)] }
}

/// The mesh of a surface, if there is anything to see.
#[must_use]
pub fn mesh(surface: &Surface, climate: &Climate, look: Look) -> Option<Mesh> {
    if surface.indices.is_empty() {
        return None;
    }
    let mut shape = Shape::default();
    let points = surface.positions.iter().zip(&surface.normals).zip(&surface.grounds);
    for ((at, normal), ground) in points {
        let tone = tone(look, *ground, climate.at(Vec2::new(at.x, at.z) / CHUNK_METRES));
        let uv = Vec2::new(tone.grass, tone.rock);
        shape.corner(Corner { at: *at, normal: *normal, uv, colour: tone.colour });
    }
    for triangle in surface.indices.as_chunks::<3>().0 {
        shape.triangle(*triangle);
    }
    Some(shape.mesh())
}
