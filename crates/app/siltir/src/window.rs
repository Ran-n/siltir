/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 20:02:56.283556
+ Revised: 	2026/12/27 21:36:44.092661
*/

//! The keys that concern the whole window: F2 saves a picture, and F11 switches full screen.

use crate::keeper::Keeper;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::tasks::IoTaskPool;
use bevy::window::{PrimaryWindow, WindowMode};
use siltir_language::Text as Words;
use siltir_ui_screen::Notice;
use std::path::PathBuf;

/// The whole screen, without changing its resolution.
pub const FULL_SCREEN: WindowMode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);

/// Answers F2 and F11, wherever one is in the game.
pub struct WindowPlugin;

impl Plugin for WindowPlugin {
    fn build(&self, app: &mut App) {
        let pressed = |key: KeyCode| move |keys: Res<ButtonInput<KeyCode>>| keys.just_pressed(key);
        app.add_systems(Update, take_picture.run_if(pressed(KeyCode::F2)));
        app.add_systems(Update, switch_full_screen.run_if(pressed(KeyCode::F11)));
    }
}

fn switch_full_screen(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut keeper: ResMut<Keeper>,
) {
    let in_window = window.mode == WindowMode::Windowed;
    window.mode = if in_window { FULL_SCREEN } else { WindowMode::Windowed };
    keeper.remember_window(window.mode);
}

fn take_picture(keeper: Res<Keeper>, mut commands: Commands) {
    let Some(path) = keeper.fresh_picture() else { return };
    commands.spawn(Screenshot::primary_window()).observe(
        move |taken: On<ScreenshotCaptured>, mut notices: MessageWriter<Notice>| {
            save_in_background(taken.image.clone(), path.clone());
            notices.write(Notice(Words::PictureSaved));
        },
    );
}

/// Packing a picture takes long enough to make the game stutter.
fn save_in_background(image: Image, path: PathBuf) {
    let save = async move {
        let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
        let saved = folder.map_err(|error| error.to_string()).and_then(|()| {
            let picture = image.try_into_dynamic().map_err(|error| error.to_string())?;
            picture.to_rgb8().save(&path).map_err(|error| error.to_string())
        });
        match saved {
            Ok(()) => info!("a picture was saved as {}", path.display()),
            Err(error) => error!("the picture could not be saved: {error}"),
        }
    };
    IoTaskPool::get().spawn(save).detach();
}
