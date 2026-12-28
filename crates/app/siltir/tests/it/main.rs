/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:06.431420
+ Revised: 	2026/12/28 19:51:05.406483
*/

//! Plays the whole game without a window or a graphics card.

mod about;
mod licence;
mod trial;
mod trouble;

use bevy::app::PluginGroupBuilder;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::TextureFormat;
use bevy::render::settings::WgpuSettings;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::TimeUpdateStrategy;
use bevy::ui_widgets::{Slider, ValueChange};
use bevy::window::{ExitCondition, PrimaryWindow, WindowMode};
use bevy::winit::WinitPlugin;
use siltir::pace::{Attention, limit};
use siltir::{Launch, game};
use siltir_building::{Form, Matter, Piece};
use siltir_language::Language;
use siltir_realm::{Find, Good};
use siltir_storage::{InstallerLanguage, Pick, Storage};
use siltir_ui_player::Eye;
use siltir_ui_player::keys::Wish;
use siltir_ui_screen::heap::{Clicked, Heap, Thing};
use siltir_ui_screen::{Errand, NewsLayer, Worlds};
use siltir_ui_shared::{Hand, Homeland, Look, Me, OpenChest, Speech, Stage, Tool, View};
use siltir_world::{SPADE, WorldSeed};
use std::time::{Duration, Instant};

/// The game with nothing locked, as every test but those of the licence wants it.
fn start(storage: Storage) -> App {
    open(Launch::from_storage(storage))
}

fn open(launch: Launch) -> App {
    run(game(engine(), launch))
}

/// The engine without a window or a graphics card.
fn engine() -> PluginGroupBuilder {
    let unseen = WgpuSettings { backends: None, ..default() };
    DefaultPlugins
        .set(RenderPlugin { render_creation: unseen.into(), ..default() })
        .set(WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            ..default()
        })
        .disable::<WinitPlugin>()
}

fn run(mut app: App) -> App {
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// Runs the game until it gets to a stage.
fn until(app: &mut App, stage: Stage) {
    let since = Instant::now();
    while *app.world().resource::<State<Stage>>().get() != stage {
        app.update();
        assert!(since.elapsed() < Duration::from_mins(10), "it never gets to {stage:?}");
        // The land grows on other threads, which need the processor more than this one.
        std::thread::sleep(Duration::from_millis(4));
    }
}

fn ask(app: &mut App, errand: Errand) {
    app.world_mut().write_message(errand);
    app.update();
}

fn worlds(app: &App) -> Vec<(String, u32)> {
    let worlds = app.world().resource::<Worlds>();
    worlds.0.iter().map(|line| line.told.clone().expect("it can be read")).collect()
}

#[test]
fn a_world_is_created_left_and_opened_again() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    assert!(worlds(&app).is_empty());
    ask(&mut app, Errand::Create { name: "Río".into(), seed: "42".into() });
    until(&mut app, Stage::Playing);
    assert_eq!(app.world().resource::<Homeland>().0.land.seed(), WorldSeed(42));

    app.world_mut().resource_mut::<Me>().body.feet.x += 3.0;
    let left_at = app.world().resource::<Me>().body.feet.xz();
    ask(&mut app, Errand::Leave);
    until(&mut app, Stage::Title);
    app.update();
    assert_eq!(worlds(&app), [("Río".to_owned(), 1)]);
    assert!(!app.world().contains_resource::<Homeland>(), "no world is open");

    let saved = app.world().resource::<Worlds>().0[0].folder.clone();
    ask(&mut app, Errand::Open(saved));
    until(&mut app, Stage::Playing);
    let back_at = app.world().resource::<Me>().body.feet.xz();
    assert!(back_at.distance(left_at) < 0.5, "{back_at} and not {left_at}");
}

