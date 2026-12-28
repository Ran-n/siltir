/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:10.385684
+ Revised: 	2026/12/28 02:18:30.293691
*/

//! The `world.json` file.

use crate::{SaveError, Saved, Summary};
use glam::{IVec2, Vec3};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use siltir_building::{Built, Place};
use siltir_farming::{Crop, Plot, PlotPos, SeedPouch};
use siltir_heredity::Chance;
use siltir_player::Gaze;
use siltir_realm::{Belongings, Belt, Clock, Find, Realm};
use siltir_world::{Ground, WorldSeed};
use std::collections::BTreeMap;
use std::fmt;

/// Format 2 added what players put down, built and stored, and what is on the belt. Format 3 added
/// what lies loose, and hoppers. Format 4 names its land file.
const FORMAT: u32 = 4;

/// The land file of the formats that named none.
pub const FIRST_LAND: &str = "land.bin";

fn first_land() -> String {
    FIRST_LAND.to_owned()
}

#[derive(Serialize, Deserialize)]
struct Record {
    format: u32,
    name: String,
    /// The file with the ground that goes with this record.
    #[serde(default = "first_land")]
    land: String,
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
    /// What players put back on the land, and where.
    #[serde(default)]
    laid: Vec<(Find, [f32; 3])>,
    #[serde(default)]
    builds: Vec<PieceRecord>,
    #[serde(default)]
    chests: Vec<ChestRecord>,
    #[serde(default)]
    loose: Vec<LooseRecord>,
}

#[derive(Serialize, Deserialize)]
struct PlayerRecord {
    feet: [f32; 3],
    gaze: Gaze,
    #[serde(default)]
    belt: Belt,
    #[serde(flatten)]
    own: GoodsRecord,
}

/// Everything carried or stored together.
#[derive(Serialize, Deserialize)]
struct GoodsRecord {
    /// Units held of each ground, by its number.
    bag: Vec<(u8, u32)>,
    pouch: SeedPouch,
    crops: BTreeMap<Crop, u32>,
    finds: BTreeMap<Find, u32>,
}

#[derive(Serialize, Deserialize)]
struct ChestRecord {
    #[serde(flatten)]
    place: Place,
    inside: GoodsRecord,
}

#[derive(Serialize, Deserialize)]
struct LooseRecord {
    at: [f32; 3],
    inside: GoodsRecord,
}

#[derive(Serialize, Deserialize)]
struct PlotRecord {
    #[serde(flatten)]
    pos: PlotPos,
    #[serde(flatten)]
    plot: Plot,
}

#[derive(Serialize, Deserialize)]
struct PieceRecord {
    #[serde(flatten)]
    place: Place,
    #[serde(flatten)]
    built: Built,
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

impl PlayerRecord {
    fn of(saved: &Saved) -> Self {
        Self {
            feet: saved.feet.to_array(),
            gaze: saved.gaze,
            belt: saved.belt,
            own: GoodsRecord::of(&saved.belongings),
        }
    }
}

impl GoodsRecord {
    fn of(own: &Belongings) -> Self {
        Self {
            bag: own.bag.iter().map(|(ground, units)| (ground.number(), units)).collect(),
            pouch: own.pouch.clone(),
            crops: own.crops.clone(),
            finds: own.finds.clone(),
        }
    }

    fn read(self) -> Result<Belongings, SaveError> {
        let mut own = Belongings {
            pouch: self.pouch,
            crops: self.crops,
            finds: self.finds,
            ..Belongings::default()
        };
        for (number, units) in self.bag {
            let ground = Ground::from_number(number);
            own.bag.add(ground.ok_or_else(|| broken(format!("ground {number}")))?, units);
        }
        Ok(own)
    }
}

pub fn write(saved: &Saved, land: &str) -> Result<String, SaveError> {
    let record = Record {
        format: FORMAT,
        name: saved.name.clone(),
        land: land.to_owned(),
        seed: saved.realm.land.seed().0.to_string(),
        clock: saved.realm.clock,
        chance: saved.realm.chance,
        player: PlayerRecord::of(saved),
        plots: saved
            .realm
            .field
            .plots()
            .map(|(pos, plot)| PlotRecord { pos, plot: *plot })
            .collect(),
        felled: saved.realm.taken.felled().collect(),
        picked: saved.realm.taken.wild().collect(),
        chests: saved
            .realm
            .chests
            .iter()
            .map(|(place, inside)| ChestRecord { place, inside: GoodsRecord::of(inside) })
            .collect(),
        loose: saved
            .realm
            .loose
            .iter()
            .map(|(_, pile)| LooseRecord {
                at: pile.at.to_array(),
                inside: GoodsRecord::of(pile.inside()),
            })
            .collect(),
        builds: saved
            .realm
            .builds
            .iter()
            .map(|(place, built)| PieceRecord { place, built })
            .collect(),
        laid: saved.realm.laid.iter().map(|(find, at)| (find, at.to_array())).collect(),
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

/// A place, unless a damaged file puts it nowhere.
fn point(at: [f32; 3]) -> Result<Vec3, SaveError> {
    let point = Vec3::from_array(at);
    point.is_finite().then_some(point).ok_or_else(|| broken("something is nowhere"))
}

/// The world, all but its ground, and the name of the file that has that.
pub fn read(text: &str) -> Result<(Saved, String), SaveError> {
    let record: Record = parse(text)?;
    // It is only ever a plain name, so that no save reads files of another folder.
    if record.land.contains(['/', '\\', ':']) {
        return Err(broken("the land is somewhere else"));
    }
    let seed = record.seed.parse().map_err(|_| broken(format!("seed {}", record.seed)))?;
    let mut realm = Realm::new(WorldSeed(seed));
    realm.clock = record.clock;
    realm.chance = record.chance;
    record.plots.into_iter().for_each(|one| realm.field.restore(one.pos, one.plot));
    record.felled.into_iter().for_each(|spot| realm.taken.fell(spot));
    record.picked.into_iter().for_each(|(spot, back)| realm.taken.take(spot, back));
    for (find, at) in record.laid {
        realm.laid.restore(find, point(at)?);
    }
    record.builds.into_iter().for_each(|one| realm.builds.put(one.place, one.built));
    let player = record.player;
    for chest in record.chests {
        realm.chests.restore(chest.place, chest.inside.read()?);
    }
    for pile in record.loose {
        realm.loose.restore(pile.inside.read()?, point(pile.at)?);
    }
    let own = player.own.read()?;
    let feet = point(player.feet)?;
    let (gaze, belt) = (player.gaze, player.belt);
    Ok((Saved { name: record.name, realm, belongings: own, feet, gaze, belt }, record.land))
}
