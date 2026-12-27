/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.294789
+ Revised: 	2026/12/27 19:49:09.294789
*/

//! The time of day.

use serde::{Deserialize, Serialize};

/// Real seconds in one day of the game.
pub const DAY: f64 = 1200.0;

/// How long a world has been lived in.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    seconds: f64,
}

impl Default for Clock {
    /// A world begins early on its first morning.
    fn default() -> Self {
        Self { seconds: DAY * 0.32 }
    }
}

impl Clock {
    /// Lets time pass.
    pub fn pass(&mut self, seconds: f32) {
        self.seconds += f64::from(seconds);
    }

    /// Every second since the first midnight.
    #[must_use]
    pub const fn seconds(self) -> f64 {
        self.seconds
    }

    /// The day, counted from 1.
    #[must_use]
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "never negative")]
    pub fn day(self) -> u32 {
        (self.seconds / DAY) as u32 + 1
    }

    /// The part of the day that has gone, from 0 at midnight through a half at noon.
    #[must_use]
    #[expect(clippy::cast_possible_truncation, reason = "a part of one needs little precision")]
    pub fn part_of_day(self) -> f32 {
        (self.seconds / DAY).fract() as f32
    }

    /// The hour and minute a clock would show.
    #[must_use]
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "below 1440")]
    pub fn hour_and_minute(self) -> (u32, u32) {
        let minutes = (self.part_of_day() * 1440.0) as u32;
        (minutes / 60, minutes % 60)
    }
}