#[test]
fn the_look_changes_while_playing_and_is_remembered() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    ask(&mut app, Errand::Create { name: "One".into(), seed: String::new() });
    until(&mut app, Stage::Playing);
    let other = *Look::ALL
        .iter()
        .find(|look| **look != *app.world().resource::<Look>())
        .expect("there are two looks");
    app.insert_resource(other);
    app.update();
    until(&mut app, Stage::Growing);
    until(&mut app, Stage::Playing);
    let again = start(Storage::at(folder.path()));
    assert_eq!(*again.world().resource::<Look>(), other);
}

fn key(app: &mut App, key_code: KeyCode, state: ButtonState) {
    app.world_mut().write_message(KeyboardInput {
        key_code,
        logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    app.update();
}

fn mouse(app: &mut App, button: MouseButton, state: ButtonState) {
    app.world_mut().write_message(MouseButtonInput { button, state, window: Entity::PLACEHOLDER });
    app.update();
}

fn click(app: &mut App, button: MouseButton) {
    mouse(app, button, ButtonState::Pressed);
    mouse(app, button, ButtonState::Released);
}

fn views_and_crouch(app: &mut App) {
    use ButtonState::{Pressed, Released};
    let view = |app: &App| app.world().resource::<Me>().view;
    assert_eq!(view(app), View::ThroughTheEyes);
    for next in [View::FromBehind, View::FromFront, View::ThroughTheEyes] {
        key(app, KeyCode::F5, Pressed);
        key(app, KeyCode::F5, Released);
        assert_eq!(view(app), next);
    }
    let crouch = |app: &App| app.world().resource::<Me>().body.crouch;
    key(app, KeyCode::ShiftLeft, Pressed);
    (0..20).for_each(|_| app.update());
    assert!(crouch(app) > 0.99, "Shift crouches");
    key(app, KeyCode::ShiftLeft, Released);
    (0..20).for_each(|_| app.update());
    assert!(crouch(app) < 0.01, "letting go stands up");
}

#[test]
fn keys_and_mouse_do_what_minecraft_players_expect() {
    use ButtonState::{Pressed, Released};
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    ask(&mut app, Errand::Create { name: "Keys".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    // Quick presses must stay quick on a busy computer.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));

    views_and_crouch(&mut app);
    let runs = |app: &App| app.world().resource::<Wish>().0.run;
    key(&mut app, KeyCode::KeyW, Pressed);
    assert!(!runs(&app), "one press only walks");
    key(&mut app, KeyCode::ControlLeft, Pressed);
    key(&mut app, KeyCode::ControlLeft, Released);
    assert!(runs(&app), "running goes on without the key");
    key(&mut app, KeyCode::KeyW, Released);
    assert!(!runs(&app));
    key(&mut app, KeyCode::KeyW, Pressed);
    assert!(runs(&app), "two quick presses run");
    key(&mut app, KeyCode::KeyW, Released);

    app.world_mut().resource_mut::<Me>().gaze.pitch = -1.3;
    app.world_mut().resource_mut::<Hand>().belt.take(Tool::Spade);
    app.update();
    let carried = |app: &App| {
        let bag = &app.world().resource::<Me>().belongings.bag;
        bag.iter().map(|(_, units)| units).sum::<u32>()
    };
    let before = carried(&app);
    // The first click may only pick a flower that stands there.
    for _ in 0..3 {
        click(&mut app, MouseButton::Left);
    }
    let dug = carried(&app);
    assert!(dug > before, "the left button digs");
    click(&mut app, MouseButton::Right);
    app.update();
    assert_eq!(carried(&app), dug - SPADE, "the right button puts one earth down");
}

#[test]
fn the_bag_opens_while_the_world_goes_on_and_the_belt_is_saved() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    ask(&mut app, Errand::Create { name: "Bag".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    let stage = |app: &App| *app.world().resource::<State<Stage>>().get();
    let press = |app: &mut App, code: KeyCode| {
        key(app, code, ButtonState::Pressed);
        key(app, code, ButtonState::Released);
        app.update();
    };
    press(&mut app, KeyCode::KeyE);
    assert_eq!(stage(&app), Stage::Packing);
    let hour = |app: &App| app.world().resource::<Homeland>().0.clock.seconds();
    let before = hour(&app);
    app.update();
    assert!(hour(&app) > before, "time passes meanwhile");
    press(&mut app, KeyCode::Digit3);
    press(&mut app, KeyCode::Escape);
    assert_eq!(stage(&app), Stage::Playing);
    assert_eq!(app.world().resource::<Hand>().tool(), Tool::Hoe);

    app.world_mut().resource_mut::<Hand>().belt.put(Tool::Find(Find::Poppy));
    ask(&mut app, Errand::Leave);
    until(&mut app, Stage::Title);
    app.update();
    let saved = app.world().resource::<Worlds>().0[0].folder.clone();
    ask(&mut app, Errand::Open(saved));
    until(&mut app, Stage::Playing);
    assert_eq!(app.world().resource::<Hand>().tool(), Tool::Find(Find::Poppy));
}

#[test]
fn what_is_held_is_put_down_with_the_right_button() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    ask(&mut app, Errand::Create { name: "Put".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    let mut me = app.world_mut().resource_mut::<Me>();
    me.gaze.pitch = -1.0;
    me.belongings.keep(Find::Pebble, 3);
    app.world_mut().resource_mut::<Hand>().belt.take(Tool::Find(Find::Pebble));
    app.update();
    // Whatever may stand there already goes first.
    click(&mut app, MouseButton::Left);
    app.update();
    let held = |app: &App| app.world().resource::<Me>().belongings.whole(Good::Find(Find::Pebble));
    let before = held(&app);
    click(&mut app, MouseButton::Right);
    app.update();
    assert_eq!(held(&app), before - 1);
    assert_eq!(app.world().resource::<Homeland>().0.laid.iter().count(), 1);
    app.update();
    click(&mut app, MouseButton::Left);
    app.update();
    assert_eq!(held(&app), before, "the left button takes it again");
}

#[test]
fn the_window_stays_hidden_until_its_first_screen_is_drawn() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    let closed = Window { visible: false, ..Window::default() };
    let window = app.world_mut().spawn((closed, PrimaryWindow)).id();
    let visible = |app: &App| app.world().get::<Window>(window).expect("it is there").visible;
    app.update();
    assert!(!visible(&app), "nothing is drawn yet");
    let shown = (0..120).any(|_| {
        app.update();
        visible(&app)
    });
    assert!(shown, "the window never shows");
    app.world_mut().get_mut::<Window>(window).expect("it is there").visible = false;
    app.update();
    assert!(!visible(&app), "it is only shown once");
}

#[test]
fn the_function_keys_hide_photograph_and_fill_the_screen() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let mut app = start(storage.clone());
    let window = app.world_mut().spawn((Window::default(), PrimaryWindow)).id();
    let mode = |app: &App| app.world().get::<Window>(window).expect("it is open").mode;
    for in_window in [false, true] {
        key(&mut app, KeyCode::F11, ButtonState::Pressed);
        key(&mut app, KeyCode::F11, ButtonState::Released);
        assert_eq!(mode(&app) == WindowMode::Windowed, in_window);
        assert_eq!(storage.settings().windowed, in_window, "it is remembered");
    }

    ask(&mut app, Errand::Create { name: "Keys".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    let hidden = |app: &mut App| {
        // Only the layer that tells of a failed save stays, and it is empty until there is one.
        let mut flat =
            app.world_mut().query_filtered::<&Node, (Without<ChildOf>, Without<NewsLayer>)>();
        flat.iter(app.world()).all(|node| node.display == Display::None)
    };
    assert!(!hidden(&mut app));
    key(&mut app, KeyCode::F1, ButtonState::Pressed);
    assert!(hidden(&mut app));

    let path = storage.fresh_picture();
    key(&mut app, KeyCode::F2, ButtonState::Pressed);
    // Without a graphics card nobody takes the picture, so the test hands one in.
    let mut asked = app.world_mut().query_filtered::<Entity, With<Screenshot>>();
    let entity = asked.single(app.world()).expect("one picture is asked for");
    let image = Image::new_target_texture(4, 4, TextureFormat::Rgba8UnormSrgb, None);
    app.world_mut().trigger(ScreenshotCaptured { entity, image });
    let since = Instant::now();
    while !path.exists() {
        assert!(since.elapsed() < Duration::from_secs(20), "the picture is never written");
        app.update();
    }
}

#[test]
fn a_wall_goes_up_piece_by_piece_and_comes_down_again() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    ask(&mut app, Errand::Create { name: "Wall".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    let block = Piece::Plain(Form::Block, Matter::Wood);
    let mut me = app.world_mut().resource_mut::<Me>();
    me.gaze.pitch = -0.6;
    me.belongings.keep(Find::Wood, 10);
    app.world_mut().resource_mut::<Hand>().belt.take(Tool::Piece(block));
    (0..3).for_each(|_| app.update());
    let state = |app: &App| {
        let wood = app.world().resource::<Me>().belongings.whole(Good::Find(Find::Wood));
        (app.world().resource::<Homeland>().0.builds.iter().count(), wood)
    };
    for step in 1..=2 {
        click(&mut app, MouseButton::Right);
        app.update();
        assert_eq!(state(&app), (step, 10 - 2 * u32::try_from(step).expect("small")));
    }
    for left in [1, 0] {
        click(&mut app, MouseButton::Left);
        app.update();
        assert_eq!(state(&app).0, left);
    }
    assert_eq!(state(&app), (0, 10));
}

#[test]
fn a_chest_opens_and_takes_what_is_clicked() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    ask(&mut app, Errand::Create { name: "Chest".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    let mut me = app.world_mut().resource_mut::<Me>();
    me.gaze.pitch = -0.6;
    me.belongings.keep(Find::Wood, 4);
    me.belongings.keep(Find::Poppy, 6);
    app.world_mut().resource_mut::<Hand>().belt.take(Tool::Piece(Piece::Chest));
    (0..3).for_each(|_| app.update());
    for _ in 0..2 {
        // The first click builds the chest, and the second opens it.
        click(&mut app, MouseButton::Right);
        app.update();
    }
    assert_eq!(*app.world().resource::<State<Stage>>().get(), Stage::Packing);
    let place = app.world().resource::<OpenChest>().0.expect("it is open");

    let poppies = Good::Find(Find::Poppy);
    let held = |app: &App| {
        let inside = app.world().resource::<Homeland>().0.chests.inside(place);
        let stored = inside.map_or(0, |inside| inside.whole(poppies));
        (app.world().resource::<Me>().belongings.whole(poppies), stored)
    };
    let move_from = |app: &mut App, heap: Heap| {
        app.world_mut().write_message(Clicked { thing: Thing::Good(poppies), heap });
        (0..3).for_each(|_| app.update());
    };
    move_from(&mut app, Heap::Bag);
    assert_eq!(held(&app), (0, 6));
    key(&mut app, KeyCode::ShiftLeft, ButtonState::Pressed);
    move_from(&mut app, Heap::Chest);
    assert_eq!(held(&app), (1, 5));
    key(&mut app, KeyCode::ShiftLeft, ButtonState::Released);

    key(&mut app, KeyCode::KeyE, ButtonState::Pressed);
    (0..2).for_each(|_| app.update());
    assert_eq!(app.world().resource::<OpenChest>().0, None, "E closes it");
}

#[test]
fn what_is_thrown_lies_on_the_ground_and_is_picked_up_by_walking() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    ask(&mut app, Errand::Create { name: "Throw".into(), seed: "7".into() });
    until(&mut app, Stage::Playing);
    let poppies = Good::Find(Find::Poppy);
    app.world_mut().resource_mut::<Me>().belongings.keep(Find::Poppy, 5);
    app.world_mut().resource_mut::<Hand>().belt.take(Tool::Find(Find::Poppy));
    let state = |app: &App| {
        let loose = &app.world().resource::<Homeland>().0.loose;
        let lying: u32 = loose.iter().map(|(_, pile)| pile.amount()).sum();
        (app.world().resource::<Me>().belongings.whole(poppies), lying)
    };
    key(&mut app, KeyCode::KeyQ, ButtonState::Pressed);
    app.update();
    assert_eq!(state(&app), (4, 1));
    key(&mut app, KeyCode::KeyQ, ButtonState::Released);
    key(&mut app, KeyCode::ControlLeft, ButtonState::Pressed);
    key(&mut app, KeyCode::KeyQ, ButtonState::Pressed);
    app.update();
    assert_eq!(state(&app), (0, 5));
    key(&mut app, KeyCode::ControlLeft, ButtonState::Released);

    // The player goes to where they lie, as soon as they do.
    let since = Instant::now();
    while state(&app) != (5, 0) {
        assert!(since.elapsed() < Duration::from_secs(30), "they are never picked up");
        let first = app.world().resource::<Homeland>().0.loose.iter().next();
        if let Some(at) = first.map(|(_, pile)| pile.at) {
            app.world_mut().resource_mut::<Me>().body.feet = at;
        }
        app.update();
    }
}

#[test]
fn the_game_opens_in_the_language_of_its_installer() {
    let folder = tempfile::tempdir().expect("a folder");
    let storage = Storage::at(folder.path());
    let picked = |when: &str| Some(Pick { when: when.into(), who: "Ana".into() });
    let opens_in = |code: &str, pick: Option<Pick>| {
        let installer = InstallerLanguage { code: code.into(), pick };
        let launch = Launch::from_storage(storage.clone()).installed(Some(installer), "Ana");
        open(launch).world().resource::<Speech>().0
    };
    // One of the two is not the language of the computer the test runs on.
    assert_eq!(opens_in("en", None), Language::English, "a silent installation");
    assert_eq!(opens_in("gl", None), Language::Galician, "a silent installation");
    assert_eq!(opens_in("en", picked("1")), Language::English);
    assert_eq!(opens_in("gl", picked("2")), Language::Galician);
    assert_eq!(opens_in("en", None), Language::Galician, "a silent update changes nothing");
}

#[test]
fn the_field_of_view_reaches_the_eye_and_is_remembered() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    let seen = |app: &mut App| {
        let mut eyes = app.world_mut().query_filtered::<&Projection, With<Eye>>();
        match eyes.single(app.world()).expect("one eye") {
            Projection::Perspective(sight) => sight.fov.to_degrees().round(),
            _ => panic!("the eye sees in perspective"),
        }
    };
    assert_eq!(seen(&mut app).to_string(), "70");
    let mut sliders = app.world_mut().query_filtered::<Entity, With<Slider>>();
    let source = sliders.single(app.world()).expect("one slider");
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)));
    app.world_mut().trigger(ValueChange { source, value: 95.4_f32, is_final: true });
    app.update();
    assert_eq!(seen(&mut app).to_string(), "95");
    (0..8).for_each(|_| app.update());
    let mut again = start(Storage::at(folder.path()));
    assert_eq!(seen(&mut again).to_string(), "95");
}

#[test]
fn menus_and_a_game_in_the_background_draw_less() {
    assert_eq!(limit(Stage::Playing, Attention::Here), 60);
    assert!(limit(Stage::Paused, Attention::Here) < limit(Stage::Playing, Attention::Here));
    assert!(limit(Stage::Title, Attention::Elsewhere) < limit(Stage::Paused, Attention::Here));
    let growing = limit(Stage::Growing, Attention::Elsewhere);
    assert!(growing > limit(Stage::Playing, Attention::Here), "somebody waits for it");
}
