//! How a player's body moves through the land.
//!
//! This crate knows no keys and no screen: it is told what the player wants to do, and moves the
//! body by one small step of time. What a player carries belongs to the realm.

pub mod body;
pub mod gaze;

pub use body::{Body, Intent, Solid};
pub use gaze::Gaze;
