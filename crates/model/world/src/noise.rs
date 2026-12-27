/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:11.761738
+ Revised: 	2026/12/27 19:49:11.761738
*/

//! Smooth repeatable noise. Saved worlds depend on it, so its output must never change.

use glam::{IVec3, Vec2, Vec3};

/// Smooth noise from -1 to 1 along two axes.
#[must_use]
pub fn plane(stream: u64, at: Vec2) -> f32 {
    let cell = at.floor();
    let inside = at - cell;
    let corner = cell.as_ivec2();
    let pull = |dx: i32, dz: i32| {
        let hash = hash(stream, IVec3::new(corner.x + dx, 0, corner.y + dz));
        let (sin, cos) = (angle(hash)).sin_cos();
        Vec2::new(cos, sin).dot(inside - Vec2::new(to_f32(dx), to_f32(dz)))
    };
    let ease = Vec2::new(fade(inside.x), fade(inside.y));
    let near = lerp(pull(0, 0), pull(1, 0), ease.x);
    let far = lerp(pull(0, 1), pull(1, 1), ease.x);
    (lerp(near, far, ease.y) * 1.45).clamp(-1.0, 1.0)
}

/// Smooth noise from -1 to 1 along three axes.
#[must_use]
pub fn space(stream: u64, at: Vec3) -> f32 {
    let cell = at.floor();
    let inside = at - cell;
    let corner = cell.as_ivec3();
    let pull = |step: IVec3| slope(hash(stream, corner + step), inside - step.as_vec3());
    let ease = Vec3::new(fade(inside.x), fade(inside.y), fade(inside.z));
    let edge = |y: i32, z: i32| lerp(pull(IVec3::new(0, y, z)), pull(IVec3::new(1, y, z)), ease.x);
    let near = lerp(edge(0, 0), edge(1, 0), ease.y);
    let far = lerp(edge(0, 1), edge(1, 1), ease.y);
    lerp(near, far, ease.z).clamp(-1.0, 1.0)
}

/// Layers of [`plane`] noise, each twice as fine and half as strong as the one before.
#[must_use]
pub fn layered(stream: u64, at: Vec2, layers: u32) -> f32 {
    let (mut sum, mut strength, mut total, mut point) = (0.0, 1.0, 0.0, at);
    for layer in 0..layers {
        sum += plane(stream.wrapping_add(u64::from(layer)), point) * strength;
        total += strength;
        strength *= 0.5;
        // The turn hides the grid the noise is built on.
        point = Vec2::new(point.x * 1.6 + point.y * 1.2, point.y * 1.6 - point.x * 1.2);
    }
    sum / total
}

/// Sharp crests from 0 to 1, for mountain chains.
#[must_use]
pub fn crests(stream: u64, at: Vec2, layers: u32) -> f32 {
    let (mut sum, mut strength, mut total, mut point) = (0.0, 1.0, 0.0, at);
    for layer in 0..layers {
        let crest = 1.0 - plane(stream.wrapping_add(u64::from(layer)), point).abs();
        sum += crest * crest * strength;
        total += strength;
        strength *= 0.5;
        point = Vec2::new(point.x * 1.6 + point.y * 1.2, point.y * 1.6 - point.x * 1.2);
    }
    sum / total
}

/// Goes from 0 to 1 between `from` and `to`, easing at both ends.
#[must_use]
pub fn ramp(value: f32, from: f32, to: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The value `t` of the way from `a` to `b`.
#[must_use]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn hash(stream: u64, at: IVec3) -> u32 {
    let seed = (stream ^ (stream >> 32)).to_le_bytes();
    let mut value = u32::from_le_bytes([seed[0], seed[1], seed[2], seed[3]]);
    for axis in [at.x, at.y, at.z] {
        value = (value ^ axis.cast_unsigned()).wrapping_mul(0x85EB_CA6B);
        value = (value ^ (value >> 13)).wrapping_mul(0xC2B2_AE35);
    }
    value ^ (value >> 16)
}

#[expect(clippy::cast_precision_loss, reason = "16 bits fit an f32 exactly")]
fn angle(hash: u32) -> f32 {
    (hash >> 16) as f32 * (std::f32::consts::TAU / 65_536.0)
}

#[expect(clippy::cast_precision_loss, reason = "only ever 0 or 1")]
fn to_f32(step: i32) -> f32 {
    step as f32
}

/// The pull of one of twelve directions towards the edges of a cube.
fn slope(hash: u32, d: Vec3) -> f32 {
    let u = if hash & 8 == 0 { d.x } else { d.y };
    let v = match hash & 12 {
        0 | 4 => d.y,
        12 => d.x,
        _ => d.z,
    };
    let sign = |bit: u32| if hash & bit == 0 { 1.0 } else { -1.0 };
    sign(1) * u + sign(2) * v
}
