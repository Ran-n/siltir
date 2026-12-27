//! The farmer's body, sculpted in code.
//!
//! Heights are metres from the soles, and the face looks towards negative `z`. Legs and arms hang
//! from their own joint, so that they can swing.

use bevy::prelude::*;
use siltir_ui_shared::sculpt::{Lump, Sculpture};
use siltir_ui_shared::shape::{Shape, Stuff};
use siltir_ui_shared::paint;

type Look = (Vec3, Stuff);

fn skin() -> Look {
    (paint(0x00D2_9A76), Stuff::Skin)
}

fn shirt() -> Look {
    (paint(0x00A4_3A2C), Stuff::Cloth)
}

fn trousers() -> Look {
    (paint(0x004A_5A78), Stuff::Cloth)
}

fn boots() -> Look {
    (paint(0x0064_4228), Stuff::Leather)
}

fn hair() -> Look {
    (paint(0x004E_3424), Stuff::Hair)
}

fn canvas() -> Look {
    (paint(0x008A_8050), Stuff::Cloth)
}

fn strap() -> Look {
    (paint(0x0070_4A2C), Stuff::Leather)
}

const fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Everything that does not swing: trunk, head, hat and pack.
#[must_use]
pub fn torso() -> Shape {
    let mut shape = Shape::default();
    trunk().carve(&mut shape, 0.009);
    head().carve(&mut shape, 0.0055);
    face(&mut shape);
    hat(&mut shape);
    pack().carve(&mut shape, 0.009);
    pack_fittings(&mut shape);
    belt(&mut shape);
    shape
}

fn trunk() -> Sculpture {
    let (red, blue) = (shirt(), trousers());
    let lumps = vec![
        Lump::limb([at(0.0, 1.29, 0.0), at(0.0, 1.13, -0.005)], [0.135, 0.12], red)
            .stretched(1.28, 1.0, 0.86),
        Lump::limb([at(-0.15, 1.375, 0.012), at(0.15, 1.375, 0.012)], [0.066, 0.066], red)
            .melting(0.08),
        Lump::limb([at(0.0, 1.10, 0.0), at(0.0, 1.015, 0.0)], [0.118, 0.13], red)
            .stretched(1.24, 1.0, 0.92)
            .melting(0.05),
        Lump::limb([at(0.0, 1.40, 0.012), at(0.0, 1.44, 0.006)], [0.082, 0.066], red).melting(0.05),
        Lump::limb([at(-0.075, 0.965, 0.0), at(0.075, 0.965, 0.0)], [0.108, 0.108], blue)
            .stretched(1.0, 0.95, 1.08)
            .melting(0.012),
        Lump::limb([at(-0.062, 0.93, 0.035), at(0.062, 0.93, 0.035)], [0.092, 0.092], blue),
    ];
    Sculpture { lumps, folds: 0.0045 }
}

