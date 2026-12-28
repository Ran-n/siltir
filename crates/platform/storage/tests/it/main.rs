/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:16.155736
+ Revised: 	2026/12/28 19:51:07.893682
*/

//! Tests of settings on a real disk.

mod installer;

use siltir_storage::{Remembered, Settings, Storage, Updates};

#[test]
fn settings_come_back_and_damaged_ones_count_as_none() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(&folder.path().join("deep/inside"));
    assert_eq!(storage.settings(), Settings::default());
    let chosen = Settings {
        language: Some("gl".into()),
        installer_pick: Some("20261228153000".into()),
        from_behind: true,
        look: Some("cartoon".into()),
        windowed: true,
        field_of_view: Some(90),
        updates: Updates { skipped_version: Some("1.2.0".into()), ..Updates::default() },
    };
    storage.remember(&chosen).expect("it writes");
    assert_eq!(storage.settings(), chosen);
    std::fs::write(folder.path().join("deep/inside/settings.json"), "{oops").expect("it writes");
    assert_eq!(storage.settings(), Settings::default());
}

#[test]
fn every_part_of_the_game_shares_one_set_of_settings() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let one = Remembered::new(Some(storage.clone()), storage.settings());
    let other = one.clone();
    one.change(|settings| settings.windowed = true).expect("it writes");
    other.change(|settings| settings.updates.last_check = Some(7)).expect("it writes");
    let written = storage.settings();
    assert!(written.windowed, "a later change of something else keeps it");
    assert_eq!(written.updates.last_check, Some(7));
    assert_eq!(one.read(Clone::clone), written);
}

#[test]
fn new_worlds_never_share_a_folder_and_the_last_one_saved_comes_first() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    assert!(storage.worlds().is_empty());
    let make = |second: u64| {
        let world = storage.fresh_world().expect("it is made");
        let file = std::fs::File::create(world.join("world.json")).expect("it is made");
        let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(second);
        file.set_modified(time).expect("it is dated");
        world
    };
    let (old, new, middle) = (make(1000), make(3000), make(2000));
    assert_eq!(storage.worlds(), [new, middle, old]);
}

#[test]
fn settings_of_another_version_keep_what_is_known() {
    let folder = tempfile::tempdir().expect("a folder");
    let text = r#"{"language": "en", "something_new": 3}"#;
    std::fs::write(folder.path().join("settings.json"), text).expect("it writes");
    let settings = Storage::at(folder.path()).settings();
    assert_eq!(settings.language.as_deref(), Some("en"));
    assert!(settings.updates.check_automatically, "looking for updates begins switched on");
}
