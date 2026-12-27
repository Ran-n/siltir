//! Keeps the world and the settings on disk.

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::WindowCloseRequested;
use siltir_language::Text as Words;
use siltir_save::Saved;
use siltir_storage::{Settings, Storage};
use siltir_ui_screen::{Leave, Notice};
use siltir_ui_shared::{Homeland, Me, Speech, Stage, View};

/// Seconds between saves while playing.
const OFTEN: f32 = 120.0;

/// What is on disk, and what still has to be said about it.
#[derive(Resource)]
pub struct Keeper {
    storage: Option<Storage>,
    settings: Settings,
    notice: Option<Words>,
    until_save: f32,
}

impl Keeper {
    /// Keeps things in `storage`, or nowhere without one.
    #[must_use]
    pub const fn new(storage: Option<Storage>, settings: Settings, notice: Option<Words>) -> Self {
        Self { storage, settings, notice, until_save: OFTEN }
    }

    fn save(&mut self, homeland: &Homeland, me: &Me) -> Result<(), siltir_save::SaveError> {
        self.until_save = OFTEN;
        let Some(storage) = &self.storage else { return Ok(()) };
        let saved = Saved {
            realm: homeland.0.clone(),
            belongings: me.belongings.clone(),
            feet: me.body.feet,
            gaze: me.gaze,
        };
        siltir_save::save(&storage.world(), &saved)
    }
}

/// Saves now and then, on pause and before leaving.
pub struct KeeperPlugin;

impl Plugin for KeeperPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (announce, remember, save_often, leave));
        app.add_systems(OnEnter(Stage::Paused), save_now);
    }
}

fn announce(
    mut keeper: ResMut<Keeper>,
    stage: Res<State<Stage>>,
    mut notices: MessageWriter<Notice>,
) {
    if keeper.notice.is_some() && *stage.get() == Stage::Playing {
        notices.write_batch(keeper.notice.take().map(Notice));
    }
}

/// A choice is remembered as soon as it is made.
fn remember(mut keeper: ResMut<Keeper>, speech: Res<Speech>, me: Res<Me>) {
    let chosen = speech.is_changed() && !speech.is_added();
    let from_behind = me.view == View::FromBehind;
    if !chosen && from_behind == keeper.settings.from_behind {
        return;
    }
    keeper.settings.from_behind = from_behind;
    if chosen {
        keeper.settings.language = Some(speech.0.code().to_owned());
    }
    if let Some(Err(error)) = keeper.storage.as_ref().map(|to| to.remember(&keeper.settings)) {
        warn!("the settings could not be written: {error}");
    }
}

fn save_often(
    time: Res<Time>,
    stage: Res<State<Stage>>,
    mut keeper: ResMut<Keeper>,
    world: (Res<Homeland>, Res<Me>, MessageWriter<Notice>),
) {
    if *stage.get() == Stage::Playing {
        keeper.until_save -= time.delta_secs();
        if keeper.until_save <= 0.0 {
            save_now(keeper, world.0, world.1, world.2);
        }
    }
}

fn save_now(
    mut keeper: ResMut<Keeper>,
    homeland: Res<Homeland>,
    me: Res<Me>,
    mut notices: MessageWriter<Notice>,
) {
    if let Err(error) = keeper.save(&homeland, &me) {
        error!("the world could not be saved: {error}");
        notices.write(Notice(Words::SaveFailed));
    }
}

fn leave(
    mut asked: (MessageReader<Leave>, MessageReader<WindowCloseRequested>),
    mut keeper: ResMut<Keeper>,
    world: (Res<Homeland>, Res<Me>),
    mut out: (MessageWriter<Notice>, MessageWriter<AppExit>),
) {
    if asked.0.read().count() + asked.1.read().count() == 0 {
        return;
    }
    match keeper.save(&world.0, &world.1) {
        Ok(()) => {
            out.1.write(AppExit::Success);
        }
        Err(error) => {
            // Staying open leaves a chance to make room on the disk and try again.
            error!("the world could not be saved: {error}");
            out.0.write(Notice(Words::SaveFailed));
        }
    }
}
