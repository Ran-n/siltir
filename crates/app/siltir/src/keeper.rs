/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:05.809704
+ Revised: 	2026/12/28 19:51:03.790286
*/

//! Keeps the worlds and the settings on disk, and opens and closes worlds.

use crate::launch::new_world;
use crate::trouble::{Kept, Trouble};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::tasks::{IoTaskPool, Task, block_on};
use bevy::window::{WindowCloseRequested, WindowMode};
use siltir_language::Text as Words;
use siltir_player::Body;
use siltir_save::{Claim, SaveError, Saved};
use siltir_storage::{Remembered, Settings, Storage};
use siltir_ui_screen::{Errand, Notice, WorldLine, Worlds};
use siltir_ui_shared::{FieldOfView, Hand, Homeland, Look, Me, Speech, Stage, View};
use siltir_ui_update::NewerWorldMet;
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
    settings: Remembered,
    /// The world that is about to be entered.
    opening: Option<Saved>,
    /// The name of the open world and where it is kept.
    name: String,
    folder: Option<PathBuf>,
    /// Keeps other running games away from the open world.
    claim: Option<Claim>,
    /// A save that is being written behind the game.
    writing: Option<Task<Result<(), SaveError>>>,
    until_save: f32,
    /// Leaving the game was held back once, because the world could not be saved.
    held_back: bool,
}

impl Keeper {
    /// Keeps things in `storage`, and begins in a world if one is given.
    #[must_use]
    pub const fn new(
        storage: Option<Storage>,
        settings: Remembered,
        opening: Option<Saved>,
    ) -> Self {
        Self {
            storage,
            settings,
            opening,
            name: String::new(),
            folder: None,
            claim: None,
            writing: None,
            until_save: OFTEN,
            held_back: false,
        }
    }

    /// Everything as it is at this moment, and where it goes. Nothing when nothing is kept.
    fn picture(&self, homeland: &Homeland, me: &Me, hand: &Hand) -> Option<(PathBuf, Saved)> {
        let folder = self.folder.clone()?;
        let saved = Saved {
            name: self.name.clone(),
            realm: homeland.0.clone(),
            belongings: me.belongings.clone(),
            feet: me.body.feet,
            gaze: me.gaze,
            belt: hand.belt,
        };
        Some((folder, saved))
    }

    /// Saves and waits for it, for when there is no later.
    fn save(&mut self, homeland: &Homeland, me: &Me, hand: &Hand) -> Result<(), SaveError> {
        self.until_save = OFTEN;
        // One that is still being written is older than this one, whatever becomes of it.
        if let Some(writing) = self.writing.take() {
            block_on(writing).unwrap_or_else(|error| warn!("the save before failed: {error}"));
        }
        let Some((folder, saved)) = self.picture(homeland, me, hand) else { return Ok(()) };
        siltir_save::save(&folder, &saved)?;
        self.held_back = false;
        Ok(())
    }

    /// Saves while the game goes on. While one save is being written the next has to wait.
    fn save_behind(&mut self, homeland: &Homeland, me: &Me, hand: &Hand) {
        if self.writing.is_some() {
            self.until_save = 0.0;
            return;
        }
        self.until_save = OFTEN;
        let Some((folder, saved)) = self.picture(homeland, me, hand) else { return };
        let write = async move { siltir_save::save(&folder, &saved) };
        self.writing = Some(IoTaskPool::get().spawn(write));
    }

    /// What to tell when an errand failed, or nothing if it is done all the same. Staying leaves a
    /// chance to make room on the disk, but whoever closes the game a second time means it.
    fn holds_back(&mut self, errand: &Errand, words: Words) -> Option<Words> {
        let quits = *errand == Errand::Quit;
        let again = std::mem::replace(&mut self.held_back, quits);
        match (quits, again) {
            (true, true) => None,
            (true, false) => Some(Words::CloseUnsaved),
            (false, _) => Some(words),
        }
    }

    fn open(&mut self, folder: &Path) -> Result<(), SaveError> {
        self.claim = None;
        let claim = siltir_save::claim(folder)?;
        self.opening = Some(siltir_save::load(folder)?);
        self.claim = Some(claim);
        self.folder = Some(folder.to_owned());
        Ok(())
    }

    fn create(&mut self, name: &str, seed: &str) -> Result<(), SaveError> {
        let seed = if seed.is_empty() { fresh_seed() } else { WorldSeed::from_text(seed) };
        let world = new_world(name, seed);
        // It is saved at once, so that it is there even if the game ends badly.
        if let Some(storage) = &self.storage {
            let folder = storage.fresh_world()?;
            let claim = siltir_save::claim(&folder)?;
            siltir_save::save(&folder, &world)?;
            (self.folder, self.claim) = (Some(folder), Some(claim));
        }
        self.opening = Some(world);
        Ok(())
    }

    /// Remembers whether the game runs in a window or fills the screen.
    pub fn remember_window(&self, mode: WindowMode) {
        self.remember(|settings| settings.windowed = mode == WindowMode::Windowed);
    }

    /// Where the next picture of the game goes.
    #[must_use]
    pub fn fresh_picture(&self) -> Option<PathBuf> {
        self.storage.as_ref().map(Storage::fresh_picture)
    }

    /// The answer is whether it was written.
    fn remember(&self, edit: impl FnOnce(&mut Settings)) -> bool {
        let written = self.settings.change(edit);
        if let Err(error) = &written {
            warn!("the settings could not be written: {error}");
        }
        written.is_ok()
    }
}

fn fresh_seed() -> WorldSeed {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    WorldSeed(siltir_world::seed::mix(u64::from(since.subsec_nanos()) ^ (since.as_secs() << 30)))
}

