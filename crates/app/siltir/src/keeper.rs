/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:05.809704
+ Revised: 	2026/12/27 22:19:54.607164
*/

//! Keeps the worlds and the settings on disk, and opens and closes worlds.

use crate::launch::new_world;
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::{WindowCloseRequested, WindowMode};
use siltir_language::Text as Words;
use siltir_player::Body;
use siltir_save::{SaveError, Saved};
use siltir_storage::{Settings, Storage};
use siltir_ui_screen::{Errand, Notice, WorldLine, Worlds};
use siltir_ui_shared::{Hand, Homeland, Look, Me, Speech, Stage, View, world_goes_on};
use siltir_world::WorldSeed;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds between saves while playing.
const OFTEN: f32 = 120.0;

/// What is on disk, and which world is open.
#[derive(Resource)]
pub struct Keeper {
    /// Without one, nothing is written.
    storage: Option<Storage>,
    settings: Settings,
    /// The world that is about to be entered.
    opening: Option<Saved>,
    /// The name of the open world and where it is kept.
    name: String,
    folder: Option<PathBuf>,
    until_save: f32,
}

impl Keeper {
    /// Keeps things in `storage`, and begins in a world if one is given.
    #[must_use]
    pub const fn new(storage: Option<Storage>, settings: Settings, opening: Option<Saved>) -> Self {
        Self { storage, settings, opening, name: String::new(), folder: None, until_save: OFTEN }
    }

    fn save(&mut self, homeland: &Homeland, me: &Me, hand: &Hand) -> Result<(), SaveError> {
        self.until_save = OFTEN;
        let Some(folder) = &self.folder else { return Ok(()) };
        let saved = Saved {
            name: self.name.clone(),
            realm: homeland.0.clone(),
            belongings: me.belongings.clone(),
            feet: me.body.feet,
            gaze: me.gaze,
            belt: hand.belt,
        };
        siltir_save::save(folder, &saved)
    }

    fn open(&mut self, folder: &Path) -> Result<(), SaveError> {
        self.opening = Some(siltir_save::load(folder)?);
        self.folder = Some(folder.to_owned());
        Ok(())
    }

    fn create(&mut self, name: &str, seed: &str) -> Result<(), SaveError> {
        let seed = if seed.is_empty() { fresh_seed() } else { WorldSeed::from_text(seed) };
        let world = new_world(name, seed);
        self.folder = self.storage.as_ref().map(Storage::fresh_world);
        // It is saved at once, so that it is there even if the game ends badly.
        if let Some(folder) = &self.folder {
            siltir_save::save(folder, &world)?;
        }
        self.opening = Some(world);
        Ok(())
    }

    /// Remembers whether the game runs in a window or fills the screen.
    pub fn remember_window(&mut self, mode: WindowMode) {
        self.settings.windowed = mode == WindowMode::Windowed;
        self.remember();
    }

    /// Where the next picture of the game goes.
    #[must_use]
    pub fn fresh_picture(&self) -> Option<PathBuf> {
        self.storage.as_ref().map(Storage::fresh_picture)
    }

    fn remember(&self) {
        if let Some(Err(error)) = self.storage.as_ref().map(|to| to.remember(&self.settings)) {
            warn!("the settings could not be written: {error}");
        }
    }
}

fn fresh_seed() -> WorldSeed {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    WorldSeed(siltir_world::seed::mix(u64::from(since.subsec_nanos()) ^ (since.as_secs() << 30)))
}

/// Opens worlds, and saves them now and then, on pause and before leaving.
pub struct KeeperPlugin;

impl Plugin for KeeperPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Stage::Title), list_worlds);
        app.add_systems(OnExit(Stage::Title), enter);
        app.add_systems(OnEnter(Stage::Paused), save_now);
        app.add_systems(
            Update,
            (
                (run_errands, set_out.run_if(in_state(Stage::Title))).chain(),
                remember_choices,
                remember_view.run_if(resource_exists::<Me>),
                save_often.run_if(world_goes_on),
            ),
        );
    }
}

fn list_worlds(mut keeper: ResMut<Keeper>, mut worlds: ResMut<Worlds>) {
    keeper.folder = None;
    let Some(folders) = keeper.storage.as_ref().map(Storage::worlds) else { return };
    let line = |folder: PathBuf| {
        let told = siltir_save::summary(&folder);
        if let Err(error) = &told {
            error!("{} could not be read: {error}", folder.display());
        }
        WorldLine { folder, told: told.ok().map(|world| (world.name, world.day)) }
    };
    worlds.0 = folders.into_iter().filter(|at| siltir_save::exists(at)).map(line).collect();
}

