/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:10.539281
+ Revised: 	2026/12/28 02:18:30.451199
*/

//! Tests of saved worlds, on a real disk.

use glam::Vec3;
use siltir_building::{Built, Piece, Place};
use siltir_farming::Crop;
use siltir_heredity::Chance;
use siltir_player::Gaze;
use siltir_realm::{Belongings, Belt, Deed, Find, Realm, Tool};
use siltir_save::{SaveError, Saved, Summary, claim, exists, load, save, summary};
use siltir_world::scatter::starting_place;
use siltir_world::{Ground, WorldSeed};
use std::fs;
use std::path::{Path, PathBuf};

/// The format this version writes.
const NEWEST: u32 = 4;

/// Puts down, builds and stores something of everything.
fn furnish(realm: &mut Realm, top: Vec3) {
    realm.laid.restore(Find::Violet, top + Vec3::X * 2.0);
    let place = Place::at(top + Vec3::Z * 4.0);
    for (up, piece) in (0..).zip(Piece::every()) {
        realm.builds.put(place.up(up * 4), Built { piece, turn: 3, open: piece == Piece::Door });
    }
    let mut inside = Belongings::to_start_with(&mut Chance::new(8));
    inside.keep(Find::Stick, 40);
    inside.bag.add(Ground::Iron, 1234);
    realm.chests.restore(Place::at(top), inside.clone());
    scatter_loose(realm, top, &inside);
}

/// Lets one pile of every kind there is lie about.
fn scatter_loose(realm: &mut Realm, top: Vec3, some: &Belongings) {
    let mut some = some.clone();
    let mut at = top + Vec3::Y;
    for goods in some.goods().collect::<Vec<_>>() {
        let mut one = Belongings::default();
        some.hand_over(&mut one, goods, None);
        realm.loose.restore(one, at);
        at += Vec3::new(0.25, 0.5, -1.0);
    }
}

fn loose(saved: &Saved) -> Vec<(Vec3, Belongings)> {
    saved.realm.loose.iter().map(|(_, pile)| (pile.at, pile.inside().clone())).collect()
}

fn lived_in() -> Saved {
    let mut realm = Realm::new(WorldSeed(u64::MAX - 5));
    let mut own = Belongings::to_start_with(&mut Chance::new(3));
    let start = starting_place(realm.land.seed());
    let top = realm.land.aim(start + Vec3::Y * 4.0, Vec3::NEG_Y, 10.0).expect("ground");
    for deed in [
        Deed::Till(top),
        Deed::Sow(top, Crop::Duskbell),
        Deed::Water(top),
        Deed::Dig(top + Vec3::X * 6.0),
        Deed::Dig(top + Vec3::X * 7.0),
        Deed::Fill(top + Vec3::Z * 6.0, Ground::Soil),
    ] {
        realm.perform(deed, &mut own);
    }
    let spots = (-30..30).flat_map(|x| (-30..30).map(move |z| (x, z)));
    let near = |(x, z)| glam::IVec2::new(top.x as i32 + x, top.z as i32 + z);
    for spot in
        spots.map(near).filter(|spot| realm.wild(*spot).is_some()).take(5).collect::<Vec<_>>()
    {
        realm.perform(Deed::Gather(spot), &mut own);
    }
    realm.taken.fell(glam::IVec2::new(-4, 9));
    realm.pass(77.5);
    furnish(&mut realm, top);
    let mut belt = Belt::default();
    belt.choose(6);
    belt.put(Tool::Find(Find::Pebble));
    Saved {
        name: "Ría, 1".into(),
        realm,
        belongings: own,
        feet: top,
        gaze: Gaze { yaw: 1.5, pitch: -0.25 },
        belt,
    }
}

fn assert_same(one: &Saved, other: &Saved) {
    assert_eq!(one.realm.land.seed(), other.realm.land.seed());
    assert_eq!(one.name, other.name);
    assert_eq!(one.realm.field, other.realm.field);
    assert_eq!(one.realm.taken, other.realm.taken);
    assert_eq!(one.realm.builds, other.realm.builds);
    assert_eq!(one.realm.chests, other.realm.chests);
    assert_eq!((&one.realm.laid, one.belt), (&other.realm.laid, other.belt));
    assert_eq!(one.realm.clock, other.realm.clock);
    assert_eq!(one.realm.chance, other.realm.chance);
    assert_eq!((&one.belongings, one.feet, one.gaze), (&other.belongings, other.feet, other.gaze));
    assert_eq!(edits(one), edits(other));
    assert_eq!(loose(one), loose(other));
}

