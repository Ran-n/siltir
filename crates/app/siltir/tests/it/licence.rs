/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:19.447531
+ Revised: 	2026/12/29 11:13:03.319989
*/

//! The whole game without a licence, against a licence server in memory.

use super::about::{press, says};
use super::{ask, engine, key, until};
use bevy::ecs::system::RunSystemOnce;
use bevy::input::ButtonState;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use siltir::{Launch, game};
use siltir_language::Text as Words;
use siltir_licence::Notice;
use siltir_licence::test_support::{FakeLicence, KEY, Mode, days};
use siltir_storage::Storage;
use siltir_ui_licence::{Ask, KeyField, Licensing, Seen};
use siltir_ui_screen::{Errand, Worlds};
use siltir_ui_shared::{AboutOpen, Homeland, Stage};
use std::time::{Duration, Instant};

fn start(folder: &tempfile::TempDir, computer: &FakeLicence) -> App {
    start_with(folder, Launch { licence: Some(computer.client()), ..Launch::default() })
}

/// Opens the game on a folder, with the licence of `launch`.
pub fn start_with(folder: &tempfile::TempDir, launch: Launch) -> App {
    let Launch { licence, in_virtual_machine, .. } = launch;
    let launch =
        Launch { licence, in_virtual_machine, ..Launch::from_storage(Storage::at(folder.path())) };
    let mut app = game(engine(), launch);
    app.finish();
    app.cleanup();
    (0..4).for_each(|_| app.update());
    app
}

pub fn stage(app: &App) -> Stage {
    *app.world().resource::<State<Stage>>().get()
}

pub fn seen(app: &App) -> Seen {
    app.world().resource::<Seen>().clone()
}

/// Runs the game until the licence server has answered.
pub fn answered(app: &mut App) {
    let since = Instant::now();
    app.update();
    while seen(app).busy {
        app.update();
        assert!(since.elapsed() < Duration::from_secs(20), "it never answers");
        std::thread::sleep(Duration::from_millis(2));
    }
    (0..4).for_each(|_| app.update());
}

/// Types into the field that has the keys.
pub fn write(app: &mut App, text: &str) {
    let entity = app.world().resource::<InputFocus>().get().expect("the field has the keys");
    let mut field = app.world_mut().get_mut::<EditableText>(entity).expect("it is the field");
    field.queue_edit(bevy::text::TextEdit::Insert(text.into()));
    (0..2).for_each(|_| app.update());
}

fn typed(app: &mut App) -> String {
    let read = |field: Single<&EditableText, With<KeyField>>| field.value().to_string();
    app.world_mut().run_system_once(read).expect("the field is there")
}

/// Waits for the look at the saved licence, which is taken once a second.
pub fn until_locked(app: &mut App) {
    let since = Instant::now();
    while !seen(app).locked {
        app.update();
        assert!(since.elapsed() < Duration::from_secs(20), "it is never seen");
        std::thread::sleep(Duration::from_millis(2));
    }
    (0..3).for_each(|_| app.update());
}

#[test]
fn without_a_key_nothing_can_be_played() {
    let folder = tempfile::tempdir().expect("a folder");
    let computer = FakeLicence::new();
    let mut app = start(&folder, &computer);
    assert_eq!(stage(&app), Stage::Locked);
    assert!(says(&mut app, Words::LicenceAskForKey));
    assert!(!says(&mut app, Words::NewWorld), "the start screen is not there");
    let create = Errand::Create { name: "No".into(), seed: String::new() };
    for errand in [create, Errand::Open(folder.path().join("worlds/none")), Errand::Leave] {
        ask(&mut app, errand);
        (0..5).for_each(|_| app.update());
        assert_eq!(stage(&app), Stage::Locked);
        assert!(!app.world().contains_resource::<Homeland>());
    }
    // Whatever another part of the game chooses, the lock has the last word.
    app.add_systems(Update, |mut next: ResMut<NextState<Stage>>| next.set(Stage::Playing));
    (0..3).for_each(|_| app.update());
    assert_eq!(stage(&app), Stage::Locked, "nothing gets past the lock");
    assert!(Storage::at(folder.path()).worlds().is_empty());
}

#[test]
fn a_wrong_key_can_be_put_right_and_the_right_one_opens_the_game() {
    let folder = tempfile::tempdir().expect("a folder");
    let computer = FakeLicence::new();
    let mut app = start(&folder, &computer);
    write(&mut app, "brn-nonsense");
    assert_eq!(typed(&mut app), "BRN-NONSENSE", "keys are written in capitals");
    press(&mut app, Words::LicenceActivate);
    answered(&mut app);
    assert_eq!(seen(&app).said, Some(Notice::InvalidKey));
    assert_eq!(computer.server.calls.load(std::sync::atomic::Ordering::SeqCst), 0, "not sent");
    assert_eq!(typed(&mut app), "BRN-NONSENSE", "it can be put right");

    app.world_mut().resource_mut::<AboutOpen>().0 = true;
    app.update();
    key(&mut app, KeyCode::Enter, ButtonState::Pressed);
    key(&mut app, KeyCode::Enter, ButtonState::Released);
    assert!(!seen(&app).busy, "the page about the game lies over the field");
    app.world_mut().resource_mut::<AboutOpen>().0 = false;
    app.update();

    let entity = app.world().resource::<InputFocus>().get().expect("the field has the keys");
    app.world_mut().get_mut::<EditableText>(entity).expect("it is the field").clear();
    write(&mut app, KEY);
    key(&mut app, KeyCode::Enter, ButtonState::Pressed);
    answered(&mut app);
    until(&mut app, Stage::Title);
    (0..3).for_each(|_| app.update());
    assert!(says(&mut app, Words::NewWorld));
    assert!(!says(&mut app, Words::LicenceTitle), "the screen is gone");
    press(&mut app, Words::About);
    assert!(says(&mut app, Words::Licence));
    assert_eq!(stage(&start(&folder, &computer)), Stage::Title, "the next start asks nothing");
}