fn head() -> Sculpture {
    let (skin, hair) = (skin(), hair());
    let rosy = (skin.0 * Vec3::new(1.08, 0.86, 0.84), Stuff::Skin);
    let mut lumps = vec![
        Lump::limb([at(0.0, 1.39, 0.008), at(0.0, 1.54, 0.002)], [0.056, 0.05], skin),
        Lump::ball(at(0.0, 1.632, 0.004), 0.098, skin).stretched(0.92, 1.12, 1.04),
        Lump::limb([at(0.0, 1.565, -0.03), at(0.0, 1.548, -0.052)], [0.062, 0.034], skin)
            .melting(0.05),
        Lump::limb([at(0.0, 1.632, -0.095), at(0.0, 1.602, -0.119)], [0.011, 0.0155], skin)
            .melting(0.016),
        Lump::limb([at(-0.05, 1.658, -0.082), at(0.05, 1.658, -0.082)], [0.017, 0.017], skin)
            .melting(0.022),
        Lump::limb([at(-0.017, 1.5675, -0.092), at(0.017, 1.5675, -0.092)], [0.0075, 0.0075], rosy)
            .melting(0.010),
        Lump::ball(at(0.0, 1.655, 0.03), 0.105, hair).stretched(0.99, 1.08, 1.0).melting(0.006),
        Lump::limb([at(0.0, 1.60, 0.062), at(0.0, 1.50, 0.062)], [0.078, 0.045], hair),
    ];
    for side in [-1.0, 1.0] {
        let place = |x: f32, y: f32, z: f32| at(x * side, y, z);
        lumps.extend([
            Lump::ball(place(0.046, 1.598, -0.066), 0.032, rosy).melting(0.045),
            Lump::ball(place(0.013, 1.600, -0.110), 0.0085, skin).melting(0.012),
            Lump::limb([place(0.094, 1.632, 0.004), place(0.092, 1.600, -0.002)], [0.022, 0.014], rosy)
                .stretched(0.5, 1.0, 0.9)
                .melting(0.012),
            // Hair in front of the ears.
            Lump::limb([place(0.088, 1.69, -0.025), place(0.092, 1.60, 0.028)], [0.022, 0.018], hair)
                .melting(0.03),
        ]);
    }
    Sculpture { lumps, folds: 0.0 }
}

/// Eyes, brows and collar buttons: too small to sculpt.
fn face(shape: &mut Shape) {
    for side in [-0.036, 0.036] {
        let eye = at(side, 1.6335, -0.0865);
        shape.stuff = Stuff::Plain;
        shape.ball(eye, Vec3::splat(0.0145), 14, |way| {
            // The iris is where the eye looks forward, with the pupil inside it.
            match way.z {
                z if z < -0.965 => Vec3::splat(0.004),
                z if z < -0.80 => paint(0x0056_7A4A),
                _ => paint(0x00F0_ECE4),
            }
        });
        shape.stuff = Stuff::Skin;
        shape.ball(eye + at(0.0, 0.0075, 0.001), at(0.0175, 0.0085, 0.0155), 10, |_| skin().0 * 0.9);
        shape.stuff = Stuff::Hair;
        let brow = [
            at(side - side.signum() * 0.017, 1.6605, -0.1005),
            at(side, 1.6655, -0.1005),
            at(side + side.signum() * 0.019, 1.6605, -0.0915),
        ];
        shape.cord(&brow, 0.0042, hair().0);
    }
    shape.stuff = Stuff::Cloth;
    let collar = shirt().0 * 1.12;
    for side in [-1.0, 1.0] {
        let flap = [
            at(0.0, 1.462, 0.062),
            at(0.058 * side, 1.458, 0.028),
            at(0.06 * side, 1.442, -0.028),
            at(0.03 * side, 1.405, -0.075),
        ];
        shape.cord(&flap, 0.0125, collar);
    }
    shape.stuff = Stuff::Plain;
    for (height, depth) in [(1.34, -0.109), (1.27, -0.1165), (1.20, -0.112), (1.13, -0.106)] {
        shape.ball(at(0.0, height, depth), at(0.0075, 0.0075, 0.004), 7, |_| paint(0x00E4_D8BC));
    }
}

