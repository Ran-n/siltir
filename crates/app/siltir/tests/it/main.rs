/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.431420
+ Revised: 	2026/12/27 19:49:06.431420
*/

//! Plays the whole game without a window or a graphics card.

use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::WgpuSettings;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use siltir::{Launch, game};
use siltir_storage::Storage;
use siltir_ui_screen::{Errand, Worlds};
use siltir_ui_shared::{Homeland, Look, Me, Stage};
use siltir_world::WorldSeed;
use std::time::{Duration, Instant};

fn start(storage: Storage) -> App {
    let unseen = WgpuSettings { backends: None, ..default() };
    let engine = DefaultPlugins
        .set(RenderPlugin { render_creation: unseen.into(), ..default() })
        .set(WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            ..default()
        })
        .disable::<WinitPlugin>();
    let mut app = game(engine, Launch::from_storage(storage));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// Runs the game until it gets to a stage.
fn until(app: &mut App, stage: Stage) {
    let since = Instant::now();
    while *app.world().resource::<State<Stage>>().get() != stage {
        app.update();
        assert!(since.elapsed() < Duration::from_mins(2), "it never gets to {stage:?}");
    }
}

fn ask(app: &mut App, errand: Errand) {
    app.world_mut().write_message(errand);
    app.update();
}

fn worlds(app: &App) -> Vec<(String, u32)> {
    let worlds = app.world().resource::<Worlds>();
    worlds.0.iter().map(|line| line.told.clone().expect("it can be read")).collect()
}

#[test]
fn a_world_is_created_left_and_opened_again() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    assert!(worlds(&app).is_empty());
    ask(&mut app, Errand::Create { name: "Río".into(), seed: "42".into() });
    until(&mut app, Stage::Playing);
    assert_eq!(app.world().resource::<Homeland>().0.land.seed(), WorldSeed(42));

    app.world_mut().resource_mut::<Me>().body.feet.x += 3.0;
    let left_at = app.world().resource::<Me>().body.feet.xz();
    ask(&mut app, Errand::Leave);
    until(&mut app, Stage::Title);
    app.update();
    assert_eq!(worlds(&app), [("Río".to_owned(), 1)]);
    assert!(!app.world().contains_resource::<Homeland>(), "no world is open");

    let saved = app.world().resource::<Worlds>().0[0].folder.clone();
    ask(&mut app, Errand::Open(saved));
    until(&mut app, Stage::Playing);
    let back_at = app.world().resource::<Me>().body.feet.xz();
    assert!(back_at.distance(left_at) < 0.5, "{back_at} and not {left_at}");
}

#[test]
fn the_look_changes_while_playing_and_is_remembered() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    ask(&mut app, Errand::Create { name: "One".into(), seed: String::new() });
    until(&mut app, Stage::Playing);
    let other = *Look::ALL
        .iter()
        .find(|look| **look != *app.world().resource::<Look>())
        .expect("there are two looks");
    app.insert_resource(other);
    app.update();
    until(&mut app, Stage::Growing);
    until(&mut app, Stage::Playing);
    let again = start(Storage::at(folder.path()));
    assert_eq!(*again.world().resource::<Look>(), other);
}
