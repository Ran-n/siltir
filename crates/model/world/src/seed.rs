/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:12.515801
+ Revised: 	2026/12/27 19:49:12.515801
*/

//! The number a whole world grows from.

/// A world seed. The same seed always gives the same land.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorldSeed(pub u64);

impl WorldSeed {
    /// Reads what a player typed: a whole number is used as it is, any other text is hashed.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let text = text.trim();
        text.parse::<u64>().map_or_else(|_| Self(hash_text(text)), Self)
    }

    /// A separate stream of numbers for one purpose, so features don't line up with each other.
    #[must_use]
    pub fn stream(self, purpose: u64) -> u64 {
        mix(self.0 ^ purpose.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }
}

fn hash_text(text: &str) -> u64 {
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// Scrambles a number so that neighbours come out unrelated (the splitmix64 finaliser).
#[must_use]
pub fn mix(value: u64) -> u64 {
    let value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

/// A repeatable number from 0 up to 1 for a place on the map.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "24 bits fit an f32 exactly")]
pub fn unit_at(stream: u64, x: i32, z: i32) -> f32 {
    let place = (u64::from(x.cast_unsigned()) << 32) | u64::from(z.cast_unsigned());
    (mix(stream ^ mix(place)) >> 40) as f32 / 16_777_216.0
}
