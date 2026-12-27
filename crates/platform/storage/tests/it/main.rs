//! Tests of settings on a real disk.

use siltir_storage::{Settings, Storage};

#[test]
fn settings_come_back_and_damaged_ones_count_as_none() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(&folder.path().join("deep/inside"));
    assert_eq!(storage.settings(), Settings::default());
    let chosen = Settings { language: Some("gl".into()), from_behind: true };
    storage.remember(&chosen).expect("it writes");
    assert_eq!(storage.settings(), chosen);
    std::fs::write(folder.path().join("deep/inside/settings.json"), "{oops").expect("it writes");
    assert_eq!(storage.settings(), Settings::default());
}

#[test]
fn settings_of_another_version_keep_what_is_known() {
    let folder = tempfile::tempdir().expect("a folder");
    let text = r#"{"language": "en", "something_new": 3}"#;
    std::fs::write(folder.path().join("settings.json"), text).expect("it writes");
    let settings = Storage::at(folder.path()).settings();
    assert_eq!(settings.language.as_deref(), Some("en"));
}
