/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 02:18:08.874860
+ Revised: 	2026/12/28 18:00:31.119004
*/

//! The page about the game and the strip about updates, pressed as a player presses them.

use super::{ask, key, start, until};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_language::Text as Words;
use siltir_storage::Storage;
use siltir_ui_screen::{Errand, Worlds};
use siltir_ui_shared::{AboutOpen, ListOpen, Speech, Stage};
use siltir_ui_update::{Banner, Papers, Press, Seen, Showing};
use std::sync::{Arc, Mutex};

/// Every text that is laid out, with the thing it is on.
pub fn texts(app: &mut App) -> Vec<(String, Entity)> {
    let mut all = app.world_mut().query::<(&Text, &ChildOf)>();
    all.iter(app.world()).map(|(text, on)| (text.0.clone(), on.parent())).collect()
}

pub fn says(app: &mut App, words: Words) -> bool {
    let text = app.world().resource::<Speech>().say(words).to_owned();
    texts(app).iter().any(|(said, _)| *said == text)
}

/// Presses the last button laid out that says something.
pub fn press(app: &mut App, words: Words) {
    let text = app.world().resource::<Speech>().say(words).to_owned();
    let found = texts(app).into_iter().rfind(|(said, _)| *said == text);
    let (_, entity) = found.unwrap_or_else(|| panic!("nothing says {text}"));
    app.world_mut().trigger(Activate { entity });
    (0..3).for_each(|_| app.update());
}

fn escape(app: &mut App) {
    key(app, KeyCode::Escape, ButtonState::Pressed);
    key(app, KeyCode::Escape, ButtonState::Released);
    (0..2).for_each(|_| app.update());
}

fn game_in(folder: &tempfile::TempDir) -> App {
    start(Storage::at(folder.path()))
}

#[test]
fn escape_closes_only_the_page_about_the_game() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = game_in(&folder);
    press(&mut app, Words::About);
    assert!(says(&mut app, Words::Tagline));
    escape(&mut app);
    assert!(!says(&mut app, Words::Tagline));

    ask(&mut app, Errand::Create { name: "About".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    escape(&mut app);
    until(&mut app, Stage::Paused);
    press(&mut app, Words::About);
    assert!(says(&mut app, Words::Tagline));
    escape(&mut app);
    assert!(!app.world().resource::<AboutOpen>().0);
    assert_eq!(*app.world().resource::<State<Stage>>().get(), Stage::Paused, "the menu stays");
}

#[test]
fn links_open_their_page_and_the_licences_as_a_file() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = game_in(&folder);
    let opened = Arc::new(Mutex::new(Vec::new()));
    let list = opened.clone();
    app.world_mut().resource_mut::<Papers>().open = Arc::new(move |what| {
        list.lock().expect("the list").push(what.to_owned());
        Ok(())
    });
    press(&mut app, Words::About);
    press(&mut app, Words::SourceCode);
    press(&mut app, Words::ThirdPartyLicences);
    let opened = opened.lock().expect("the list").clone();
    assert_eq!(opened[0], "https://github.com/Ran-n/siltir");
    let licences = std::fs::read_to_string(&opened[1]).expect("a file to read");
    assert!(licences.contains("bevy"));
}

#[test]
fn what_cannot_be_opened_is_said() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = game_in(&folder);
    app.world_mut().resource_mut::<Papers>().open =
        Arc::new(|_| Err(std::io::Error::other("nothing opens it")));
    press(&mut app, Words::About);
    press(&mut app, Words::SourceCode);
    assert!(says(&mut app, Words::NotOpened));
}

