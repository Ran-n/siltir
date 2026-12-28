/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.221020
+ Revised: 	2026/12/28 19:51:04.476612
*/

//! Puts the game together: the only place that knows every part of it.

pub mod journal;
pub mod keeper;
pub mod launch;
pub mod pace;
pub mod trouble;
pub mod updating;
pub mod window;

pub use launch::{Launch, game, language_of};
