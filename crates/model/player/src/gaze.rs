/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:08.858958
+ Revised: 	2026/12/27 19:49:08.858958
*/

//! Where a player looks.

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// The furthest anyone can look up or down, just short of straight.
const STEEPEST: f32 = 1.54;

/// A direction of sight, in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gaze {
    /// The turn to the left, seen from above. Zero looks north, towards negative `z`.
    pub yaw: f32,
    /// How far up.
    pub pitch: f32,
}

impl Gaze {
    /// Turns by an amount, staying short of straight up and down.
    pub fn turn(&mut self, yaw: f32, pitch: f32) {
        self.yaw = (self.yaw + yaw).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + pitch).clamp(-STEEPEST, STEEPEST);
    }

    /// The rotation that points a camera this way.
    #[must_use]
    pub fn rotation(self) -> Quat {
        self.heading() * Quat::from_rotation_x(self.pitch)
    }

    /// The same, without looking up or down.
    #[must_use]
    pub fn heading(self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    /// The line of sight.
    #[must_use]
    pub fn direction(self) -> Vec3 {
        self.rotation() * Vec3::NEG_Z
    }
}