#[test]
fn an_offer_shows_in_the_menus_and_never_over_the_world() {
    #[derive(Resource, Default)]
    struct Pressed(Vec<Press>);
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = game_in(&folder);
    app.init_resource::<Pressed>();
    app.add_systems(Update, |mut heard: MessageReader<Press>, mut all: ResMut<Pressed>| {
        all.0.extend(heard.read());
    });
    let text = "A new version".to_owned();
    app.insert_resource(Showing(Seen {
        banner: Banner::Offer,
        banner_text: text.clone(),
        ..Seen::default()
    }));
    (0..2).for_each(|_| app.update());
    let seen = |app: &mut App| {
        let mut all = app.world_mut().query::<(&Text, &InheritedVisibility)>();
        all.iter(app.world()).any(|(said, sight)| said.0 == text && sight.get())
    };
    assert!(seen(&mut app), "on the start screen");
    press(&mut app, Words::SkipVersion);
    let pressed = &app.world().resource::<Pressed>().0;
    assert_eq!(pressed[..], [Press(siltir_ui_update::Action::Skip)]);

    ask(&mut app, Errand::Create { name: "Offer".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    app.update();
    assert!(!seen(&mut app), "not while playing");
    escape(&mut app);
    until(&mut app, Stage::Paused);
    app.update();
    assert!(seen(&mut app), "in the pause menu");
}

#[test]
fn a_world_of_a_newer_version_says_so() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = game_in(&folder);
    ask(&mut app, Errand::Create { name: "Later".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    ask(&mut app, Errand::Leave);
    until(&mut app, Stage::Title);
    app.update();
    let world = app.world().resource::<Worlds>().0[0].folder.clone();
    let heading = world.join("world.json");
    let text = std::fs::read_to_string(&heading).expect("a heading");
    let (before, after) = text.split_once("\"format\":").expect("it names its format");
    let (_, after) = after.split_once(',').expect("more follows");
    std::fs::write(&heading, format!("{before}\"format\":999,{after}")).expect("it writes");

    let mut again = game_in(&folder);
    // Read, then listed, then worded.
    (0..4).for_each(|_| again.update());
    assert_eq!(again.world().resource::<Worlds>().0[0].told, Err(Words::WorldTooNew));
    assert!(says(&mut again, Words::WorldTooNew));
}

#[test]
fn escape_closes_the_list_of_languages_before_the_menu() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = game_in(&folder);
    ask(&mut app, Errand::Create { name: "Lists".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    escape(&mut app);
    until(&mut app, Stage::Paused);
    let name = app.world().resource::<Speech>().0.own_name();
    // The flag of the pause menu has the name beside it; the rows of the lists have it too.
    let flags = texts(&mut app).into_iter().filter(|(said, _)| said == name);
    for (_, entity) in flags.collect::<Vec<_>>() {
        app.world_mut().trigger(Activate { entity });
        app.update();
        if app.world().resource::<ListOpen>().0 {
            break;
        }
    }
    assert!(app.world().resource::<ListOpen>().0, "the list opened");
    escape(&mut app);
    assert!(!app.world().resource::<ListOpen>().0);
    assert_eq!(*app.world().resource::<State<Stage>>().get(), Stage::Paused, "the menu stays");
}

#[test]
fn closing_without_room_to_save_takes_a_second_try() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = game_in(&folder);
    ask(&mut app, Errand::Create { name: "Full".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    // The disk refuses: a folder is in the way of the file.
    let blocked = folder.path().join("worlds/world-1/world.new");
    std::fs::create_dir(&blocked).expect("it is made");
    let leaves = |app: &mut App| {
        ask(app, Errand::Quit);
        (0..3).any(|_| {
            let exits = app.should_exit().is_some();
            app.update();
            exits
        })
    };
    assert!(!leaves(&mut app), "the first time it stays");
    assert!(says(&mut app, Words::CloseUnsaved));
    assert!(leaves(&mut app), "the second time it goes");
}

#[test]
fn a_world_open_in_another_game_is_refused() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = game_in(&folder);
    ask(&mut app, Errand::Create { name: "Shared".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    let mut other = game_in(&folder);
    other.update();
    let world = other.world().resource::<Worlds>().0[0].folder.clone();
    ask(&mut other, Errand::Open(world.clone()));
    (0..5).for_each(|_| other.update());
    assert_eq!(*other.world().resource::<State<Stage>>().get(), Stage::Title);
    ask(&mut app, Errand::Leave);
    until(&mut app, Stage::Title);
    ask(&mut other, Errand::Open(world));
    until(&mut other, Stage::Playing);
}
