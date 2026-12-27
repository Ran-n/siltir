/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.627130
+ Revised: 	2026/12/27 19:49:06.627130
*/

//! The kinds of crop and how one plant grows.

use serde::{Deserialize, Serialize};
use siltir_heredity::{Heritage, Trait};

/// A kind of crop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Crop {
    Wheat,
    Cabbage,
    Pumpkin,
    /// A blue-violet flower that opens at dusk; the source of dye.
    Duskbell,
}

impl Crop {
    /// Every kind, in the order they are offered.
    pub const ALL: [Self; 4] = [Self::Wheat, Self::Cabbage, Self::Pumpkin, Self::Duskbell];

    /// Seconds a plant of modest vigour needs to ripen on watered soil.
    #[must_use]
    pub const fn seconds_to_ripen(self) -> f32 {
        match self {
            Self::Wheat => 420.0,
            Self::Cabbage => 540.0,
            Self::Pumpkin => 780.0,
            Self::Duskbell => 660.0,
        }
    }

    /// The coolest and warmest it can be, in degrees, for a wild plant to grow at full speed.
    #[must_use]
    pub const fn likes(self) -> (f32, f32) {
        match self {
            Self::Wheat => (8.0, 28.0),
            Self::Cabbage => (3.0, 22.0),
            Self::Pumpkin => (14.0, 34.0),
            Self::Duskbell => (6.0, 24.0),
        }
    }

    const fn plain_yield(self) -> u32 {
        match self {
            Self::Wheat => 3,
            Self::Cabbage | Self::Pumpkin => 1,
            Self::Duskbell => 2,
        }
    }
}

/// What the air and the soil around a plant are like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weather {
    pub degrees: f32,
    /// Whether a river or lake keeps the soil moist.
    pub near_water: bool,
}

/// How a plant feels about the temperature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feeling {
    TooCold,
    Fine,
    TooHot,
}

/// Degrees that full hardiness adds at either end of what a plant likes.
const HARDY: f32 = 10.0;
/// Degrees past the end at which growth stops.
const LIMIT: f32 = 9.0;

/// One plant.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plant {
    pub crop: Crop,
    pub heritage: Heritage,
    /// How far it has grown, from 0 (just sown) to 1 (ripe).
    pub growth: f32,
}

impl Plant {
    /// A plant that was just sown.
    #[must_use]
    pub const fn sown(crop: Crop, heritage: Heritage) -> Self {
        Self { crop, heritage, growth: 0.0 }
    }

    /// Whether it can be harvested.
    #[must_use]
    pub fn is_ripe(&self) -> bool {
        self.growth >= 1.0
    }

    /// How far the temperature is outside what it likes: below zero when too cold, above when too
    /// hot. Hardy plants like more.
    fn strain(&self, degrees: f32) -> f32 {
        let (cool, warm) = self.crop.likes();
        let more = self.heritage.part(Trait::Hardiness) * HARDY;
        (degrees - (cool - more)).min(0.0) + (degrees - (warm + more)).max(0.0)
    }

    /// Whether it is too cold or too hot for it.
    #[must_use]
    pub fn feels(&self, degrees: f32) -> Feeling {
        match self.strain(degrees) {
            strain if strain < 0.0 => Feeling::TooCold,
            strain if strain > 0.0 => Feeling::TooHot,
            _ => Feeling::Fine,
        }
    }

    /// Lets it grow. `near_water` says whether its roots get water from anywhere. Dry soil slows it down, and hardy plants mind that less. Cold and heat slow
    /// it down too, until it stops, but never kill it.
    pub fn grow(&mut self, seconds: f32, weather: Weather) {
        let vigour = 0.8 + self.heritage.part(Trait::Vigour) * 1.7;
        let dry = 0.3 + self.heritage.part(Trait::Hardiness) * 0.6;
        let care = if weather.near_water { 1.0 } else { dry };
        let ease = (1.0 - self.strain(weather.degrees).abs() / LIMIT).max(0.0);
        let step = seconds * vigour * care * ease / self.crop.seconds_to_ripen();
        self.growth = (self.growth + step).min(1.0);
    }

    /// How many fruits or ears one harvest gives.
    #[must_use]
    pub fn yields(&self) -> u32 {
        self.crop.plain_yield() + u32::from(self.heritage.shows(Trait::Bounty)) / 25
    }
}
