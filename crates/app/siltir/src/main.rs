/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.338791
+ Revised: 	2026/12/27 21:36:41.159584
*/

//! Starts the game.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowMode};
use siltir::window::FULL_SCREEN;
use siltir::{Launch, game};
use siltir_storage::Storage;

fn main() -> AppExit {
    if std::env::args().any(|word| word == "--version") {
        println!("Siltir {}", env!("CARGO_PKG_VERSION"));
        return AppExit::Success;
    }
    let Some(storage) = Storage::of_this_user() else {
        bevy::log::error!("the system names no folder to keep worlds in");
        return AppExit::error();
    };
    let launch = Launch::from_storage(storage);
    let window = Window {
        title: "Siltir".to_owned(),
        mode: if launch.settings.windowed { WindowMode::Windowed } else { FULL_SCREEN },
        present_mode: PresentMode::AutoVsync,
        ..Window::default()
    };
    let engine = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window),
        // The world is saved first, so the game itself decides when to close.
        close_when_requested: false,
        ..WindowPlugin::default()
    });
    game(engine, launch).run()
}