fn edits(saved: &Saved) -> Vec<String> {
    let mut all: Vec<String> =
        saved.realm.land.edits().map(|(pos, edits)| format!("{pos:?} {edits:?}")).collect();
    all.sort();
    all
}

#[test]
fn a_world_comes_back_as_it_was() {
    let folder = tempfile::tempdir().expect("a folder");
    let world = folder.path().join("my world");
    assert!(!exists(&world));
    let saved = lived_in();
    save(&world, &saved).expect("it saves");
    assert!(exists(&world));
    let back = load(&world).expect("it loads");
    assert_same(&saved, &back);
    assert!(!edits(&back).is_empty());
    // Five were picked, and the digging turned up whatever grew there.
    assert!(back.belongings.finds.values().sum::<u32>() >= 5);
    let told = summary(&world).expect("it has a heading");
    assert_eq!(told, Summary { name: "Ría, 1".into(), day: back.realm.clock.day() });
}

#[test]
fn saving_again_replaces_the_save_and_leaves_nothing_behind() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut saved = lived_in();
    save(folder.path(), &saved).expect("it saves");
    saved.realm.pass(10.0);
    save(folder.path(), &saved).expect("it saves again");
    assert_same(&saved, &load(folder.path()).expect("it loads"));
    assert_eq!(fs::read_dir(folder.path()).expect("it is there").count(), 2);
}

#[test]
fn a_damaged_save_is_refused_and_not_touched() {
    let folder = tempfile::tempdir().expect("a folder");
    save(folder.path(), &lived_in()).expect("it saves");
    let land = folder.path().join("land-1.bin");
    let whole = fs::read(&land).expect("it is there");
    for broken in [&whole[..whole.len() - 3], &whole[..5], b"something else entirely"] {
        fs::write(&land, broken).expect("it writes");
        assert!(matches!(load(folder.path()), Err(SaveError::Unreadable(_))));
        assert_eq!(fs::read(&land).expect("it is there"), broken);
    }
}

#[test]
fn a_save_from_a_newer_game_is_named_as_such() {
    let folder = tempfile::tempdir().expect("a folder");
    save(folder.path(), &lived_in()).expect("it saves");
    fs::write(folder.path().join("world.json"), r#"{"format": 99, "all": "new"}"#).expect("writes");
    assert!(matches!(load(folder.path()), Err(SaveError::TooNew(99))));
}

/// The game can die between any two steps of a save. What the record says has to go with the land.
#[test]
fn a_save_cut_short_leaves_the_one_before() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut saved = lived_in();
    save(folder.path(), &saved).expect("it saves");
    let good = fs::read(folder.path().join("world.json")).expect("it is there");
    let old_land = fs::read(folder.path().join("land-1.bin")).expect("it is there");
    let before = saved.clone();
    let feet = saved.feet;
    saved.realm.perform(Deed::Dig(feet + Vec3::X * 9.0), &mut saved.belongings);
    save(folder.path(), &saved).expect("it saves again");
    // As if the disk had died after the new land and before the new record.
    fs::write(folder.path().join("world.json"), good).expect("it writes");
    fs::write(folder.path().join("land-1.bin"), old_land).expect("it writes");
    assert_same(&before, &load(folder.path()).expect("the old save opens"));
    save(folder.path(), &saved).expect("it goes on saving");
    assert_same(&saved, &load(folder.path()).expect("it opens"));
    assert_eq!(fs::read_dir(folder.path()).expect("it is there").count(), 2);
}

#[test]
fn only_one_game_at_a_time_has_a_world() {
    let folder = tempfile::tempdir().expect("a folder");
    let first = claim(folder.path()).expect("it is free");
    assert!(matches!(claim(folder.path()), Err(SaveError::InUse)));
    drop(first);
    claim(folder.path()).expect("it is free again");
}

