/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.028004
+ Revised: 	2026/12/28 23:47:44.971612
*/

//! Starts a game: on the start screen, or straight in a world.

use crate::keeper::{Keeper, KeeperPlugin};
use crate::trouble;
use crate::window::WindowPlugin;
use bevy::app::PluginGroupBuilder;
use bevy::prelude::*;
use siltir_heredity::Chance;
use siltir_language::Language;
use siltir_licence::Client;
use siltir_player::Gaze;
use siltir_realm::{Belongings, Belt, Realm};
use siltir_save::Saved;
use siltir_storage::{InstallerLanguage, Remembered, Storage, system_language};
use siltir_ui_building::BuildingPlugin;
use siltir_ui_farming::FarmingPlugin;
use siltir_ui_goods::GoodsPlugin;
use siltir_ui_land::LandPlugin;
use siltir_ui_licence::{KeyPage, LicencePlugin, Licensing};
use siltir_ui_nature::NaturePlugin;
use siltir_ui_player::PlayerPlugin;
use siltir_ui_screen::ScreenPlugin;
use siltir_ui_shared::{FieldOfView, Look, SharedPlugin, Speech, Stage};
use siltir_ui_update::{Papers, UpdatePlugin, UpdateServices, Updater};
use siltir_world::WorldSeed;
use siltir_world::scatter::starting_place;
use std::sync::Arc;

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
    /// The language of the installation, for whoever has not chosen one.
    pub installed_in: Option<String>,
    /// This computer's licence, without which nothing can be played. The game that people get always
    /// has one here; tests and the picture tool leave it out, and nothing is locked.
    pub licence: Option<Arc<Client>>,
    /// Whether this is a virtual machine, which has no trial.
    pub in_virtual_machine: bool,
}

impl Launch {
    /// The start screen, with the worlds on this computer.
    #[must_use]
    pub fn from_storage(storage: Storage) -> Self {
        let settings = Remembered::new(Some(storage.clone()), storage.settings());
        Self { settings, storage: Some(storage), ..Self::default() }
    }

    /// The same game in the language picked in the installer, unless `me` has chosen another since.
    #[must_use]
    pub fn installed(self, installer: Option<InstallerLanguage>, me: &str) -> Self {
        let Some(installer) = installer else { return self };
        if let Err(error) = self.settings.follow_installer(&installer, me) {
            warn!("the language of the installer could not be remembered: {error}");
        }
        Self { installed_in: Some(installer.code), ..self }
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

/// The language to speak: the chosen one, else that of the installation, else the system's.
#[must_use]
pub fn language_of(settings: &Remembered, installed_in: Option<String>) -> Language {
    let chosen = settings.read(|chosen| chosen.language.clone());
    Language::from_code(&chosen.or(installed_in).unwrap_or_else(system_language))
}

/// The whole game on top of an engine, ready to run.
pub fn game(engine: PluginGroupBuilder, launch: Launch) -> App {
    let Launch { world, settings, storage, updates, installed_in, licence, in_virtual_machine } =
        launch;
    let language = language_of(&settings, installed_in);
    let look = settings.read(|chosen| chosen.look.clone());
    let field = settings.read(|chosen| chosen.field_of_view);
    let field = field.map(FieldOfView::of_degrees).unwrap_or_default();
    let look = look.as_deref().map(Look::from_code).unwrap_or_default();
    let papers = storage.as_ref().map_or_else(std::env::temp_dir, |at| at.folder().to_owned());
    let mut app = App::new();
    app.add_plugins(engine);
    trouble::build(&mut app);
    app.insert_resource(Speech(language));
    app.insert_resource(look);
    app.insert_resource(field);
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
        LicencePlugin,
    ));
    if let Some(client) = licence {
        let licensing = Licensing::new(client);
        let licensing = if in_virtual_machine { licensing.on_virtual_machine() } else { licensing };
        ask_for_licence(&mut app, licensing);
    }
    app
}

/// Locks the game for as long as it has neither a licence nor a trial.
fn ask_for_licence(app: &mut App, licensing: Licensing) {
    // The start screen is never seen without a licence or a trial, not even for a moment.
    if !licensing.holds() {
        app.insert_state(Stage::Locked);
    }
    app.insert_resource(licensing.seen());
    app.insert_resource(KeyPage(licensing.key_page()));
    app.insert_resource(licensing);
}
