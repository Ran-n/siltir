/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:46:01.942197
+ Revised: 	2026/12/28 19:51:04.927698
*/

//! How many pictures are drawn each second. Without a limit a fast screen keeps the graphics card at full
//! power, even behind a menu.

use crate::window::Unseen;
use bevy::prelude::*;
use siltir_ui_shared::Stage;
use std::time::{Duration, Instant};

const PLAYING: u32 = 60;
/// The land grows a little with each frame, and somebody is waiting for it.
const GROWING: u32 = 120;
/// Behind a menu the world stands still.
const PAUSED: u32 = 30;
/// Nobody plays while another window is in front.
const AWAY: u32 = 10;

/// Keeps to these limits, by waiting at the end of each frame.
pub struct PacePlugin;

impl Plugin for PacePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, wait);
    }
}

/// Whether the game's window is the one in front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attention {
    Here,
    Elsewhere,
}

/// The most pictures to draw in a second.
#[must_use]
pub const fn limit(stage: Stage, attention: Attention) -> u32 {
    match (stage, attention) {
        (Stage::Growing, _) => GROWING,
        (_, Attention::Elsewhere) => AWAY,
        (Stage::Paused | Stage::Locked, Attention::Here) => PAUSED,
        (Stage::Title | Stage::Playing | Stage::Packing, Attention::Here) => PLAYING,
    }
}

fn wait(
    stage: Res<State<Stage>>,
    windows: Query<&Window>,
    unseen: Option<Res<Unseen>>,
    mut due: Local<Option<Instant>>,
) {
    // A window still hidden can't be in front, and without any window there is nobody to go away.
    let in_front = unseen.is_some() || windows.is_empty() || windows.iter().any(|one| one.focused);
    let attention = if in_front { Attention::Here } else { Attention::Elsewhere };
    let step = Duration::from_secs(1) / limit(*stage.get(), attention);
    let now = Instant::now();
    // A late frame is not made up for with a quick one.
    let next = due.map_or(now, |due| (due + step).max(now)).min(now + step);
    std::thread::sleep(next - now);
    *due = Some(next);
}
