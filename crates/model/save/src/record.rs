/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:10.385684
+ Revised: 	2026/12/27 19:49:10.385684
*/

//! The `world.json` file.

use crate::{SaveError, Saved, Summary};
use glam::{IVec2, Vec3};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use siltir_farming::{Crop, Plot, PlotPos, SeedPouch};
use siltir_heredity::Chance;
use siltir_player::Gaze;
use siltir_realm::{Belongings, Clock, Find, Realm};
use siltir_world::{Ground, WorldSeed};
use std::collections::BTreeMap;
use std::fmt;

const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Record {
    format: u32,
    name: String,
    /// Kept as text, because many programs round numbers this long.
    seed: String,
    clock: Clock,
    chance: Chance,
    player: PlayerRecord,
    plots: Vec<PlotRecord>,
    /// The squares of trees and rocks that are gone.
    felled: Vec<IVec2>,
    /// The squares of small things that are gone, and the second they are back.
    picked: Vec<(IVec2, Option<u32>)>,
}

#[derive(Serialize, Deserialize)]
struct PlayerRecord {
    feet: [f32; 3],
    gaze: Gaze,
    /// Units held of each ground, by its number.
    bag: Vec<(u8, u32)>,
    pouch: SeedPouch,
    crops: BTreeMap<Crop, u32>,
    finds: BTreeMap<Find, u32>,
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

#[derive(Deserialize)]
struct Heading {
    name: String,
    clock: Clock,
}

pub fn write(saved: &Saved) -> Result<String, SaveError> {
    let own = &saved.belongings;
    let record = Record {
        format: FORMAT,
        name: saved.name.clone(),
        seed: saved.realm.land.seed().0.to_string(),
        clock: saved.realm.clock,
        chance: saved.realm.chance,
        player: PlayerRecord {
            feet: saved.feet.to_array(),
            gaze: saved.gaze,
            bag: own.bag.iter().map(|(ground, units)| (ground.number(), units)).collect(),
            pouch: own.pouch.clone(),
            crops: own.crops.clone(),
            finds: own.finds.clone(),
        },
        plots: saved
            .realm
            .field
            .plots()
            .map(|(pos, plot)| PlotRecord { pos, plot: *plot })
            .collect(),
        felled: saved.realm.taken.felled().collect(),
        picked: saved.realm.taken.wild().collect(),
    };
    serde_json::to_string_pretty(&record).map_err(|error| SaveError::Unreadable(error.to_string()))
}

fn broken(what: impl fmt::Display) -> SaveError {
    SaveError::Unreadable(format!("world.json: {what}"))
}

/// The format is read alone first: a newer file may not fit today's shape at all.
fn parse<Wanted: DeserializeOwned>(text: &str) -> Result<Wanted, SaveError> {
    let found: FormatOnly = serde_json::from_str(text).map_err(broken)?;
    if found.format > FORMAT {
        return Err(SaveError::TooNew(found.format));
    }
    serde_json::from_str(text).map_err(broken)
}

pub fn summary(text: &str) -> Result<Summary, SaveError> {
    let heading: Heading = parse(text)?;
    Ok(Summary { name: heading.name, day: heading.clock.day() })
}

pub fn read(text: &str) -> Result<Saved, SaveError> {
    let record: Record = parse(text)?;
    let seed = record.seed.parse().map_err(|_| broken(format!("seed {}", record.seed)))?;
    let mut realm = Realm::new(WorldSeed(seed));
    realm.clock = record.clock;
    realm.chance = record.chance;
    record.plots.into_iter().for_each(|one| realm.field.restore(one.pos, one.plot));
    record.felled.into_iter().for_each(|spot| realm.taken.fell(spot));
    record.picked.into_iter().for_each(|(spot, back)| realm.taken.take(spot, back));
    let player = record.player;
    let mut own = Belongings {
        pouch: player.pouch,
        crops: player.crops,
        finds: player.finds,
        ..Belongings::default()
    };
    for (number, units) in player.bag {
        let ground = Ground::from_number(number);
        own.bag.add(ground.ok_or_else(|| broken(format!("ground {number}")))?, units);
    }
    let feet = Vec3::from_array(player.feet);
    Ok(Saved { name: record.name, realm, belongings: own, feet, gaze: player.gaze })
}
