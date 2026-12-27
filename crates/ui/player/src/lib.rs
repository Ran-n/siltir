/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.134516
+ Revised: 	2026/12/28 00:20:42.650109
*/

//! The player on the screen: keys and mouse, the camera, the farmer and the tool in hand.

pub mod aim;
pub mod camera;
pub mod farmer;
pub mod figure;
pub mod keys;
pub mod obstacles;
pub mod reach;
pub mod tools;
pub mod walk;
pub mod work;

pub use camera::Eye;

use bevy::prelude::*;
use siltir_ui_shared::Me;

/// What happens to the player each frame, in order.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    Look,
    Aim,
    Work,
}

/// Lets a person walk, look and work.
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        let playing = resource_exists::<Me>;
        app.configure_sets(Update, (Step::Look, Step::Aim, Step::Work).chain().run_if(playing));
        keys::build(app);
        obstacles::build(app);
        walk::build(app);
        camera::build(app);
        aim::build(app);
        work::build(app);
        reach::build(app);
        farmer::build(app);
        tools::build(app);
    }
}
