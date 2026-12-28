/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:16.348073
+ Revised: 	2026/12/28 02:18:30.990796
*/

//! Takes pictures of the running game without opening a window.
//!
//! `siltir-look <plan.json>` plays a list of scenes in one unsaved world and writes a picture of
//! each. See [`plan`] for what a scene can ask for.

mod house;
mod plan;
mod stage;
mod updates;

use bevy::app::{AppExit, ScheduleRunnerPlugin};
use bevy::prelude::*;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use siltir::{Launch, game};
use siltir_world::WorldSeed;
use std::time::Duration;

fn main() -> AppExit {
    let plan = std::env::args().nth(1).ok_or_else(|| "usage: siltir-look <plan.json>".to_owned());
    let plan = match plan.and_then(|path| plan::Plan::read(path.as_ref())) {
        Ok(plan) => plan,
        Err(error) => {
            eprintln!("{error}");
            return AppExit::error();
        }
    };
    let window = WindowPlugin {
        primary_window: None,
        exit_condition: ExitCondition::DontExit,
        ..WindowPlugin::default()
    };
    let engine = DefaultPlugins
        .set(window)
        .disable::<WinitPlugin>()
        .add(ScheduleRunnerPlugin::run_loop(Duration::ZERO));
    let launch = plan.seed.map(|seed| Launch::unsaved(WorldSeed(seed))).unwrap_or_default();
    let mut app = game(engine, launch);
    stage::build(&mut app, plan);
    app.run()
}
