/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.058612
+ Revised: 	2026/12/28 00:20:40.997027
*/

//! The solid parts that pieces are made of, to bump into and to aim at.

use glam::{Quat, Vec3};

/// A box, or a wedge of one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub middle: Vec3,
    /// Half its size each way, before it is turned.
    pub half: Vec3,
    /// Quarter turns to the left.
    pub turn: u8,
    /// Whether only the half under the slope from the front below to the back above is there.
    pub is_wedge: bool,
}

/// The rotation of some quarter turns to the left.
#[must_use]
pub fn quarter(turn: u8) -> Quat {
    Quat::from_rotation_y(f32::from(turn % 4) * std::f32::consts::FRAC_PI_2)
}

impl Part {
    /// How far a point is from the surface, in metres; below zero inside.
    #[must_use]
    pub fn distance(&self, point: Vec3) -> f32 {
        let at = quarter(self.turn).inverse() * (point - self.middle);
        let out = at.abs() - self.half;
        let whole = out.max(Vec3::ZERO).length() + out.max_element().min(0.0);
        if !self.is_wedge {
            return whole;
        }
        // The front is towards +Z, and the slope rises towards the back.
        let slope = Vec3::new(0.0, self.half.z, self.half.y).normalize();
        whole.max(at.dot(slope))
    }

    /// The way out at a point. There is none in the very middle.
    #[must_use]
    pub fn outward(&self, point: Vec3) -> Option<Vec3> {
        const TINY: f32 = 0.002;
        let across =
            |axis: Vec3| self.distance(point + axis * TINY) - self.distance(point - axis * TINY);
        Vec3::new(across(Vec3::X), across(Vec3::Y), across(Vec3::Z)).try_normalize()
    }
}
