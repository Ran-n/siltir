//! The endless land of a Siltir world.
//!
//! Everything here follows from a seed and the player's own edits, and knows nothing about the
//! engine that draws it. Lengths are metres, `y` is up and the water level is `y = 0`.

pub mod cell;
pub mod land;
pub mod landform;
pub mod noise;
pub mod scatter;
pub mod seed;
pub mod spade;
pub mod strata;
pub mod surface;
pub mod warmth;

pub use cell::{CELL, CHUNK, CHUNK_METRES, Cell, CellPos, ChunkPos, Ground};
pub use land::Land;
pub use landform::{Landform, Landforms, WATER_LEVEL};
pub use seed::WorldSeed;
pub use spade::{Bag, SPADE};
pub use warmth::Warmth;
