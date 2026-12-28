/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 20:02:56.283556
+ Revised: 	2026/12/28 21:48:17.116733
*/

//! The window itself: it is shown once the first screen is drawn, F2 saves a picture, and F11 switches
//! full screen.

use crate::keeper::Keeper;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::tasks::{IoTaskPool, Task, block_on};
use bevy::window::{PrimaryWindow, WindowMode};
use siltir_language::Text as Words;
use siltir_ui_screen::Notice;
use std::path::PathBuf;

/// The variable that opens the game with an empty window. The installer's test sets it on computers without a
/// graphics card.
pub const NO_DRAWING: &str = "SILTIR_NO_DRAWING";

/// The whole screen, without changing its resolution.
pub const FULL_SCREEN: WindowMode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);

/// Frames drawn with every picture in place before the window is shown. Windows paints an empty window
/// white, words get their language a frame after they appear, and drawing runs behind the game.
const UNSEEN_FRAMES: u32 = 6;
/// The window is shown after this many frames even if a picture never loads.
const LONGEST_WAIT: u32 = 120;

/// Shows the window once there is something in it, and answers F2 and F11 wherever one is in the game.
pub struct WindowPlugin;

impl Plugin for WindowPlugin {
    fn build(&self, app: &mut App) {
        let pressed = |key: KeyCode| move |keys: Res<ButtonInput<KeyCode>>| keys.just_pressed(key);
        app.add_systems(Update, take_picture.run_if(pressed(KeyCode::F2)));
        app.init_resource::<Packing>();
        app.add_systems(Update, tell_of_pictures);
        app.add_systems(Update, switch_full_screen.run_if(pressed(KeyCode::F11)));
        app.insert_resource(Unseen { frames: UNSEEN_FRAMES, at_most: LONGEST_WAIT });
        // The engine tells Windows in `Last`. Were it told a frame later, that frame would never come: a hidden
        // window that is meant to be seen gets no more updates.
        app.add_systems(PostUpdate, show.run_if(resource_exists::<Unseen>));
    }
}

/// Frames still to draw before the window is shown. Gone once it is.
#[derive(Resource)]
pub struct Unseen {
    frames: u32,
    at_most: u32,
}

fn show(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut unseen: ResMut<Unseen>,
    (pictures, images): (Query<&ImageNode>, Res<Assets<Image>>),
    mut commands: Commands,
) {
    if pictures.iter().all(|picture| images.contains(&picture.image)) {
        unseen.frames = unseen.frames.saturating_sub(1);
    }
    unseen.at_most = unseen.at_most.saturating_sub(1);
    if unseen.frames == 0 || unseen.at_most == 0 {
        window.visible = true;
        commands.remove_resource::<Unseen>();
    }
}

/// Pictures that are being written behind the game.
#[derive(Resource, Default)]
struct Packing(Vec<Task<Result<(), String>>>);

fn tell_of_pictures(mut packing: ResMut<Packing>, mut notices: MessageWriter<Notice>) {
    let done = packing.bypass_change_detection().0.extract_if(.., |one| one.is_finished());
    for written in done {
        let told = block_on(written);
        if let Err(error) = &told {
            error!("the picture could not be saved: {error}");
        }
        let words = if told.is_ok() { Words::PictureSaved } else { Words::PictureFailed };
        notices.write(Notice(words));
    }
}

fn switch_full_screen(mut window: Single<&mut Window, With<PrimaryWindow>>, keeper: Res<Keeper>) {
    let in_window = window.mode == WindowMode::Windowed;
    window.mode = if in_window { FULL_SCREEN } else { WindowMode::Windowed };
    keeper.remember_window(window.mode);
}

fn take_picture(keeper: Res<Keeper>, mut commands: Commands) {
    let Some(path) = keeper.fresh_picture() else { return };
    commands.spawn(Screenshot::primary_window()).observe(
        move |taken: On<ScreenshotCaptured>, mut packing: ResMut<Packing>| {
            packing.0.push(save_in_background(taken.image.clone(), path.clone()));
        },
    );
}

/// Packing a picture takes long enough to make the game stutter.
fn save_in_background(image: Image, path: PathBuf) -> Task<Result<(), String>> {
    let save = async move {
        let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
        folder.map_err(|error| error.to_string())?;
        let picture = image.try_into_dynamic().map_err(|error| error.to_string())?;
        picture.to_rgb8().save(&path).map_err(|error| error.to_string())
    };
    IoTaskPool::get().spawn(save)
}
