/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:20.578929
+ Revised: 	2026/12/28 18:00:31.606499
*/

//! Keeps the game on the licence screen for as long as it may not be played, or while the player wants to
//! enter a key during the trial.

use crate::licensing::Seen;
use bevy::prelude::*;
use siltir_ui_shared::{Homeland, Stage};

/// Whether the player asked for the licence screen while the game may be played.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyWanted(pub bool);

pub fn build(app: &mut App) {
    app.init_resource::<KeyWanted>();
    // After everything else that may choose a stage, so that nothing gets past the lock.
    app.add_systems(Last, keep_locked);
}

/// Whether the open world was drawn when the lock came down. One that was still growing, or only
/// just chosen, has to grow afterwards.
#[derive(Default)]
struct Drawn(bool);

fn keep_locked(
    (seen, stage): (Res<Seen>, Res<State<Stage>>),
    homeland: Option<Res<Homeland>>,
    (mut next, mut wanted): (ResMut<NextState<Stage>>, ResMut<KeyWanted>),
    mut drawn: Local<Drawn>,
) {
    // A key that was accepted, or a trial that ended meanwhile, answers the wish.
    if wanted.0 && (seen.locked || seen.standing.is_some()) {
        wanted.0 = false;
    }
    match (seen.locked || wanted.0, *stage.get() == Stage::Locked) {
        (true, false) => {
            drawn.0 = !matches!(stage.get(), Stage::Title | Stage::Growing);
            next.set(Stage::Locked);
        }
        (true, true) => {
            if !matches!(*next, NextState::Unchanged) {
                *next = NextState::Unchanged;
            }
        }
        (false, true) => next.set(match (homeland, drawn.0) {
            (None, _) => Stage::Title,
            (Some(_), false) => Stage::Growing,
            // Nobody should come back to a world that already moves.
            (Some(_), true) => Stage::Paused,
        }),
        (false, false) => {}
    }
}
