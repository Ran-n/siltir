/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.028004
+ Revised: 	2026/12/28 02:18:27.489869
*/

//! Starts a game: on the start screen, or straight in a world.

use crate::keeper::{Keeper, KeeperPlugin};
use crate::window::WindowPlugin;
use bevy::app::PluginGroupBuilder;
use bevy::prelude::*;
use siltir_heredity::Chance;
use siltir_language::Language;
use siltir_player::Gaze;
use siltir_realm::{Belongings, Belt, Realm};
use siltir_save::Saved;
use siltir_storage::{Remembered, Storage, system_language};
use siltir_ui_building::BuildingPlugin;
use siltir_ui_farming::FarmingPlugin;
use siltir_ui_goods::GoodsPlugin;
use siltir_ui_land::LandPlugin;
use siltir_ui_nature::NaturePlugin;
use siltir_ui_player::PlayerPlugin;
use siltir_ui_screen::ScreenPlugin;
use siltir_ui_shared::{Look, SharedPlugin, Speech};
use siltir_ui_update::{Papers, UpdatePlugin, UpdateServices, Updater};
use siltir_world::WorldSeed;
use siltir_world::scatter::starting_place;

/// Everything a game begins with.
#[derive(Default)]
pub struct Launch {
    /// The world to begin in. Without one the game begins on the start screen.
    pub world: Option<Saved>,
    pub settings: Remembered,
    /// Where worlds and settings are kept. Without one, nothing is written.
    pub storage: Option<Storage>,
    /// What the updater works with. Without it the game never looks for new versions.
    pub updates: Option<UpdateServices>,
}

impl Launch {
    /// The start screen, with the worlds on this computer.
    #[must_use]
    pub fn from_storage(storage: Storage) -> Self {
        let settings = Remembered::new(Some(storage.clone()), storage.settings());
        Self { settings, storage: Some(storage), ..Self::default() }
    }

    /// Straight into a new world that is never written to disk.
    #[must_use]
    pub fn unsaved(seed: WorldSeed) -> Self {
        Self { world: Some(new_world("", seed)), ..Self::default() }
    }
}

/// A new world, with its player at the starting place.
#[must_use]
pub fn new_world(name: &str, seed: WorldSeed) -> Saved {
    let realm = Realm::new(seed);
    let start = starting_place(realm.land.seed());
    let feet = realm.land.floor_below(start + Vec3::Y * 4.0, 12.0).unwrap_or(start.y);
    let belongings = Belongings::to_start_with(&mut Chance::new(seed.stream(91)));
    let feet = start.with_y(feet + 0.05);
    let (gaze, belt) = (Gaze::default(), Belt::default());
    Saved { name: name.to_owned(), realm, belongings, feet, gaze, belt }
}

/// The whole game on top of an engine, ready to run.
pub fn game(engine: PluginGroupBuilder, launch: Launch) -> App {
    let Launch { world, settings, storage, updates } = launch;
    let (code, look) = settings.read(|chosen| (chosen.language.clone(), chosen.look.clone()));
    let code = code.unwrap_or_else(system_language);
    let look = look.as_deref().map(Look::from_code).unwrap_or_default();
    let papers = storage.as_ref().map_or_else(std::env::temp_dir, |at| at.folder().to_owned());
    let mut app = App::new();
    app.add_plugins(engine);
    app.insert_resource(Speech(Language::from_code(&code)));
    app.insert_resource(look);
    app.insert_resource(Papers::in_folder(papers));
    if let Some(services) = updates {
        app.insert_non_send(Updater::new(settings.clone(), services));
    }
    app.insert_resource(Keeper::new(storage, settings, world));
    app.add_plugins((
        SharedPlugin,
        LandPlugin,
        NaturePlugin,
        PlayerPlugin,
        FarmingPlugin,
        BuildingPlugin,
        GoodsPlugin,
        ScreenPlugin,
        UpdatePlugin,
        KeeperPlugin,
        WindowPlugin,
    ));
    app
}
