/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.028004
+ Revised: 	2026/12/28 00:20:40.612208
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
use siltir_storage::{Settings, Storage, system_language};
use siltir_ui_building::BuildingPlugin;
use siltir_ui_farming::FarmingPlugin;
use siltir_ui_goods::GoodsPlugin;
use siltir_ui_land::LandPlugin;
use siltir_ui_nature::NaturePlugin;
use siltir_ui_player::PlayerPlugin;
use siltir_ui_screen::ScreenPlugin;
use siltir_ui_shared::{Look, SharedPlugin, Speech};
use siltir_world::WorldSeed;
use siltir_world::scatter::starting_place;

/// Everything a game begins with.
#[derive(Default)]
pub struct Launch {
    /// The world to begin in. Without one the game begins on the start screen.
    pub world: Option<Saved>,
    pub settings: Settings,
    /// Where worlds and settings are kept. Without one, nothing is written.
    pub storage: Option<Storage>,
}

impl Launch {
    /// The start screen, with the worlds on this computer.
    #[must_use]
    pub fn from_storage(storage: Storage) -> Self {
        Self { world: None, settings: storage.settings(), storage: Some(storage) }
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
    let Launch { world, settings, storage } = launch;
    let code = settings.language.clone().unwrap_or_else(system_language);
    let look = settings.look.as_deref().map(Look::from_code).unwrap_or_default();
    let mut app = App::new();
    app.add_plugins(engine);
    app.insert_resource(Speech(Language::from_code(&code)));
    app.insert_resource(look);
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
        KeeperPlugin,
        WindowPlugin,
    ));
    app
}
