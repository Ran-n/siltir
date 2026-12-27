/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:10.849417
+ Revised: 	2026/12/27 19:49:10.849417
*/

//! The hidden grid under the smooth land: what each small cube holds and where it is.

use glam::{IVec3, Vec3};

/// The side of one cell, in metres.
pub const CELL: f32 = 0.5;
/// Cells along each side of a chunk, the piece of land that is loaded and drawn at once.
pub const CHUNK: i32 = 32;
/// The side of a chunk, in metres.
pub const CHUNK_METRES: f32 = 16.0;
/// The fill of a cell with no air in it.
pub const FULL: u8 = 255;

/// What the ground is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Ground {
    /// Soil with grass growing on it. It becomes [`Ground::Soil`] once dug.
    Turf = 0,
    #[default]
    Soil = 1,
    Sand = 2,
    Clay = 3,
    Stone = 4,
    Snow = 5,
    Copper = 6,
    Iron = 7,
    Crystal = 8,
}

impl Ground {
    /// Every kind, in the order of their saved numbers.
    pub const ALL: [Self; 9] = [
        Self::Turf,
        Self::Soil,
        Self::Sand,
        Self::Clay,
        Self::Stone,
        Self::Snow,
        Self::Copper,
        Self::Iron,
        Self::Crystal,
    ];

    /// The kind with this saved number, if there is one.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// The number this kind is saved as.
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// What it becomes in the bag.
    #[must_use]
    pub const fn once_dug(self) -> Self {
        match self {
            Self::Turf => Self::Soil,
            other => other,
        }
    }

    /// Whether it takes longer to dig than loose earth.
    #[must_use]
    pub const fn is_hard(self) -> bool {
        matches!(self, Self::Stone | Self::Copper | Self::Iron | Self::Crystal)
    }

    /// Whether seeds can grow in it.
    #[must_use]
    pub const fn is_fertile(self) -> bool {
        matches!(self, Self::Turf | Self::Soil | Self::Clay)
    }
}

/// One cell: how much ground is in it, from 0 (air) to [`FULL`], and of what kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub fill: u8,
    pub ground: Ground,
}

impl Cell {
    /// Whether at least half of it is ground, which puts it under the drawn surface.
    #[must_use]
    pub const fn is_solid(self) -> bool {
        self.fill >= 128
    }
}

/// The place of a cell, counted in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellPos(pub IVec3);

impl CellPos {
    /// The cell that holds a point.
    #[must_use]
    pub fn at(point: Vec3) -> Self {
        Self((point / CELL).floor().as_ivec3())
    }

    /// The middle of the cell.
    #[must_use]
    pub fn centre(self) -> Vec3 {
        (self.0.as_vec3() + 0.5) * CELL
    }

    /// The chunk it belongs to.
    #[must_use]
    pub fn chunk(self) -> ChunkPos {
        ChunkPos(self.0.div_euclid(IVec3::splat(CHUNK)))
    }

    /// Its place in the list of cells of its chunk.
    #[must_use]
    pub fn index(self) -> usize {
        index_in_chunk(self.0.rem_euclid(IVec3::splat(CHUNK)))
    }
}

/// The place in a chunk's list of the cell at `local`, each axis from 0 up to [`CHUNK`].
#[must_use]
#[expect(clippy::cast_sign_loss, reason = "local coordinates are never negative")]
pub fn index_in_chunk(local: IVec3) -> usize {
    (local.x + (local.y + local.z * CHUNK) * CHUNK) as usize
}

/// The place of a chunk, counted in chunks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkPos(pub IVec3);

impl ChunkPos {
    /// The chunk that holds a point.
    #[must_use]
    pub fn at(point: Vec3) -> Self {
        CellPos::at(point).chunk()
    }

    /// Its lowest corner, in metres.
    #[must_use]
    pub fn corner(self) -> Vec3 {
        self.0.as_vec3() * CHUNK_METRES
    }

    /// Its first cell.
    #[must_use]
    pub fn first_cell(self) -> IVec3 {
        self.0 * CHUNK
    }
}

/// Every place in a cube whose sides all run over `side`, in the order of [`index_in_chunk`].
pub(crate) fn cube(side: std::ops::Range<i32>) -> impl Iterator<Item = IVec3> {
    let (rows, layers) = (side.clone(), side.clone());
    layers
        .flat_map(move |z| rows.clone().map(move |y| (y, z)))
        .flat_map(move |(y, z)| side.clone().map(move |x| IVec3::new(x, y, z)))
}
