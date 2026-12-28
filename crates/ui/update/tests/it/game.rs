/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 02:18:25.030125
+ Revised: 	2026/12/28 03:14:03.646393
*/

//! The updater inside a running game: its buttons, and when it may close the game.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use siltir_language::Language;
use siltir_ui_screen::Errand;
use siltir_ui_shared::{Speech, Stage};
use siltir_ui_update::rules::CheckOrigin;
use siltir_ui_update::{Action, Banner, DrivePlugin, NewerWorldMet, Press, Showing};

use crate::support::{Rig, Serve, WAIT};

#[derive(Resource, Default)]
struct Asked(Vec<Errand>);

/// A game without screens, at a stage, with the rig's updater in it.
fn game(rig: &Rig, stage: Stage) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin));
    app.insert_state(stage);
    app.insert_resource(Speech(Language::English));
    app.add_message::<Errand>();
    app.init_resource::<Asked>();
    app.add_systems(PostUpdate, |mut heard: MessageReader<Errand>, mut all: ResMut<Asked>| {
        all.0.extend(heard.read().cloned());
    });
    app.insert_non_send(rig.updater.clone());
    app.add_plugins(DrivePlugin);
    app.update();
    app
}

fn press(app: &mut App, action: Action) {
    app.world_mut().write_message(Press(action));
    app.update();
}

fn banner(app: &App) -> Banner {
    app.world().resource::<Showing>().0.banner
}

/// Presses the button that installs an update, and lets it all happen.
fn install(rig: &Rig, stage: Stage) -> App {
    let mut app = game(rig, stage);
    press(&mut app, Action::CheckNow);
    rig.updater.wait_for_work(WAIT);
    press(&mut app, Action::Install);
    rig.updater.wait_for_work(WAIT);
    // Any press makes the updater look at its workers at once.
    press(&mut app, Action::Hide);
    assert_eq!(banner(&app), Banner::Installed);
    app
}

#[test]
fn an_installed_update_closes_the_game_from_a_menu() {
    for stage in [Stage::Title, Stage::Paused] {
        let app = install(&Rig::serving(Serve::Newer), stage);
        assert_eq!(app.world().resource::<Asked>().0, [Errand::Quit], "{stage:?}");
    }
}

#[test]
fn an_installed_update_waits_while_somebody_plays() {
    let rig = Rig::serving(Serve::Newer);
    let mut app = install(&rig, Stage::Playing);
    assert!(app.world().resource::<Asked>().0.is_empty());
    app.world_mut().resource_mut::<NextState<Stage>>().set(Stage::Paused);
    (0..3).for_each(|_| app.update());
    assert!(app.world().resource::<Asked>().0.is_empty(), "pausing is not leaving");
    app.world_mut().resource_mut::<NextState<Stage>>().set(Stage::Title);
    app.update();
    press(&mut app, Action::Hide);
    app.update();
    assert_eq!(app.world().resource::<Asked>().0, [Errand::Quit], "they left their world");
}

#[test]
fn a_restart_can_be_chosen_in_the_pause_menu() {
    let rig = Rig::serving(Serve::Newer);
    let mut app = install(&rig, Stage::Playing);
    app.world_mut().resource_mut::<NextState<Stage>>().set(Stage::Paused);
    app.update();
    press(&mut app, Action::RestartNow);
    app.update();
    assert_eq!(app.world().resource::<Asked>().0, [Errand::Quit]);
}

#[test]
fn a_newer_world_brings_back_an_offer_that_was_skipped() {
    let rig = Rig::serving(Serve::Newer);
    rig.updater.check(CheckOrigin::User);
    rig.updater.wait_for_work(WAIT);
    let mut app = game(&rig, Stage::Title);
    press(&mut app, Action::Skip);
    assert_eq!(banner(&app), Banner::Hidden);
    app.world_mut().write_message(NewerWorldMet);
    app.update();
    rig.updater.wait_for_work(WAIT);
    press(&mut app, Action::Cancel);
    assert_eq!(banner(&app), Banner::Offer);
}
