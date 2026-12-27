/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:17.847186
+ Revised: 	2026/12/27 19:49:17.847186
*/

//! The colours of the ground, in both looks.

use bevy::prelude::*;
use siltir_ui_shared::{Look, paint};
use siltir_world::Ground;
use siltir_world::noise::{lerp, ramp};

/// How one point of the ground is coloured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub colour: Vec3,
    /// How much grass covers it, from 0 to 1.
    pub grass: f32,
    /// How rocky it is, from 0 (soft) to 1.
    pub rock: f32,
}

/// The colour of grass for a climate, from dry gold (0) to lush green (1).
#[must_use]
pub fn grass_colour(look: Look, moisture: f32) -> Vec3 {
    let dry = paint(look.choose(0x00B0_964E, 0x00E2_B84E));
    let mild = paint(look.choose(0x0084_8C3E, 0x009C_BC42));
    let lush = paint(look.choose(0x005C_7A34, 0x0062_AE3C));
    if moisture < 0.5 {
        dry.lerp(mild, ramp(moisture, 0.1, 0.5))
    } else {
        mild.lerp(lush, ramp(moisture, 0.5, 0.95))
    }
}

/// The tone of a kind of ground in a climate.
#[must_use]
pub fn tone(look: Look, ground: Ground, moisture: f32) -> Tone {
    let plain = |realistic: u32, cartoon: u32, rock: f32| Tone {
        colour: paint(look.choose(realistic, cartoon)),
        grass: 0.0,
        rock,
    };
    match ground {
        Ground::Turf => {
            let colour = grass_colour(look, moisture) * look.choose(0.72, 0.8);
            Tone { colour, grass: 1.0, rock: 0.0 }
        }
        Ground::Soil => plain(0x0070_4A2E, 0x0094_5E38, 0.0),
        Ground::Sand => plain(0x00CF_B98A, 0x00F0_D69A, 0.0),
        Ground::Clay => plain(0x00A8_6A4A, 0x00C8_7850, 0.15),
        Ground::Stone => plain(0x009C_9282, 0x00AC_A4A6, 1.0),
        Ground::Snow => plain(0x00EE_F2F6, 0x00EE_F2F6, 0.05),
        Ground::Copper => plain(0x00B8_6B3C, 0x00B8_6B3C, 0.8),
        Ground::Iron => plain(0x008A_5648, 0x008A_5648, 0.8),
        Ground::Crystal => plain(0x0078_C8DC, 0x0078_C8DC, 0.6),
    }
}

/// How green each corner of a square of land is, for blending in between.
#[derive(Clone, Copy, Debug)]
pub struct Climate {
    /// North-west, north-east, south-west and south-east.
    pub corners: [f32; 4],
}

impl Climate {
    /// The moisture at a place in the square, each axis from 0 to 1.
    #[must_use]
    pub fn at(&self, place: Vec2) -> f32 {
        let [nw, ne, sw, se] = self.corners;
        lerp(lerp(nw, ne, place.x), lerp(sw, se, place.x), place.y)
    }
}
