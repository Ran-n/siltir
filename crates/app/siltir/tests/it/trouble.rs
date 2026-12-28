/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 19:50:58.355123
+ Revised: 	2026/12/28 19:50:58.355123
*/

//! What is left of a world when the graphics fail.

use crate::{ask, engine, run, until};
use bevy::app::{AppExit, SubApp};
use bevy::prelude::*;
use bevy::render::error_handler::ErrorType;
use bevy::render::pipelined_rendering::{PipelinedRenderingPlugin, RenderExtractApp};
use siltir::trouble::Trouble;
use siltir::{Launch, game};
use siltir_language::Text as Words;
use siltir_storage::Storage;
use siltir_ui_screen::Errand;
use siltir_ui_shared::{Me, Stage};

/// Set when the drawing thread is to break.
#[derive(Resource)]
struct Broken;

/// Stands in for the engine's drawing thread, and closes the game as the engine does once it broke.
struct Drawing;

impl Plugin for Drawing {
    fn build(&self, app: &mut App) {
        let mut thread = SubApp::new();
        thread.set_extract(|game, _| {
            if game.contains_resource::<Broken>() {
                game.write_message(AppExit::error());
            }
        });
        app.insert_sub_app(RenderExtractApp, thread);
    }
}

/// Plays a new world, breaks the graphics and checks that nothing is lost.
fn lose_the_graphics(fail: impl Fn(&mut App), why: Words) {
    let folder = tempfile::tempdir().expect("a folder");
    let engine = engine().disable::<PipelinedRenderingPlugin>().add(Drawing);
    let mut app = run(game(engine, Launch::from_storage(Storage::at(folder.path()))));
    ask(&mut app, Errand::Create { name: "Kept".into(), seed: "3".into() });
    until(&mut app, Stage::Playing);
    let feet = app.world().resource::<Me>().body.feet + Vec3::new(1.5, 0.0, 0.0);
    app.world_mut().resource_mut::<Me>().body.feet = feet;
    fail(&mut app);
    // The engine looks once after each frame, and there may be no other.
    app.update();
    assert!(app.should_exit().is_some_and(|exit| exit.is_error()), "it closes");
    let words = app.world().resource::<Trouble>().words();
    assert_eq!(words, Some(vec![why, Words::WorldIsSaved]));
    let saved = siltir_save::load(&Storage::at(folder.path()).worlds()[0]).expect("it opens");
    assert!(saved.feet.xz().distance(feet.xz()) < 0.5, "saved where the player was");
}

#[test]
fn a_full_graphics_card_costs_nothing_of_the_world() {
    let fail = |app: &mut App| app.world().resource::<Trouble>().note(ErrorType::OutOfMemory);
    lose_the_graphics(fail, Words::GraphicsFull);
}

#[test]
fn a_broken_drawing_thread_costs_nothing_of_the_world() {
    lose_the_graphics(|app| app.world_mut().insert_resource(Broken), Words::GraphicsFailed);
}
