/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:16.348073
+ Revised: 	2026/12/28 20:45:43.620830
*/

//! Takes pictures of the running game without opening a window.
//!
//! `siltir-look <plan.json>` plays a list of scenes in one unsaved world and writes a picture of
//! each. See [`plan`] for what a scene can ask for. For each it also tells how fast the game ran and what
//! the graphics card spent its time on.

mod house;
mod licence;
mod plan;
mod stage;
mod updates;

use bevy::app::{AppExit, PluginGroupBuilder, ScheduleRunnerPlugin};
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::window::{ExitCondition, PresentMode, WindowResolution};
use bevy::winit::{UpdateMode, WinitPlugin, WinitSettings};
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
    let engine = if plan.window { in_a_window(&plan) } else { without_a_window() };
    let launch = plan.seed.map(|seed| Launch::unsaved(WorldSeed(seed))).unwrap_or_default();
    let mut app = game(engine, launch);
    app.add_plugins(RenderDiagnosticsPlugin);
    stage::build(&mut app, plan);
    app.run()
}

fn without_a_window() -> PluginGroupBuilder {
    let window = WindowPlugin {
        primary_window: None,
        exit_condition: ExitCondition::DontExit,
        ..WindowPlugin::default()
    };
    DefaultPlugins
        .set(window)
        .disable::<WinitPlugin>()
        .add(ScheduleRunnerPlugin::run_loop(Duration::from_secs(1) / 60))
}

fn in_a_window(plan: &plan::Plan) -> PluginGroupBuilder {
    let window = Window {
        resolution: WindowResolution::new(plan.width, plan.height).with_scale_factor_override(1.0),
        present_mode: PresentMode::AutoVsync,
        decorations: false,
        focused: false,
        ..Window::default()
    };
    let window = WindowPlugin { primary_window: Some(window), ..WindowPlugin::default() };
    // It draws as often as the game does with its window in front.
    let always = WinitSettings {
        focused_mode: UpdateMode::Continuous,
        unfocused_mode: UpdateMode::Continuous,
    };
    DefaultPlugins.set(window).add(move |app: &mut App| {
        app.insert_resource(always.clone());
        app.add_systems(Last, || std::thread::sleep(Duration::from_millis(8)));
    })
}