fn hat(shape: &mut Shape) {
    let mut hat = Shape::of(Stuff::Straw);
    let straw = paint(0x00DC_BC70);
    let wave = |turn: f32, away: f32| {
        // A soft brim that droops in front and behind, and turns up at the sides.
        let rim = ((away - 0.12) / 0.17).clamp(0.0, 1.0);
        Vec3::Y * rim * rim * ((turn * 2.0).cos() * 0.022 + (turn * 5.0).sin() * 0.004)
    };
    let top = [(0.0, 0.118), (0.03, 0.12), (0.062, 0.126), (0.088, 0.118), (0.106, 0.095)];
    let side = [(0.113, 0.06), (0.118, 0.02), (0.124, 0.006), (0.15, 0.0), (0.2, -0.004)];
    let brim = [(0.25, -0.004), (0.285, 0.0), (0.293, 0.002), (0.293, -0.005), (0.25, -0.011)];
    let under = [(0.2, -0.011), (0.12, -0.006), (0.1, 0.01)];
    let profile = top.iter().chain(&side).chain(&brim).chain(&under);
    let profile: Vec<Vec2> = profile.map(|(away, height)| Vec2::new(*away, *height)).collect();
    hat.turned(&profile, straw, wave);
    hat.stuff = Stuff::Cloth;
    let band = [(0.1165, 0.048), (0.121, 0.044), (0.1235, 0.016), (0.121, 0.010)];
    let band = band.map(|(away, height)| Vec2::new(away, height));
    hat.turned(&band, paint(0x0084_3C2C), |_, _| Vec3::ZERO);
    let tilt = Quat::from_euler(EulerRot::XYZ, 0.10, 0.4, 0.03);
    shape.add(&hat, &Transform::from_xyz(0.0, 1.692, 0.016).with_rotation(tilt));
}

fn belt(shape: &mut Shape) {
    shape.stuff = Stuff::Leather;
    let around = |turn: f32| at(turn.cos() * 0.172, 1.003, turn.sin() * 0.1285);
    let steps = (0_u8..=48).map(|step| around(f32::from(step) / 48.0 * std::f32::consts::TAU));
    let line: Vec<Vec3> = steps.collect();
    for lift in [-0.013, 0.0, 0.013] {
        let line: Vec<Vec3> = line.iter().map(|point| *point + Vec3::Y * lift).collect();
        shape.cord(&line, 0.0095, strap().0);
    }
    shape.stuff = Stuff::Metal;
    let (x, y, z) = (0.024, 0.02, -0.142);
    let frame = [(-x, -y), (x, -y), (x, y), (-x, y), (-x, -y)].map(|(x, y)| at(x, 1.003 + y, z));
    shape.cord(&frame, 0.0042, paint(0x00C8_A860));
}

fn pack() -> Sculpture {
    let cloth = canvas();
    let dark = (cloth.0 * 0.82, Stuff::Cloth);
    let roll = (paint(0x006A_9E98), Stuff::Cloth);
    let mut lumps = vec![
        Lump::limb([at(-0.06, 1.08, 0.205), at(0.06, 1.08, 0.205)], [0.082, 0.082], cloth)
            .stretched(1.1, 1.0, 0.9)
            .melting(0.05),
        Lump::limb([at(-0.055, 1.27, 0.195), at(0.055, 1.27, 0.195)], [0.078, 0.078], cloth)
            .stretched(1.1, 1.0, 0.9)
            .melting(0.09),
        // The flap and the pocket.
        Lump::limb([at(-0.07, 1.315, 0.215), at(0.07, 1.315, 0.215)], [0.06, 0.06], dark)
            .stretched(1.1, 0.85, 1.05)
            .melting(0.006),
        Lump::limb([at(-0.045, 1.085, 0.275), at(0.045, 1.085, 0.275)], [0.045, 0.045], dark)
            .stretched(1.0, 1.05, 0.7)
            .melting(0.008),
    ];
    lumps.push(
        Lump::limb([at(-0.165, 1.425, 0.175), at(0.165, 1.425, 0.175)], [0.056, 0.056], roll)
            .melting(0.004),
    );
    Sculpture { lumps, folds: 0.005 }
}

