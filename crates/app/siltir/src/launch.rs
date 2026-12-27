//! Starts a game: opens the saved world or grows a new one.

use crate::keeper::{Keeper, KeeperPlugin};
use bevy::app::PluginGroupBuilder;
use bevy::prelude::*;
use siltir_heredity::Chance;
use siltir_language::{Language, Text as Words};
use siltir_player::{Body, Gaze};
use siltir_realm::{Belongings, Realm};
use siltir_save::Saved;
use siltir_storage::{Settings, Storage, system_language};
use siltir_ui_farming::FarmingPlugin;
use siltir_ui_land::LandPlugin;
use siltir_ui_nature::NaturePlugin;
use siltir_ui_player::PlayerPlugin;
use siltir_ui_screen::ScreenPlugin;
use siltir_ui_shared::{Homeland, Me, SharedPlugin, Speech, View};
use siltir_world::WorldSeed;
use siltir_world::scatter::starting_place;
use std::time::{SystemTime, UNIX_EPOCH};

/// Everything a game begins with.
pub struct Launch {
    pub world: Saved,
    pub settings: Settings,
    /// Where the world is kept. Without one, nothing is written.
    pub storage: Option<Storage>,
    /// Something the player has to know from the start.
    pub notice: Option<Words>,
}

impl Launch {
    /// Opens the world on this computer, or grows the first one.
    #[must_use]
    pub fn from_storage(storage: Storage) -> Self {
        let settings = storage.settings();
        let folder = storage.world();
        if !siltir_save::exists(&folder) {
            let world = new_world(fresh_seed());
            return Self { world, settings, storage: Some(storage), notice: None };
        }
        match siltir_save::load(&folder) {
            Ok(world) => Self { world, settings, storage: Some(storage), notice: None },
            Err(error) => {
                error!("{} could not be read: {error}", folder.display());
                // Without a storage nothing is written over the world that could not be read.
                let notice = Some(Words::LoadFailed);
                Self { world: new_world(fresh_seed()), settings, storage: None, notice }
            }
        }
    }

    /// A new world that is never written to disk.
    #[must_use]
    pub fn unsaved(seed: WorldSeed) -> Self {
        let settings = Settings::default();
        Self { world: new_world(seed), settings, storage: None, notice: None }
    }
}

/// A new world, with its player at the starting place.
#[must_use]
pub fn new_world(seed: WorldSeed) -> Saved {
    let realm = Realm::new(seed);
    let start = starting_place(realm.land.seed());
    let feet = realm.land.floor_below(start + Vec3::Y * 4.0, 12.0).unwrap_or(start.y);
    let belongings = Belongings::to_start_with(&mut Chance::new(seed.stream(91)));
    Saved { realm, belongings, feet: start.with_y(feet + 0.05), gaze: Gaze::default() }
}

fn fresh_seed() -> WorldSeed {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    WorldSeed(siltir_world::seed::mix(u64::from(since.subsec_nanos()) ^ (since.as_secs() << 30)))
}

/// The whole game on top of an engine, ready to run.
#[must_use]
pub fn game(engine: PluginGroupBuilder, launch: Launch) -> App {
    let Launch { world, settings, storage, notice } = launch;
    let code = settings.language.clone().unwrap_or_else(system_language);
    let view = if settings.from_behind { View::FromBehind } else { View::ThroughTheEyes };
    let mut app = App::new();
    app.add_plugins(engine);
    app.insert_resource(Speech(Language::from_code(&code)));
    app.insert_resource(Homeland(world.realm));
    app.insert_resource(Me {
        body: Body::standing(world.feet),
        gaze: world.gaze,
        belongings: world.belongings,
        view,
    });
    app.insert_resource(Keeper::new(storage, settings, notice));
    app.add_plugins((
        SharedPlugin,
        LandPlugin,
        NaturePlugin,
        PlayerPlugin,
        FarmingPlugin,
        ScreenPlugin,
        KeeperPlugin,
    ));
    app
}
