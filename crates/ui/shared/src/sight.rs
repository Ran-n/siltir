/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:40:44.415937
+ Revised: 	2026/12/28 19:51:12.811433
*/

//! How wide the player sees, as in Minecraft's settings.

use bevy::prelude::*;

/// The field of view from top to bottom, in degrees.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldOfView(u8);

impl FieldOfView {
    pub const NARROWEST: Self = Self(30);
    pub const WIDEST: Self = Self(110);

    /// The nearest one that can be had.
    #[must_use]
    pub fn of_degrees(degrees: u8) -> Self {
        Self(degrees.clamp(Self::NARROWEST.0, Self::WIDEST.0))
    }

    #[must_use]
    pub const fn degrees(self) -> u8 {
        self.0
    }

    #[must_use]
    pub fn radians(self) -> f32 {
        f32::from(self.0).to_radians()
    }
}

impl Default for FieldOfView {
    /// What Minecraft calls normal.
    fn default() -> Self {
        Self(70)
    }
}