fn pack_fittings(shape: &mut Shape) {
    let leather = strap().0;
    shape.stuff = Stuff::Leather;
    for side in [-1.0, 1.0] {
        // Straps over the shoulders and under the arms.
        let over = [
            at(0.085 * side, 1.36, 0.14),
            at(0.095 * side, 1.425, 0.075),
            at(0.105 * side, 1.445, 0.01),
            at(0.107 * side, 1.40, -0.058),
            at(0.108 * side, 1.30, -0.104),
            at(0.118 * side, 1.20, -0.092),
            at(0.155 * side, 1.12, -0.02),
            at(0.13 * side, 1.08, 0.12),
        ];
        for aside in [-0.011, 0.0, 0.011] {
            let line = over.map(|point| point + Vec3::X * aside);
            shape.cord(&line, 0.0085, leather);
        }
        // Belts that hold the roll and close the flap.
        let around = |turn: f32| at(0.1 * side, 1.425 + turn.sin() * 0.059, 0.175 + turn.cos() * 0.059);
        let ring = (0_u8..=20).map(|step| around(f32::from(step) / 20.0 * std::f32::consts::TAU));
        shape.cord(&ring.collect::<Vec<_>>(), 0.0065, leather);
        let close = [at(0.05 * side, 1.31, 0.283), at(0.05 * side, 1.24, 0.279), at(0.05 * side, 1.19, 0.276)];
        shape.cord(&close, 0.0075, leather);
        shape.stuff = Stuff::Metal;
        shape.ball(close[1], at(0.012, 0.014, 0.008), 8, |_| paint(0x00C8_A860));
        shape.stuff = Stuff::Cloth;
        // The end of the roll shows its layers.
        for ring in 1_u8..5 {
            let away = f32::from(ring) * 0.0115;
            let turn = |step: u8| f32::from(step) / 18.0 * std::f32::consts::TAU;
            let round = |step: u8| {
                at(0.218 * side, 1.425 + turn(step).sin() * away, 0.175 + turn(step).cos() * away)
            };
            let round: Vec<Vec3> = (0..=18).map(round).collect();
            shape.cord(&round, 0.0042, paint(0x0054_807A));
        }
        shape.stuff = Stuff::Leather;
    }
}

/// A leg, hanging from the hip.
#[must_use]
pub fn leg() -> Shape {
    let mut shape = Shape::default();
    let blue = trousers();
    let lumps = vec![
        Lump::limb([at(0.0, 0.0, 0.0), at(0.0, -0.40, -0.014)], [0.094, 0.068], blue),
        Lump::limb([at(0.0, -0.40, -0.014), at(0.0, -0.60, 0.008)], [0.068, 0.076], blue)
            .melting(0.05),
    ];
    Sculpture { lumps, folds: 0.007 }.carve(&mut shape, 0.009);
    boot().carve(&mut shape, 0.0075);
    laces(&mut shape);
    shape
}

fn boot() -> Sculpture {
    let leather = boots();
    let pale = (leather.0 * 1.35, Stuff::Leather);
    let sole = (paint(0x0030_2620), Stuff::Leather);
    let lumps = vec![
        Lump::limb([at(0.0, -0.61, 0.006), at(0.0, -0.80, 0.012)], [0.07, 0.054], leather),
        Lump::limb([at(0.0, -0.835, 0.012), at(0.0, -0.846, -0.115)], [0.05, 0.043], leather)
            .stretched(1.0, 0.92, 1.0)
            .melting(0.05),
        Lump::ball(at(0.0, -0.845, -0.13), 0.045, leather).stretched(1.08, 0.85, 1.0),
        Lump::ball(at(0.0, -0.61, 0.006), 0.076, pale).stretched(1.0, 0.26, 1.0).melting(0.004),
        Lump::limb([at(0.0, -0.886, 0.02), at(0.0, -0.886, -0.13)], [0.053, 0.056], sole)
            .stretched(1.0, 0.24, 1.0)
            .melting(0.003),
        Lump::ball(at(0.0, -0.882, 0.022), 0.05, sole).stretched(1.0, 0.36, 1.0).melting(0.003),
    ];
    Sculpture { lumps, folds: 0.0 }
}