#[test]
fn a_record_reads_no_land_from_elsewhere() {
    let folder = tempfile::tempdir().expect("a folder");
    save(folder.path(), &lived_in()).expect("it saves");
    let record = folder.path().join("world.json");
    let text = fs::read_to_string(&record).expect("it is there");
    fs::write(&record, text.replace("land-1.bin", "../land-1.bin")).expect("it writes");
    assert!(matches!(load(folder.path()), Err(SaveError::Unreadable(_))));
}

fn golden(format: u32) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/it/golden/format-{format}"))
}

/// Players keep their worlds for years, so every format there ever was must open.
#[test]
fn every_format_still_opens() {
    // What each format was recorded with: things put down, pieces, chests and loose piles.
    let kept = [[0, 0, 0, 0], [1, 13, 1, 0], [1, 14, 1, 6], [1, 14, 1, 6]];
    for (format, kept) in (1..=NEWEST).zip(kept) {
        let saved = load(&golden(format)).expect("the golden world opens");
        assert_eq!(saved.realm.land.seed(), WorldSeed(2026));
        assert_eq!(saved.realm.field.plots().count(), 1);
        assert_eq!(saved.belongings.bag.earths(Ground::Soil), 1);
        assert_eq!(saved.belongings.finds[&Find::Poppy], 3);
        assert!(saved.realm.taken.has_felled(glam::IVec2::new(3, -7)));
        let has_belt = format >= 2;
        let realm = &saved.realm;
        let found = [
            realm.laid.iter().count(),
            realm.builds.iter().count(),
            realm.chests.iter().count(),
            realm.loose.iter().count(),
        ];
        assert_eq!(found, kept, "in format {format}");
        assert_eq!(saved.belt != Belt::default(), has_belt);
    }
}

#[test]
fn the_newest_format_is_written_as_it_was_recorded() {
    let saved = load(&golden(NEWEST)).expect("the golden world opens");
    let again = tempfile::tempdir().expect("a folder");
    save(again.path(), &saved).expect("it saves");
    for file in ["world.json", "land-1.bin"] {
        let read = |folder: &Path| fs::read(folder.join(file)).expect("it is there");
        assert_eq!(read(again.path()), read(&golden(NEWEST)), "{file} is written differently");
    }
}

/// Run by hand, once, when a new save format begins: `cargo test -p siltir-save -- --ignored`.
#[test]
#[ignore = "writes the golden world of the newest format"]
fn record_the_golden_world() {
    let mut realm = Realm::new(WorldSeed(2026));
    let mut own = Belongings::to_start_with(&mut Chance::new(1));
    let start = starting_place(realm.land.seed());
    let top = realm.land.aim(start + Vec3::Y * 4.0, Vec3::NEG_Y, 10.0).expect("ground");
    let spot = top + Vec3::X * 5.0;
    let floor = realm.land.aim(spot + Vec3::Y * 3.0, Vec3::NEG_Y, 10.0).expect("ground");
    for deed in [
        Deed::Till(top),
        Deed::Sow(top, Crop::Pumpkin),
        Deed::Water(top),
        Deed::Dig(floor),
        Deed::Dig(floor),
        Deed::Fill(floor + Vec3::Z * 3.0, Ground::Soil),
    ] {
        realm.perform(deed, &mut own);
    }
    realm.taken.fell(glam::IVec2::new(3, -7));
    realm.taken.take(glam::IVec2::new(5, 6), Some(4000));
    realm.taken.take(glam::IVec2::new(-1, 2), None);
    own.keep(Find::Poppy, 3);
    let gaze = Gaze { yaw: 0.5, pitch: 0.25 };
    realm.laid.restore(Find::Mushroom, top + Vec3::X * 2.0);
    for (step, piece) in (0..).zip(Piece::every()) {
        let place = Place::at(top + Vec3::Z * 4.0).up(step * 4);
        realm.builds.put(place, Built { piece, turn: 1, open: false });
    }
    let mut inside = Belongings::to_start_with(&mut Chance::new(8));
    inside.keep(Find::Stick, 40);
    inside.bag.add(Ground::Iron, 1234);
    realm.chests.restore(Place::at(top), inside.clone());
    scatter_loose(&mut realm, top, &inside);
    let mut belt = Belt::default();
    belt.put(Tool::Find(Find::Poppy));
    let saved = Saved { name: "Golden".into(), realm, belongings: own, feet: top, gaze, belt };
    save(&golden(NEWEST), &saved).expect("it writes");
}
