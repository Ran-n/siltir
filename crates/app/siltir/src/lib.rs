/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.221020
+ Revised: 	2026/12/28 02:18:27.647481
*/

//! Puts the game together: the only place that knows every part of it.

pub mod keeper;
pub mod launch;
pub mod updating;
pub mod window;

pub use launch::{Launch, game};
