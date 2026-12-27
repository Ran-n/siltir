/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.498708
+ Revised: 	2026/12/27 19:49:23.498708
*/

//! Repeatable luck, for looks that must come out the same every time.

use siltir_world::seed::mix;

/// Numbers that look random and are the same for the same start.
#[derive(Clone, Copy, Debug)]
pub struct Dice(u64);

impl Dice {
    /// Dice that always fall the same way for one `start`.
    #[must_use]
    pub const fn new(start: u64) -> Self {
        Self(start)
    }

    /// A number from 0 up to 1.
    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let bits = u16::try_from(mix(self.0) >> 48).unwrap_or(0);
        f32::from(bits) / 65_536.0
    }

    /// A number between two others.
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }

    /// A number up to `reach` away from zero, on either side.
    pub fn around(&mut self, reach: f32) -> f32 {
        self.between(-reach, reach)
    }

    /// A direction in radians.
    pub fn turn(&mut self) -> f32 {
        self.between(0.0, std::f32::consts::TAU)
    }
}
