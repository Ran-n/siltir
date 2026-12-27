//! Starts the game.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowMode};
use siltir::{Launch, game};
use siltir_storage::Storage;

fn main() -> AppExit {
    let Some(storage) = Storage::of_this_user() else {
        bevy::log::error!("the system names no folder to keep worlds in");
        return AppExit::error();
    };
    let window = Window {
        title: "Siltir".to_owned(),
        mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
        present_mode: PresentMode::AutoVsync,
        ..Window::default()
    };
    let engine = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window),
        // The world is saved first, so the game itself decides when to close.
        close_when_requested: false,
        ..WindowPlugin::default()
    });
    game(engine, Launch::from_storage(storage)).run()
}
