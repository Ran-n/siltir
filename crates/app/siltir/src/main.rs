/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.338791
+ Revised: 	2026/12/28 19:51:04.774888
*/

//! Starts the game.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::app::AppExit;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::WgpuSettings;
use bevy::window::{PresentMode, WindowMode};
use siltir::pace::PacePlugin;
use siltir::trouble::{Trouble, tell};
use siltir::updating::{AutomaticChecks, replace_installed, services, start_up_chores};
use siltir::window::{FULL_SCREEN, NO_DRAWING};
use siltir::{Launch, game, journal, language_of};
use siltir_about::DISPLAY_NAME;
use siltir_desktop::{RunningMark, attach_parent_console};
use siltir_language::Text as Words;
use siltir_storage::{InstallerLanguage, Storage};
use siltir_ui_licence::Licensing;
use siltir_ui_update::{Restart, Updater};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::process::{ExitCode, Termination};
use std::time::Duration;

/// How long the game waits, once its window has closed, for a licence check under way.
const LAST_CHECK: Duration = Duration::from_secs(3);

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
    journal::note_panics();
    let me = std::env::var("USERNAME").unwrap_or_default();
    let launch =
        Launch::from_storage(storage.clone()).installed(InstallerLanguage::of_this_copy(), &me);
    let (settings, installed_in) = (launch.settings.clone(), launch.installed_in.clone());
    // A broken game says so instead of vanishing. Nothing of it is used after that.
    let played = catch_unwind(AssertUnwindSafe(|| run(launch, &storage)));
    let (exit, trouble) = played.unwrap_or_else(|_| {
        (AppExit::error(), Some(vec![Words::GameBroke, Words::WorldAsLastSaved]))
    });
    if let Some(words) = trouble {
        tell(&words, language_of(&settings, installed_in), &storage);
    }
    exit
}

/// Runs the game until it closes, and tells what went wrong if something did.
fn run(launch: Launch, storage: &Storage) -> (AppExit, Option<Vec<Words>>) {
    let cache = Storage::cache_of_this_user().unwrap_or_else(|| storage.folder().to_owned());
    let updates = services(&cache, AutomaticChecks::Allowed);
    start_up_chores(&updates);
    // Worlds kept somewhere else for a try leave the usual licence alone too.
    let licence = siltir_licence::client(Storage::chosen_folder().as_deref());
    let launch = Launch {
        updates: Some(updates),
        licence: Some(licence),
        in_virtual_machine: siltir_licence::is_virtual_machine(),
        ..launch
    };
    let windowed = launch.settings.read(|settings| settings.windowed);
    let window = Window {
        title: DISPLAY_NAME.to_owned(),
        mode: if windowed { WindowMode::Windowed } else { FULL_SCREEN },
        present_mode: PresentMode::AutoVsync,
        // `WindowPlugin` shows it once the first screen is drawn.
        visible: false,
        ..Window::default()
    };
    let log = LogPlugin { custom_layer: journal::layer, ..LogPlugin::default() };
    let engine = DefaultPlugins.set(drawing()).set(log).set(WindowPlugin {
        primary_window: Some(window),
        // The world is saved first, so the game itself decides when to close.
        close_when_requested: false,
        ..WindowPlugin::default()
    });
    let mut app = game(engine, launch);
    app.add_plugins(PacePlugin).add_systems(Last, journal::take_stock);
    let trouble = app.world().resource::<Trouble>().clone();
    let updater = app.world().get_non_send::<Updater>().cloned();
    let checks = app.world().get_resource::<Licensing>().map(Licensing::checks);
    let exit = app.run();
    if checks.is_some_and(|checks| !checks.stop(LAST_CHECK)) {
        bevy::log::warn!("a licence check is still under way and ends with the game");
    }
    if let Some(Restart::Failed(why)) = updater.map(|updater| updater.quit().finish()) {
        bevy::log::error!("the new version could not be started: {why}");
    }
    (exit, trouble.words())
}

fn drawing() -> RenderPlugin {
    if std::env::var_os(NO_DRAWING).is_none() {
        return RenderPlugin::default();
    }
    let nothing = WgpuSettings { backends: None, ..WgpuSettings::default() };
    RenderPlugin { render_creation: nothing.into(), ..RenderPlugin::default() }
}