/// Leaves the start screen as soon as there is a world to enter.
fn set_out(keeper: Res<Keeper>, mut next: ResMut<NextState<Stage>>) {
    if keeper.opening.is_some() {
        next.set(Stage::Growing);
    }
}

fn enter(mut keeper: ResMut<Keeper>, mut commands: Commands) {
    let Some(world) = keeper.opening.take() else { return };
    let from_behind = keeper.settings.from_behind;
    keeper.name = world.name;
    keeper.until_save = OFTEN;
    commands.insert_resource(Homeland(world.realm));
    commands.insert_resource(Hand { belt: world.belt, ..Hand::default() });
    commands.insert_resource(Me {
        body: Body::standing(world.feet),
        gaze: world.gaze,
        belongings: world.belongings,
        view: if from_behind { View::FromBehind } else { View::ThroughTheEyes },
    });
}

/// The ways out: to the start screen, and out of the game.
#[derive(bevy::ecs::system::SystemParam)]
struct Doors<'w> {
    next: ResMut<'w, NextState<Stage>>,
    notices: MessageWriter<'w, Notice>,
    exit: MessageWriter<'w, AppExit>,
}

fn run_errands(
    mut asked: (MessageReader<Errand>, MessageReader<WindowCloseRequested>),
    mut keeper: ResMut<Keeper>,
    world: (Option<Res<Homeland>>, Option<Res<Me>>, Res<Hand>),
    mut doors: Doors,
) {
    let mut errands: Vec<Errand> = asked.0.read().cloned().collect();
    errands.extend(asked.1.read().map(|_| Errand::Quit));
    for errand in errands {
        let done = match &errand {
            Errand::Open(folder) => keeper.open(folder).map_err(|error| (error, Words::LoadFailed)),
            Errand::Create { name, seed } => {
                keeper.create(name, seed).map_err(|error| (error, Words::SaveFailed))
            }
            Errand::Leave | Errand::Quit => match (&world.0, &world.1) {
                (Some(homeland), Some(me)) => {
                    keeper.save(homeland, me, &world.2).map_err(|error| (error, Words::SaveFailed))
                }
                _ => Ok(()),
            },
        };
        if let Err((error, words)) = done {
            // Staying where one is leaves a chance to make room on the disk and try again.
            error!("{errand:?} failed: {error}");
            doors.notices.write(Notice(words));
            continue;
        }
        match errand {
            Errand::Leave => doors.next.set(Stage::Title),
            Errand::Quit => {
                doors.exit.write(AppExit::Success);
            }
            Errand::Open(_) | Errand::Create { .. } => {}
        }
    }
}

/// A choice is remembered as soon as it is made.
fn remember_choices(mut keeper: ResMut<Keeper>, speech: Res<Speech>, look: Res<Look>) {
    let chose_speech = speech.is_changed() && !speech.is_added();
    let chose_look = look.is_changed() && !look.is_added();
    if chose_speech {
        keeper.settings.language = Some(speech.0.code().to_owned());
    }
    if chose_look {
        keeper.settings.look = Some(look.code().to_owned());
    }
    if chose_speech || chose_look {
        keeper.remember();
    }
}

fn remember_view(mut keeper: ResMut<Keeper>, me: Res<Me>) {
    let from_behind = me.view == View::FromBehind;
    if keeper.settings.from_behind != from_behind {
        keeper.settings.from_behind = from_behind;
        keeper.remember();
    }
}

fn save_often(
    time: Res<Time>,
    mut keeper: ResMut<Keeper>,
    world: (Res<Homeland>, Res<Me>, Res<Hand>),
    notices: MessageWriter<Notice>,
) {
    keeper.until_save -= time.delta_secs();
    if keeper.until_save <= 0.0 {
        save_now(keeper, world, notices);
    }
}

fn save_now(
    mut keeper: ResMut<Keeper>,
    world: (Res<Homeland>, Res<Me>, Res<Hand>),
    mut notices: MessageWriter<Notice>,
) {
    if let Err(error) = keeper.save(&world.0, &world.1, &world.2) {
        error!("the world could not be saved: {error}");
        notices.write(Notice(Words::SaveFailed));
    }
}
