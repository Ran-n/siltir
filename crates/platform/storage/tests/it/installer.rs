/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:33:39.900940
+ Revised: 	2026/12/28 19:51:07.659888
*/

//! Tests of the language that comes from the installer.

use siltir_storage::{InstallerLanguage, Remembered, Settings};

fn written(text: &str) -> Option<InstallerLanguage> {
    let folder = tempfile::tempdir().expect("a folder");
    std::fs::write(folder.path().join("siltir-language.txt"), text).expect("it writes");
    InstallerLanguage::in_folder(folder.path())
}

fn picked(code: &str, when: &str) -> InstallerLanguage {
    written(&format!("\u{feff}{code}\r\n{when}\r\nAna\r\n")).expect("it reads")
}

fn language(settings: &Remembered) -> Option<String> {
    settings.read(|settings| settings.language.clone())
}

#[test]
fn a_file_that_says_nothing_counts_as_none() {
    let folder = tempfile::tempdir().expect("a folder");
    assert_eq!(InstallerLanguage::in_folder(folder.path()), None);
    assert_eq!(written(""), None);
    assert_eq!(written("\u{feff}\r\n"), None);
}

#[test]
fn each_pick_in_the_installer_counts_once() {
    let settings = Remembered::new(None, Settings::default());
    settings.follow_installer(&picked("en", "1"), "ana").expect("no disk");
    assert_eq!(language(&settings).as_deref(), Some("en"));

    settings.change(|settings| settings.language = Some("gl".into())).expect("no disk");
    settings.follow_installer(&picked("en", "1"), "ana").expect("no disk");
    assert_eq!(language(&settings).as_deref(), Some("gl"), "chosen later, in the game");

    settings.follow_installer(&picked("en", "2"), "ana").expect("no disk");
    assert_eq!(language(&settings).as_deref(), Some("en"), "picked again, in a new installation");
}

#[test]
fn going_back_to_a_copy_installed_earlier_changes_nothing() {
    let settings = Remembered::new(None, Settings::default());
    settings.follow_installer(&picked("gl", "20261228153000"), "ana").expect("no disk");
    settings.follow_installer(&picked("en", "20261229090000"), "ana").expect("no disk");
    settings.follow_installer(&picked("gl", "20261228153000"), "ana").expect("no disk");
    assert_eq!(language(&settings).as_deref(), Some("en"));
}

#[test]
fn a_pick_replaces_what_an_older_version_remembered() {
    let old = Settings { language: Some("gl".into()), ..Settings::default() };
    let settings = Remembered::new(None, old);
    settings.follow_installer(&picked("en", "1"), "Ana").expect("no disk");
    assert_eq!(language(&settings).as_deref(), Some("en"));
}

#[test]
fn silent_installations_and_other_people_choose_nothing_for_me() {
    let settings = Remembered::new(None, Settings::default());
    let silent = written("\u{feff}en\r\n").expect("it reads");
    assert_eq!((silent.code.as_str(), &silent.pick), ("en", &None));
    settings.follow_installer(&silent, "Ana").expect("no disk");
    settings.follow_installer(&picked("en", "1"), "Brais").expect("no disk");
    assert_eq!(settings.read(Clone::clone), Settings::default());
}
