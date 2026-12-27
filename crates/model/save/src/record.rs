//! The `world.json` file.

use crate::{SaveError, Saved};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use siltir_farming::{Crop, Plot, PlotPos, SeedPouch};
use siltir_heredity::Chance;
use siltir_player::Gaze;
use siltir_realm::{Belongings, Clock, Realm};
use siltir_world::{Ground, WorldSeed};
use std::collections::BTreeMap;

const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Record {
    format: u32,
    /// Kept as text, because many programs round numbers this long.
    seed: String,
    clock: Clock,
    chance: Chance,
    player: PlayerRecord,
    plots: Vec<PlotRecord>,
}

#[derive(Serialize, Deserialize)]
struct PlayerRecord {
    feet: [f32; 3],
    gaze: Gaze,
    /// Units held of each ground, by its number.
    bag: Vec<(u8, u32)>,
    pouch: SeedPouch,
    crops: BTreeMap<Crop, u32>,
}

#[derive(Serialize, Deserialize)]
struct PlotRecord {
    #[serde(flatten)]
    pos: PlotPos,
    #[serde(flatten)]
    plot: Plot,
}

#[derive(Deserialize)]
struct FormatOnly {
    format: u32,
}

pub fn write(saved: &Saved) -> Result<String, SaveError> {
    let own = &saved.belongings;
    let record = Record {
        format: FORMAT,
        seed: saved.realm.land.seed().0.to_string(),
        clock: saved.realm.clock,
        chance: saved.realm.chance,
        player: PlayerRecord {
            feet: saved.feet.to_array(),
            gaze: saved.gaze,
            bag: own.bag.iter().map(|(ground, units)| (ground.number(), units)).collect(),
            pouch: own.pouch.clone(),
            crops: own.crops.clone(),
        },
        plots: saved.realm.field.plots().map(|(pos, plot)| PlotRecord { pos, plot: *plot }).collect(),
    };
    serde_json::to_string_pretty(&record).map_err(|error| SaveError::Unreadable(error.to_string()))
}

pub fn read(text: &str) -> Result<Saved, SaveError> {
    let broken = |what: String| SaveError::Unreadable(format!("world.json: {what}"));
    // The format is read alone first: a newer file may not fit today's shape at all.
    let found: FormatOnly = serde_json::from_str(text).map_err(|error| broken(error.to_string()))?;
    if found.format > FORMAT {
        return Err(SaveError::TooNew(found.format));
    }
    let record: Record = serde_json::from_str(text).map_err(|error| broken(error.to_string()))?;
    let seed = record.seed.parse().map_err(|_| broken(format!("seed {}", record.seed)))?;
    let mut realm = Realm::new(WorldSeed(seed));
    realm.clock = record.clock;
    realm.chance = record.chance;
    record.plots.into_iter().for_each(|one| realm.field.restore(one.pos, one.plot));
    let player = record.player;
    let mut own = Belongings { pouch: player.pouch, crops: player.crops, ..Belongings::default() };
    for (number, units) in player.bag {
        let ground = Ground::from_number(number);
        own.bag.add(ground.ok_or_else(|| broken(format!("ground {number}")))?, units);
    }
    Ok(Saved { realm, belongings: own, feet: Vec3::from_array(player.feet), gaze: player.gaze })
}