#[test]
fn a_licence_that_stops_holding_locks_the_open_world_and_gives_it_back() {
    let folder = tempfile::tempdir().expect("a folder");
    let computer = FakeLicence::activated();
    let mut app = start(&folder, &computer);
    assert_eq!(stage(&app), Stage::Title);
    ask(&mut app, Errand::Create { name: "Mine".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    let hour = |app: &App| app.world().resource::<Homeland>().0.clock.seconds();
    computer.server.set_mode(Mode::Offline);
    computer.advance(days(31));
    until_locked(&mut app);
    assert_eq!(stage(&app), Stage::Locked);
    assert!(says(&mut app, Words::LicenceNeedsCheck));
    let stopped = hour(&app);
    key(&mut app, KeyCode::Escape, ButtonState::Pressed);
    key(&mut app, KeyCode::Escape, ButtonState::Released);
    (0..5).for_each(|_| app.update());
    assert_eq!(stage(&app), Stage::Locked);
    assert!((hour(&app) - stopped).abs() < 1e-9, "time stands still");

    press(&mut app, Words::LicenceCheck);
    answered(&mut app);
    assert_eq!(seen(&app).said, Some(Notice::NotConfirmed));
    computer.server.set_mode(Mode::Normal);
    press(&mut app, Words::LicenceCheck);
    answered(&mut app);
    until(&mut app, Stage::Paused);
    assert_eq!(app.world().resource::<Homeland>().0.land.seed().0, 7, "the same world");
    key(&mut app, KeyCode::Escape, ButtonState::Pressed);
    until(&mut app, Stage::Playing);
    app.update();
    assert!(hour(&app) > stopped, "it goes on");
    ask(&mut app, Errand::Leave);
    until(&mut app, Stage::Title);
    app.update();
    assert_eq!(app.world().resource::<Worlds>().0.len(), 1);
}

#[test]
fn a_world_that_was_still_growing_grows_once_there_is_a_licence() {
    let folder = tempfile::tempdir().expect("a folder");
    let computer = FakeLicence::activated();
    let mut app = start(&folder, &computer);
    ask(&mut app, Errand::Create { name: "Early".into(), seed: "7".into() });
    until(&mut app, Stage::Growing);
    computer.server.set_mode(Mode::Refuse("licence_revoked", 403));
    app.world_mut().write_message(Ask::Check);
    answered(&mut app);
    // A small world could have grown meanwhile; the lock comes down all the same.
    assert_eq!(stage(&app), Stage::Locked);
    assert!(!seen(&app).can_check, "only a new key helps");
    computer.server.set_mode(Mode::Normal);
    app.world_mut().write_message(Ask::Activate(KEY.into()));
    answered(&mut app);
    let since = Instant::now();
    while !matches!(stage(&app), Stage::Playing | Stage::Paused) {
        app.update();
        assert!(since.elapsed() < Duration::from_mins(10), "it never grows");
        std::thread::sleep(Duration::from_millis(4));
    }
}

#[test]
fn a_request_that_breaks_leaves_the_screen_working() {
    let folder = tempfile::tempdir().expect("a folder");
    let computer = FakeLicence::new();
    let mut app = start(&folder, &computer);
    computer.server.set_mode(Mode::Broken);
    app.world_mut().write_message(Ask::Activate(KEY.into()));
    answered(&mut app);
    assert_eq!(seen(&app).said, Some(Notice::NotConfirmed));
    computer.server.set_mode(Mode::Normal);
    app.world_mut().write_message(Ask::Activate(KEY.into()));
    answered(&mut app);
    until(&mut app, Stage::Title);
}

/// What the tests in memory can't show: the real server, and the file only this account can read.
#[test]
#[ignore = "asks clavren.breren.com, with the test key in SILTIR_LICENCE_TEST_KEY"]
fn the_real_server_opens_the_game_for_the_next_start_too() {
    let folder = tempfile::tempdir().expect("a folder");
    let real = || Some(siltir_licence::client(Some(folder.path())));
    let open = || start_with(&folder, Launch { licence: real(), ..Launch::default() });
    let mut app = open();
    assert_eq!(stage(&app), Stage::Locked);
    let mine = std::env::var("SILTIR_LICENCE_TEST_KEY").expect("the variable holds the test key");
    write(&mut app, &mine);
    press(&mut app, Words::LicenceActivate);
    answered(&mut app);
    until(&mut app, Stage::Title);
    let checks = app.world().resource::<Licensing>().checks();
    assert!(checks.stop(Duration::from_secs(60)));
    drop(app);
    let kept = std::fs::read(folder.path().join("licence.dat")).expect("it is saved");
    assert!(!String::from_utf8_lossy(&kept).contains(&mine), "the key can't be read in it");
    assert_eq!(stage(&open()), Stage::Title);
}

/// The game was told to end.
#[derive(Resource)]
struct Left;

#[test]
fn a_game_without_a_licence_still_closes_and_the_check_stops_with_it() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(&folder, &FakeLicence::new());
    let checks = app.world().resource::<Licensing>().checks();
    // The message lives for two frames, and the press runs a few.
    app.add_systems(Last, |mut left: MessageReader<AppExit>, mut commands: Commands| {
        if left.read().next().is_some() {
            commands.insert_resource(Left);
        }
    });
    press(&mut app, Words::Quit);
    assert!(app.world().contains_resource::<Left>());
    assert!(checks.stop(Duration::from_secs(10)));
    assert!(checks.stop(Duration::ZERO), "a second time there is nothing to stop");
}
