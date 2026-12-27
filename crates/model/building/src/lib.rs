/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:49.869762
+ Revised: 	2026/12/27 22:49:20.327708
*/

//! What players build: pieces on a grid of whole metres, and half metres upwards.
//!
//! The land is smooth, but pieces keep to the grid, so that they always fit together and machines
//! made of them work the same everywhere.

pub mod builds;
pub mod part;
pub mod piece;

pub use builds::{Builds, Built, Face, Hit, Place};
pub use part::Part;
pub use piece::{Form, Matter, Piece};
