/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:20:05.665412
+ Revised: 	2026/12/28 18:52:13.774442
*/

//! The whole game during its trial, against a licence server in memory.

use super::about::{press, says, texts};
use super::licence::{answered, seen, stage, start_with, until_locked, write};
use super::{ask, key, until};
use bevy::input::ButtonState;
use bevy::prelude::*;
use siltir::Launch;
use siltir_language::Text as Words;
use siltir_licence::test_support::{FakeLicence, KEY, Mode, play};
use siltir_licence::{Client, Notice};
use siltir_storage::Storage;
use siltir_ui_licence::{Trial, words};
use siltir_ui_screen::Errand;
use siltir_ui_shared::{AboutOpen, Homeland, Speech, Stage};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How the time left begins, in every language. The minutes pass while the tests run, which can take some
/// on a busy computer.
const LEFT: &str = " 1 h ";

fn trying(folder: &tempfile::TempDir, client: &Arc<Client>) -> App {
    start_with(folder, Launch { licence: Some(client.clone()), ..Launch::default() })
}

/// A computer on which the trial has begun, and its client.
fn begun(minutes: u64) -> (FakeLicence, Arc<Client>) {
    let computer = FakeLicence::new();
    computer.server.set_trial(Duration::from_mins(minutes));
    let client = computer.trying_client();
    assert!(client.check().expect("an answer").may_run());
    (computer, client)
}

/// Runs the game until the screens show this about the trial.
fn until_trial(app: &mut App, wanted: impl Fn(Trial) -> bool) {
    let since = Instant::now();
    while !seen(app).trial.is_some_and(&wanted) {
        app.update();
        assert!(since.elapsed() < Duration::from_secs(20), "it never gets there: {:?}", seen(app));
        std::thread::sleep(Duration::from_millis(2));
    }
    (0..3).for_each(|_| app.update());
}

fn tap(app: &mut App, code: KeyCode) {
    key(app, code, ButtonState::Pressed);
    key(app, code, ButtonState::Released);
    (0..3).for_each(|_| app.update());
}

fn reads(app: &mut App, text: &str) -> bool {
    texts(app).iter().any(|(said, _)| said.contains(text))
}

