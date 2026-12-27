//! The colours of the ground.

use bevy::prelude::*;
use siltir_ui_shared::paint;
use siltir_world::Ground;
use siltir_world::noise::{lerp, ramp};

/// How one point of the ground looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub colour: Vec3,
    /// How much grass covers it, from 0 to 1.
    pub grass: f32,
    /// How rocky it is, from 0 (soft) to 1.
    pub rock: f32,
}

/// The colour of grass for a climate, from dry gold (0) to lush green (1).
#[must_use]
pub fn grass_colour(moisture: f32) -> Vec3 {
    let dry = paint(0x00E2_B84E);
    let mild = paint(0x009C_BC42);
    let lush = paint(0x0062_AE3C);
    if moisture < 0.5 {
        dry.lerp(mild, ramp(moisture, 0.1, 0.5))
    } else {
        mild.lerp(lush, ramp(moisture, 0.5, 0.95))
    }
}

/// The look of a kind of ground in a climate.
#[must_use]
pub fn look(ground: Ground, moisture: f32) -> Look {
    let plain = |colour: u32, rock: f32| Look { colour: paint(colour), grass: 0.0, rock };
    match ground {
        Ground::Turf => Look { colour: grass_colour(moisture) * 0.8, grass: 1.0, rock: 0.0 },
        Ground::Soil => plain(0x0094_5E38, 0.0),
        Ground::Sand => plain(0x00F0_D69A, 0.0),
        Ground::Clay => plain(0x00C8_7850, 0.15),
        Ground::Stone => plain(0x00AC_A4A6, 1.0),
        Ground::Snow => plain(0x00EE_F2F6, 0.05),
        Ground::Copper => plain(0x00B8_6B3C, 0.8),
        Ground::Iron => plain(0x008A_5648, 0.8),
        Ground::Crystal => plain(0x0078_C8DC, 0.6),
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
