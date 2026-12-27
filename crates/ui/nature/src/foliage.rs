/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.551464
+ Revised: 	2026/12/27 19:49:18.551464
*/

//! Pictures of leaves and needles, drawn in code and laid on the cards that trees are made of.

pub mod cartoon;
pub mod realistic;

use bevy::prelude::*;

/// Dots along each side of a picture.
const SIZE: u16 = 512;

fn grey(light: f32) -> Color {
    Color::srgb(light, light, light)
}
