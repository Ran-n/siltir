//! Fields and what grows in them.
//!
//! The land knows nothing of fields: a field is a set of tilled plots laid over it, each one
//! metre square. Plants of one kind that stand side by side cross when they ripen, and their
//! seeds carry traits of both.

pub mod crop;
pub mod field;
pub mod seeds;

pub use crop::{Crop, Feeling, Plant, Weather};
pub use field::{Field, Harvest, Plot, PlotPos};
pub use seeds::{Seed, SeedPouch};
