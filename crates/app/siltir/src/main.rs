/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.338791
+ Revised: 	2026/12/28 08:20:16.824678
*/

//! Starts the game.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::WgpuSettings;
use bevy::window::{PresentMode, WindowMode};
use siltir::updating::{AutomaticChecks, replace_installed, services, start_up_chores};
use siltir::window::FULL_SCREEN;
use siltir::{Launch, game};
use siltir_about::DISPLAY_NAME;
use siltir_desktop::{RunningMark, attach_parent_console};
use siltir_storage::Storage;
use siltir_ui_update::{Restart, Updater};
use std::path::PathBuf;
use std::process::{ExitCode, Termination};

/// The variable that opens the game with an empty window. The installer's test sets it on computers without a
/// graphics card.
const NO_DRAWING: &str = "SILTIR_NO_DRAWING";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match words.first().map(String::as_str) {
        Some("--version") => {
            attach_parent_console();
            println!("{DISPLAY_NAME} {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        // The updater's run with administrator rights, before any window or world.
        Some(word) if word == siltir_update::REPLACE_FLAG => {
            replace_installed(words.get(1).map(PathBuf::from))
        }
        _ => play().report(),
    }
}

fn play() -> AppExit {
    // The installer looks for this mark, so it is held until the process ends.
    let _mark = RunningMark::hold();
    let Some(storage) = Storage::of_this_user() else {
        bevy::log::error!("the system names no folder to keep worlds in");
        return AppExit::error();
    };
    let cache = Storage::cache_of_this_user().unwrap_or_else(|| storage.folder().to_owned());
    let updates = services(&cache, AutomaticChecks::Allowed);
    start_up_chores(&updates);
    let launch = Launch { updates: Some(updates), ..Launch::from_storage(storage) };
    let windowed = launch.settings.read(|settings| settings.windowed);
    let window = Window {
        title: DISPLAY_NAME.to_owned(),
        mode: if windowed { WindowMode::Windowed } else { FULL_SCREEN },
        present_mode: PresentMode::AutoVsync,
        // `WindowPlugin` shows it once the first screen is drawn.
        visible: false,
        ..Window::default()
    };
    let engine = DefaultPlugins.set(drawing()).set(WindowPlugin {
        primary_window: Some(window),
        // The world is saved first, so the game itself decides when to close.
        close_when_requested: false,
        ..WindowPlugin::default()
    });
    let mut app = game(engine, launch);
    let updater = app.world().get_non_send::<Updater>().cloned();
    let exit = app.run();
    if let Some(Restart::Failed(why)) = updater.map(|updater| updater.quit().finish()) {
        bevy::log::error!("the new version could not be started: {why}");
    }
    exit
}

fn drawing() -> RenderPlugin {
    if std::env::var_os(NO_DRAWING).is_none() {
        return RenderPlugin::default();
    }
    let nothing = WgpuSettings { backends: None, ..WgpuSettings::default() };
    RenderPlugin { render_creation: nothing.into(), ..RenderPlugin::default() }
}
