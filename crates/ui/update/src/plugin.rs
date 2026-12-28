/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 02:18:21.938098
+ Revised: 	2026/12/28 11:19:19.286228
*/

//! The updater inside the game: a glance at its workers ten times a second, the buttons' presses,
//! and the closing of the game for an installed update.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use siltir_ui_screen::Errand;
use siltir_ui_shared::{Speech, Stage};

use crate::rules::POLL;
use crate::updater::Updater;
use crate::view::{Action, Seen};
use crate::{about, strip};

/// A press of one of the updater's buttons.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press(pub Action);

/// A world was met that a newer version of the game made, which only an update can open.
#[derive(Message, Clone, Copy, Debug)]
pub struct NewerWorldMet;

/// What the screens show about updates now.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Showing(pub Seen);

/// The strip over the menus and the page about the game, with the updater behind both.
pub struct UpdatePlugin;

impl Plugin for UpdatePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DrivePlugin);
        strip::build(app);
        about::build(app);
    }
}

/// The updater without its screens: an [`Updater`] among the app's non-send data. Without one,
/// nothing is ever looked for.
pub struct DrivePlugin;

impl Plugin for DrivePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Press>();
        app.add_message::<NewerWorldMet>();
        app.init_resource::<Showing>();
        app.add_systems(Startup, |updater: Option<NonSend<Updater>>| {
            if let Some(updater) = updater {
                updater.start();
            }
        });
        app.add_systems(Update, drive);
    }
}

/// Whether an installed update may close the game now. Nobody is thrown out of a world they went back
/// to: there it waits until they are on the start screen again, or choose to restart. Without a licence nobody plays.
fn may_close(updater: &Updater, stage: Stage, played_on: &mut bool) -> bool {
    if !updater.wants_to_close() {
        *played_on = false;
        return false;
    }
    *played_on |= stage.goes_on();
    matches!(stage, Stage::Title | Stage::Locked) || stage == Stage::Paused && !*played_on
}

/// What the updater hears from the game.
#[derive(SystemParam)]
struct Heard<'w, 's> {
    presses: MessageReader<'w, 's, Press>,
    newer: MessageReader<'w, 's, NewerWorldMet>,
    speech: Res<'w, Speech>,
    stage: Res<'w, State<Stage>>,
    time: Res<'w, Time<Real>>,
    /// Whether somebody played on after an update was installed.
    played_on: Local<'s, bool>,
}

fn drive(
    updater: Option<NonSend<Updater>>,
    mut heard: Heard,
    (mut showing, mut errands): (ResMut<Showing>, MessageWriter<Errand>),
    mut since: Local<f32>,
) {
    let Some(updater) = updater else { return };
    let mut touched = heard.speech.is_changed();
    for press in heard.presses.read() {
        updater.act(press.0);
        if press.0 == Action::RestartNow {
            *heard.played_on = false;
        }
        touched = true;
    }
    if heard.newer.read().count() > 0 {
        updater.newer_data();
        touched = true;
    }
    *since += heard.time.delta_secs();
    if *since < POLL.as_secs_f32() && !touched {
        return;
    }
    *since = 0.0;
    updater.tick();
    if may_close(&updater, *heard.stage.get(), &mut heard.played_on) && updater.takes_its_leave() {
        errands.write(Errand::Quit);
    }
    showing.set_if_neq(Showing(updater.seen(heard.speech.0)));
}