#[test]
fn the_first_start_begins_the_trial_without_asking() {
    let folder = tempfile::tempdir().expect("a folder");
    let computer = FakeLicence::new();
    computer.server.set_trial(Duration::from_mins(80));
    let mut app = trying(&folder, &computer.trying_client());
    until(&mut app, Stage::Title);
    until_trial(&mut app, |trial| trial != Trial::Starting);
    assert!(reads(&mut app, LEFT), "the start screen says what is left");
    ask(&mut app, Errand::Create { name: "Tried".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    (0..3).for_each(|_| app.update());
    assert!(!reads(&mut app, LEFT), "nothing lies over the world");
    tap(&mut app, KeyCode::Escape);
    until(&mut app, Stage::Paused);
    (0..3).for_each(|_| app.update());
    assert!(reads(&mut app, LEFT), "the menu says it");
}

#[test]
fn without_internet_it_says_so_after_a_moment_and_can_be_tried_again() {
    let folder = tempfile::tempdir().expect("a folder");
    let computer = FakeLicence::new();
    computer.server.set_trial(Duration::from_mins(80));
    computer.server.set_mode(Mode::Offline);
    let mut app = trying(&folder, &computer.trying_client());
    assert_eq!(seen(&app).trial, Some(Trial::Starting));
    assert_eq!((stage(&app), seen(&app).said), (Stage::Locked, None));
    until_trial(&mut app, |trial| trial == Trial::NotStarted);
    assert_eq!(seen(&app).said, Some(Notice::TrialNotStarted));
    press(&mut app, Words::LicenceTryAgain);
    answered(&mut app);
    assert_eq!(seen(&app).said, Some(Notice::Unreachable));
    computer.server.set_mode(Mode::Normal);
    press(&mut app, Words::LicenceTryAgain);
    answered(&mut app);
    until(&mut app, Stage::Title);
}

#[test]
fn the_end_is_announced_and_a_key_goes_on_in_the_same_world() {
    let folder = tempfile::tempdir().expect("a folder");
    let (computer, client) = begun(20);
    let mut app = trying(&folder, &client);
    ask(&mut app, Errand::Create { name: "Mine".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    computer.server.set_mode(Mode::Offline);
    let world = &Storage::at(folder.path()).worlds()[0];
    let saved = || {
        std::fs::read_dir(world)
            .expect("its folder")
            .flatten()
            .filter_map(|file| file.metadata().ok()?.modified().ok())
            .max()
    };
    let before = saved();
    play(&client, 15);
    until_trial(&mut app, |trial| matches!(trial, Trial::Left(..=5)));
    assert_eq!(stage(&app), Stage::Playing, "the warning interrupts nothing");
    let speech = *app.world().resource::<Speech>();
    let announced = (1..=5).any(|left| reads(&mut app, &words::trial_warning(speech, left)));
    assert!(announced, "it is announced");
    play(&client, 5);
    until_locked(&mut app);
    assert_eq!(stage(&app), Stage::Locked);
    assert!(says(&mut app, Words::LicenceTrialEnded));
    let since = Instant::now();
    while saved() <= before {
        app.update();
        assert!(since.elapsed() < Duration::from_secs(20), "the world is never saved");
        std::thread::sleep(Duration::from_millis(5));
    }
    computer.server.set_mode(Mode::Normal);
    write(&mut app, KEY);
    tap(&mut app, KeyCode::Enter);
    answered(&mut app);
    until(&mut app, Stage::Paused);
    assert_eq!(app.world().resource::<Homeland>().0.land.seed().0, 7, "the same world");
}

#[test]
fn a_key_can_be_entered_while_it_runs_and_there_is_a_way_back() {
    let folder = tempfile::tempdir().expect("a folder");
    let (_computer, client) = begun(80);
    let mut app = trying(&folder, &client);
    assert_eq!(stage(&app), Stage::Title);
    app.world_mut().resource_mut::<AboutOpen>().0 = true;
    (0..3).for_each(|_| app.update());
    press(&mut app, Words::LicenceEnterKey);
    until(&mut app, Stage::Locked);
    assert!(!app.world().resource::<AboutOpen>().0);
    (0..3).for_each(|_| app.update());
    write(&mut app, "BRN-NONSENSE");
    tap(&mut app, KeyCode::Enter);
    answered(&mut app);
    assert_eq!(seen(&app).said, Some(Notice::InvalidKey));
    tap(&mut app, KeyCode::Escape);
    until(&mut app, Stage::Title);
    (0..3).for_each(|_| app.update());
    assert_eq!(seen(&app).said, None, "the mistyped key is forgotten");

    press(&mut app, Words::LicenceEnterKey);
    until(&mut app, Stage::Locked);
    (0..3).for_each(|_| app.update());
    press(&mut app, Words::Back);
    until(&mut app, Stage::Title);
    (0..3).for_each(|_| app.update());

    press(&mut app, Words::LicenceEnterKey);
    until(&mut app, Stage::Locked);
    (0..3).for_each(|_| app.update());
    write(&mut app, KEY);
    tap(&mut app, KeyCode::Enter);
    answered(&mut app);
    until(&mut app, Stage::Title);
    (0..3).for_each(|_| app.update());
    assert_eq!(seen(&app).trial, None);
    assert!(!says(&mut app, Words::LicenceEnterKey), "nothing is left of the trial");
}

#[test]
fn a_virtual_machine_says_why_there_is_none() {
    let folder = tempfile::tempdir().expect("a folder");
    let licence = Some(FakeLicence::new().client());
    let launch = Launch { licence, in_virtual_machine: true, ..Launch::default() };
    let mut app = start_with(&folder, launch);
    assert_eq!(seen(&app).said, Some(Notice::NoTrialHere));
    assert!(says(&mut app, Words::LicenceTrialNotHere));
}