fn laces(shape: &mut Shape) {
    shape.stuff = Stuff::Cloth;
    let lace = paint(0x00D0_C098);
    for step in 0_u8..6 {
        let part = f32::from(step) / 5.0;
        let middle = at(0.0, -0.68, -0.062).lerp(at(0.0, -0.80, -0.082), part);
        let slant = if step % 2 == 0 { 0.007 } else { -0.007 };
        let line = [middle + at(-0.024, slant, 0.012), middle, middle + at(0.024, -slant, 0.012)];
        shape.cord(&line, 0.0032, lace);
    }
    for side in [-1.0, 1.0] {
        let bow = [
            at(0.0, -0.665, -0.066),
            at(0.026 * side, -0.655, -0.074),
            at(0.03 * side, -0.68, -0.076),
            at(0.0, -0.668, -0.068),
        ];
        shape.cord(&bow, 0.003, lace);
    }
}

/// A right arm, hanging from the shoulder. The left one is its mirror image.
#[must_use]
pub fn arm() -> Shape {
    let mut shape = Shape::default();
    let red = shirt();
    let (elbow, wrist) = (at(0.022, -0.275, 0.012), at(0.016, -0.505, -0.075));
    let cuff = elbow.lerp(wrist, 0.30);
    let sleeve = vec![
        Lump::limb([at(-0.012, 0.0, 0.0), elbow], [0.066, 0.051], red),
        Lump::limb([elbow, cuff], [0.051, 0.052], red).melting(0.04),
    ];
    Sculpture { lumps: sleeve, folds: 0.006 }.carve(&mut shape, 0.0085);
    // The sleeve is rolled up over the elbow.
    shape.stuff = Stuff::Cloth;
    for (part, thick) in [(0.27, 0.0135), (0.335, 0.0125)] {
        let roll = elbow.lerp(wrist, part);
        cuff_ring(&mut shape, (roll, wrist - elbow), (0.045, thick), red.0 * 1.15);
    }
    forearm_and_hand(elbow, wrist).carve(&mut shape, 0.0045);
    shape
}

fn cuff_ring(shape: &mut Shape, (middle, along): (Vec3, Vec3), size: (f32, f32), colour: Vec3) {
    let along = along.normalize();
    let side = along.any_orthonormal_vector();
    let turn = |step: u8| f32::from(step) / 22.0 * std::f32::consts::TAU;
    let point = |step: u8| middle + Quat::from_axis_angle(along, turn(step)) * side * size.0;
    shape.cord(&(0..=22).map(point).collect::<Vec<_>>(), size.1, colour);
}

/// The hand is closed around something as thick as a tool's handle.
fn forearm_and_hand(elbow: Vec3, wrist: Vec3) -> Sculpture {
    let skin = skin();
    let palm = wrist + at(-0.002, -0.052, -0.012);
    let mut lumps = vec![
        Lump::limb([elbow.lerp(wrist, 0.2), wrist], [0.042, 0.0275], skin),
        Lump::limb([wrist, palm], [0.027, 0.034], skin).stretched(0.72, 1.0, 1.05).melting(0.03),
    ];
    for finger in 0_u8..4 {
        let along = f32::from(finger) * 0.0185 - 0.030;
        let long = [0.92, 1.0, 0.96, 0.8][usize::from(finger)];
        let knuckle = palm + at(0.012, -0.026, along);
        let bend = knuckle + at(-0.012, -0.030 * long, -0.002);
        let tip = bend + at(-0.030 * long, 0.004, -0.001);
        let end = tip + at(-0.006, 0.019 * long, 0.0);
        lumps.extend([
            Lump::limb([knuckle, bend], [0.0098, 0.0092], skin).melting(0.007),
            Lump::limb([bend, tip], [0.0092, 0.0086], skin).melting(0.007),
            Lump::limb([tip, end], [0.0086, 0.0076], skin).melting(0.007),
        ]);
    }
    let base = palm + at(-0.010, 0.012, -0.030);
    let joint = base + at(-0.022, -0.024, -0.014);
    lumps.push(Lump::limb([base, joint], [0.0135, 0.0105], skin).melting(0.014));
    lumps.push(Lump::limb([joint, joint + at(-0.006, -0.024, 0.008)], [0.0105, 0.0085], skin));
    Sculpture { lumps, folds: 0.0 }
}