/// Opens worlds, and saves them now and then, on pause, when the licence stops holding and before
/// leaving.
pub struct KeeperPlugin;

impl Plugin for KeeperPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Stage::Title), list_worlds);
        app.add_systems(OnExit(Stage::Title), enter);
        app.add_systems(OnEnter(Stage::Paused), save_now);
        app.add_systems(OnEnter(Stage::Locked), save_now.run_if(resource_exists::<Me>));
        app.add_systems(
            Update,
            (
                (run_errands, set_out.run_if(in_state(Stage::Title))).chain(),
                remember_choices,
                remember_sight,
                remember_view.run_if(resource_exists::<Me>),
                save_often.run_if(resource_exists::<Me>),
                hear_of_save,
                close_in_trouble,
            ),
        );
    }
}

fn list_worlds(
    mut keeper: ResMut<Keeper>,
    mut worlds: ResMut<Worlds>,
    mut newer: MessageWriter<NewerWorldMet>,
) {
    keeper.folder = None;
    keeper.claim = None;
    let Some(folders) = keeper.storage.as_ref().map(Storage::worlds) else { return };
    let line = |folder: PathBuf| {
        let told = siltir_save::summary(&folder);
        if let Err(error) = &told {
            error!("{} could not be read: {error}", folder.display());
        }
        let told = told.map(|world| (world.name, world.day)).map_err(|error| match error {
            SaveError::TooNew(_) => Words::WorldTooNew,
            _ => Words::WorldUnreadable,
        });
        if told == Err(Words::WorldTooNew) {
            newer.write(NewerWorldMet);
        }
        WorldLine { folder, told }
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
    let from_behind = keeper.settings.read(|settings| settings.from_behind);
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
    stage: Res<'w, State<Stage>>,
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
        // Without a licence there is no way into a world.
        let enters = matches!(errand, Errand::Open(_) | Errand::Create { .. });
        if enters && *doors.stage.get() == Stage::Locked {
            continue;
        }
        let done = match &errand {
            Errand::Open(folder) => keeper.open(folder).map_err(|error| match error {
                SaveError::InUse => (error, Words::WorldInUse),
                _ => (error, Words::LoadFailed),
            }),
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
            error!("{errand:?} failed: {error}");
            if let Some(told) = keeper.holds_back(&errand, words) {
                doors.notices.write(Notice(told));
                continue;
            }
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

/// Saves and closes when nothing can be drawn any more.
pub(crate) fn close_in_trouble(
    trouble: Res<Trouble>,
    mut keeper: ResMut<Keeper>,
    world: (Option<Res<Homeland>>, Option<Res<Me>>, Res<Hand>),
    mut exit: MessageWriter<AppExit>,
) {
    if !trouble.closes() {
        return;
    }
    if let (Some(homeland), Some(me)) = (&world.0, &world.1) {
        let done = keeper.save(homeland, me, &world.2);
        if let Err(error) = &done {
            error!("the world could not be saved: {error}");
        }
        trouble.world_is(if done.is_ok() { Kept::Saved } else { Kept::AsLastSaved });
    }
    exit.write(AppExit::error());
}

/// A choice is remembered as soon as it is made.
fn remember_choices(
    keeper: Res<Keeper>,
    speech: Res<Speech>,
    look: Res<Look>,
    mut notices: MessageWriter<Notice>,
) {
    let chose_speech = speech.is_changed() && !speech.is_added();
    let chose_look = look.is_changed() && !look.is_added();
    if !(chose_speech || chose_look) {
        return;
    }
    let written = keeper.remember(|settings| {
        if chose_speech {
            settings.language = Some(speech.0.code().to_owned());
        }
        if chose_look {
            settings.look = Some(look.code().to_owned());
        }
    });
    if !written {
        notices.write(Notice(Words::SettingsNotSaved));
    }
}

/// The field of view is written down once the slider rests, not at every step of it.
fn remember_sight(
    keeper: Res<Keeper>,
    (field, time): (Res<FieldOfView>, Res<Time<Real>>),
    mut rests_in: Local<Option<f32>>,
) {
    if field.is_changed() && !field.is_added() {
        *rests_in = Some(0.4);
    } else if let Some(left) = &mut *rests_in {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            *rests_in = None;
            keeper.remember(|settings| settings.field_of_view = Some(field.degrees()));
        }
    }
}

fn remember_view(keeper: Res<Keeper>, me: Res<Me>) {
    keeper.remember(|settings| settings.from_behind = me.view == View::FromBehind);
}

fn save_often(
    (time, stage): (Res<Time>, Res<State<Stage>>),
    mut keeper: ResMut<Keeper>,
    world: (Res<Homeland>, Res<Me>, Res<Hand>),
) {
    // Behind a menu nothing changes, but a save that had to wait for another is still made.
    if stage.get().goes_on() {
        keeper.until_save -= time.delta_secs();
    }
    if keeper.until_save <= 0.0 {
        save_now(keeper, world);
    }
}

fn save_now(mut keeper: ResMut<Keeper>, world: (Res<Homeland>, Res<Me>, Res<Hand>)) {
    keeper.save_behind(&world.0, &world.1, &world.2);
}

/// Tells when a save behind the game went wrong.
fn hear_of_save(mut keeper: ResMut<Keeper>, mut notices: MessageWriter<Notice>) {
    let Some(done) = keeper.bypass_change_detection().writing.take_if(|one| one.is_finished())
    else {
        return;
    };
    if let Err(error) = block_on(done) {
        error!("the world could not be saved: {error}");
        notices.write(Notice(Words::SaveFailed));
    }
}
