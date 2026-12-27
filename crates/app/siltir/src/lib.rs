//! Puts the game together: the only place that knows every part of it.

pub mod keeper;
pub mod launch;

pub use launch::{Launch, game};
