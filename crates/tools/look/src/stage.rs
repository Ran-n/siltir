/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:16.534141
+ Revised: 	2026/12/28 20:45:43.732415
*/

//! Sets each scene, waits for the land and takes the picture.

use crate::house;
use crate::plan::{Plan, Scene};
use bevy::app::AppExit;
use bevy::camera::RenderTarget;
use bevy::diagnostic::DiagnosticsStore;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use siltir_building::{Piece, Place};
use siltir_farming::{Crop, Plant, Plot, PlotPos};
use siltir_heredity::{Chance, Heritage};
use siltir_language::Language;
use siltir_realm::clock::DAY;
use siltir_realm::wilds::column_of;
use siltir_realm::{Belongings, Deed, Find, Good};
use siltir_ui_animals::sheep::sheep;
use siltir_ui_player::Eye;
use siltir_ui_screen::theme::Theme;
use siltir_ui_screen::title::Page;
use siltir_ui_screen::{WorldLine, Worlds};
use siltir_ui_shared::{
    BuiltChanged, Do, Drawn, FieldChanged, FieldOfView, Hand, Homeland, Look, Me, OpenChest,
    Speech, Stage, Tool, View, WildChanged, Worked, paint, world_is_open,
};
use siltir_world::{Ground, SPADE};
use std::path::PathBuf;

/// Seconds that light and shadows need to settle after a scene is set.
const SETTLING: f32 = 2.5;

#[derive(Resource)]
pub struct Show {
    plan: Plan,
    next: usize,
    picture: Handle<Image>,
    /// Seconds and frames since the scene was set.
    waited: (f32, u32),
    step: Step,
    /// Where the player began.
    start: Option<Vec3>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Set,
    Wait,
    Taking,
}

pub fn build(app: &mut App, plan: Plan) {
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut picture = Image::new_target_texture(plan.width, plan.height, format, None);
    picture.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let picture = app.world_mut().resource_mut::<Assets<Image>>().add(picture);
    let step = Step::Set;
    let at_title = plan.seed.is_none();
    let in_window = plan.window;
    app.insert_resource(Show { plan, next: 0, picture, waited: (0.0, 0), step, start: None });
    if !in_window {
        app.add_systems(PostStartup, aim_camera);
    }
    app.add_systems(PreUpdate, (crate::updates::show_updates, crate::licence::show_licence));
    if at_title {
        app.insert_resource(some_worlds());
        app.add_systems(Update, direct_title);
    } else {
        app.add_systems(Update, direct.run_if(world_is_open));
        let portray = portray.before(TransformSystems::Propagate).run_if(world_is_open);
        app.add_systems(PostUpdate, portray);
    }
}

fn aim_camera(show: Res<Show>, eye: Single<Entity, With<Eye>>, mut commands: Commands) {
    commands.entity(*eye).insert(RenderTarget::Image(show.picture.clone().into()));
}

/// Sheep are only shapes so far, so they stand still.
fn bring_sheep(
    world: (Res<Homeland>, Res<Me>),
    worked: Res<Worked>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let (homeland, me) = world;
    let flock = [
        (1.25, -0.5, 0x00FF_F6E6, 1.0),
        (-1.45, 0.3, 0x00D8_B4F0, 0.95),
        (0.75, 1.0, 0x00FF_F6E6, 0.55),
    ];
    for (index, (right, back, wool, size)) in flock.into_iter().enumerate() {
        let place = me.body.feet + me.gaze.heading() * Vec3::new(right, 0.0, back);
        let floor = homeland.0.land.floor_below(place + Vec3::Y * 2.0, 5.0).unwrap_or(place.y);
        let turn = me.gaze.heading() * Quat::from_rotation_y(0.3 + right * 0.3);
        commands.spawn((
            Drawn,
            Mesh3d(meshes.add(sheep(index as u64 + 1, paint(wool)).worked())),
            MeshMaterial3d(worked.0.clone()),
            Transform::from_translation(place.with_y(floor))
                .with_rotation(turn)
                .with_scale(Vec3::splat(size)),
        ));
    }
}

/// Puts the camera in front of the farmer for a portrait.
fn portray(show: Res<Show>, me: Res<Me>, mut eye: Single<&mut Transform, With<Eye>>) {
    let scene = show.plan.scenes.get(show.next);
    let Some(round) = scene.and_then(|scene| scene.portrait) else { return };
    let middle = me.body.feet + Vec3::Y * 0.85;
    let away = me.gaze.heading()
        * Quat::from_rotation_y(round.to_radians())
        * Vec3::Z
        * if scene.is_some_and(|scene| scene.sheep) { 3.6 } else { 2.3 };
    **eye = Transform::from_translation(middle + away + Vec3::Y * 0.35).looking_at(middle, Vec3::Y);
}

/// Everything a scene can change.
#[derive(bevy::ecs::system::SystemParam)]
struct Props<'w, 's> {
    homeland: ResMut<'w, Homeland>,
    me: ResMut<'w, Me>,
    hand: ResMut<'w, Hand>,
    look: ResMut<'w, Look>,
    speech: ResMut<'w, Speech>,
    theme: ResMut<'w, Theme>,
    keys: ResMut<'w, ButtonInput<KeyCode>>,
    sight: ResMut<'w, FieldOfView>,
    next: ResMut<'w, NextState<Stage>>,
    asked: MessageWriter<'w, Do>,
    field: MessageWriter<'w, FieldChanged>,
    built: MessageWriter<'w, BuiltChanged>,
    look_again: MessageWriter<'w, WildChanged>,
    chest: ResMut<'w, OpenChest>,
    flat: Query<'w, 's, &'static mut Node, Without<ChildOf>>,
}

/// Worlds to list on the start screen, which has none of its own here.
fn some_worlds() -> Worlds {
    let line = |name: &str, day| WorldLine {
        folder: PathBuf::from(name),
        told: Ok((name.to_owned(), day)),
    };
    Worlds(vec![line("Riverside", 12), line("Hills", 3)])
}

fn direct_title(
    (time, timings): (Res<Time<Real>>, Res<DiagnosticsStore>),
    mut show: ResMut<Show>,
    mut choices: (ResMut<Look>, ResMut<Speech>, ResMut<Theme>, ResMut<Page>),
    mut commands: Commands,
) {
    let Some(scene) = show.scene(&mut commands) else { return };
    if show.step == Step::Set {
        choices.3.set_if_neq(if scene.form { Page::NewWorld } else { Page::Worlds });
        if let Some(code) = &scene.look {
            choices.0.set_if_neq(Look::from_code(code));
        }
        scene.choose(&mut choices.1, &mut choices.2);
        show.step = Step::Wait;
        show.waited = (0.0, 0);
    }
    show.wait((&time, &timings), &scene, &mut commands);
}

fn direct(
    now: (Res<Time<Real>>, Res<State<Stage>>, Res<DiagnosticsStore>),
    mut show: ResMut<Show>,
    mut props: Props,
    mut commands: Commands,
) {
    let (time, stage, timings) = now;
    if *stage.get() == Stage::Growing {
        return;
    }
    let Some(scene) = show.scene(&mut commands) else { return };
    let start = *show.start.get_or_insert(props.me.body.feet);
    let restyled = scene.look.as_deref().map(Look::from_code).filter(|look| *look != *props.look);
    if let Some(look) = restyled {
        // The world is drawn again first, and the scene is set once it is there.
        *props.look = look;
        props.next.set(Stage::Growing);
        return;
    }
    if show.step == Step::Set {
        info!("world ready {:.1} s after the start", time.elapsed_secs());
        props.set(&scene, start);
        if scene.sheep {
            commands.run_system_cached(bring_sheep);
        }
        show.step = Step::Wait;
        show.waited = (0.0, 0);
    } else if scene.lift > 0.0 {
        props.hover(&scene, start);
    }
    show.wait((&time, &timings), &scene, &mut commands);
}

impl Scene {
    /// Makes the choices a person makes in the menus.
    fn choose(&self, speech: &mut Speech, theme: &mut Theme) {
        if let Some(code) = &self.language {
            speech.0 = Language::from_code(code);
        }
        *theme = if self.light { Theme::LIGHT } else { Theme::DARK };
    }
}

impl Show {
    /// Whether the scenes are of a world, and not of the start screen.
    pub const fn in_world(&self) -> bool {
        self.plan.seed.is_some()
    }

    /// The scene that is being set or shown.
    pub fn now(&self) -> Option<&Scene> {
        self.plan.scenes.get(self.next)
    }

    /// The scene to show now. After the last one the program ends.
    fn scene(&self, commands: &mut Commands) -> Option<Scene> {
        let scene = self.plan.scenes.get(self.next).cloned();
        if scene.is_none() {
            commands.write_message(AppExit::Success);
        }
        scene
    }

    /// Takes the picture once everything has settled.
    fn wait(&mut self, (time, timings): Clocks, scene: &Scene, commands: &mut Commands) {
        if self.step != Step::Wait {
            return;
        }
        if time.delta_secs() > 0.4 {
            warn!("one frame took {:.1} s", time.delta_secs());
        }
        self.waited.0 += time.delta_secs();
        self.waited.1 += 1;
        if self.waited.0 >= SETTLING + scene.wait {
            let speed = f64::from(self.waited.1) / f64::from(self.waited.0);
            info!("{}: {speed:.0} frames a second; {}", scene.file.display(), costs(timings));
            take(commands, self, scene);
            self.step = Step::Taking;
        }
    }
}

/// The time itself, and how long each part of drawing takes.
type Clocks<'a> = (&'a Time<Real>, &'a DiagnosticsStore);

/// The milliseconds of the graphics card for one frame, the slowest parts first.
fn costs(timings: &DiagnosticsStore) -> String {
    let parts = timings.iter().filter_map(|part| {
        let name = part.path().as_str().strip_prefix("render/")?.strip_suffix("/elapsed_gpu")?;
        Some((name, part.average()?))
    });
    let mut parts: Vec<(&str, f64)> = parts.filter(|part| part.1 >= 0.05).collect();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    parts.iter().map(|(name, cost)| format!("{name} {cost:.1} ms")).collect::<Vec<_>>().join(", ")
}

fn take(commands: &mut Commands, show: &Show, scene: &Scene) {
    commands
        .spawn(if show.plan.window {
            Screenshot::primary_window()
        } else {
            Screenshot::image(show.picture.clone())
        })
        .observe(save_to_disk(scene.file.clone()))
        .observe(|_: On<ScreenshotCaptured>, mut show: ResMut<Show>| {
            show.next += 1;
            show.step = Step::Set;
        });
}

/// The columns of chunks around a place.
fn columns_near(place: Vec3) -> std::collections::HashSet<IVec2> {
    let middle = column_of(place.xz());
    (0..9).map(|index| middle + IVec2::new(index % 3 - 1, index / 3 - 1)).collect()
}

impl Props<'_, '_> {
    fn set(&mut self, scene: &Scene, start: Vec3) {
        *self.next = NextState::PendingIfDifferent(match scene {
            Scene { paused: true, .. } => Stage::Paused,
            Scene { bag: true, .. } => Stage::Packing,
            _ => Stage::Playing,
        });
        let place = start + Vec3::new(scene.at[0], 0.0, scene.at[1]);
        let land = &self.homeland.0.land;
        let form = land.strata().landforms.at(place.xz());
        let floor = land.floor_below(place.with_y(form.height + 3.0), 40.0).unwrap_or(form.height);
        self.me.body.feet = place.with_y(floor.max(-1.0) + 0.05 + scene.lift);
        self.me.body.velocity = Vec3::ZERO;
        self.me.gaze.yaw = scene.turn.to_radians();
        self.me.gaze.pitch = scene.tilt.to_radians();
        self.me.view = match scene {
            Scene { from_front: true, .. } => View::FromFront,
            Scene { from_behind: true, .. } => View::FromBehind,
            _ => View::ThroughTheEyes,
        };
        let field = scene.field_of_view.map(FieldOfView::of_degrees).unwrap_or_default();
        self.sight.set_if_neq(field);
        self.fill_hands(scene);
        scene.choose(&mut self.speech, &mut self.theme);
        if let Some(hour) = scene.hour {
            let now = f64::from(self.homeland.0.clock.part_of_day());
            let ahead = (f64::from(hour) / 24.0 - now).rem_euclid(1.0) * DAY;
            #[expect(clippy::cast_possible_truncation, reason = "less than one day")]
            self.homeland.0.clock.pass(ahead as f32);
        }
        self.keys.release_all();
        let held = [(scene.crouch, KeyCode::ShiftLeft), (scene.walk, KeyCode::KeyW)];
        held.into_iter().filter(|key| key.0).for_each(|key| self.keys.press(key.1));
        for mut node in &mut self.flat {
            node.display = if scene.bare { Display::None } else { Display::Flex };
        }
        if scene.field {
            self.plant_field();
        }
        if scene.dig {
            self.dig_and_heap();
        }
    }

    fn hover(&mut self, scene: &Scene, start: Vec3) {
        let place = start + Vec3::new(scene.at[0], 0.0, scene.at[1]);
        let form = self.homeland.0.land.strata().landforms.at(place.xz());
        self.me.body.feet = place.with_y(form.height.max(0.0) + scene.lift);
        self.me.body.velocity = Vec3::ZERO;
    }

    fn fill_hands(&mut self, scene: &Scene) {
        if let Some(number) = scene.tool {
            self.hand.belt.choose(number - 1);
        }
        if let Some(find) = scene.hold {
            self.hand.belt.take(Tool::Find(find));
        }
        if let Some(piece) = scene.piece.and_then(|number| Piece::every().nth(number - 1)) {
            self.hand.belt.take(Tool::Piece(piece));
            self.fill_bag();
        }
        if scene.house {
            house::build(&mut self.homeland.0, self.me.body.feet);
            self.look_again.write(WildChanged(columns_near(self.me.body.feet)));
            self.homeland.0.builds.iter().for_each(|(place, _)| {
                self.built.write(BuiltChanged(place));
            });
        }
        if scene.chest {
            self.fill_chest();
        }
        if scene.bag {
            self.fill_bag();
        }
        if scene.lay {
            self.lay_things();
        }
        if scene.loose {
            self.drop_things();
        }
        if scene.chute {
            self.build_chute();
        }
    }

    fn fill_bag(&mut self) {
        let own = &mut self.me.belongings;
        for (number, ground) in (1_u32..).zip(Ground::ALL) {
            own.bag.add(ground, number * SPADE * 3 / 2);
        }
        Crop::ALL.iter().for_each(|crop| *own.crops.entry(*crop).or_default() += 7);
        (1_u32..).zip(Find::ALL).for_each(|(number, find)| own.keep(find, number * 2));
    }

    /// Puts half of what is in the bag into the first chest, and opens it.
    fn fill_chest(&mut self) {
        self.fill_bag();
        let mut pieces = self.homeland.0.builds.iter();
        let Some((place, _)) = pieces.find(|(_, built)| built.piece == Piece::Chest) else {
            return;
        };
        for (good, amount) in self.me.belongings.goods() {
            self.asked.write(Do(Deed::Store(place, good, amount / 2)));
        }
        self.chest.0 = Some(place);
    }

    fn lay_things(&mut self) {
        let kinds = Find::ALL.into_iter().filter(|find| find.wild_kind().is_some());
        for (number, find) in (0_u8..).zip(kinds) {
            self.me.belongings.keep(find, 1);
            let (row, column) = (f32::from(number / 5), f32::from(number % 5));
            let at = self.ahead(2.2 + row * 1.1, (column - 2.0) * 1.05);
            let at =
                self.homeland.0.land.floor_below(at + Vec3::Y * 2.0, 5.0).map(|y| at.with_y(y));
            if let Some(at) = at {
                self.asked.write(Do(Deed::Lay(at, find)));
            }
        }
    }

    /// One of every kind, and heaps of a few of them.
    fn drop_things(&mut self) {
        for (number, good) in (0_u8..).zip(Good::every()) {
            let (row, column) = (f32::from(number / 7), f32::from(number % 7));
            let at = self.ahead(2.0 + row * 0.8, (column - 3.0) * 0.6) + Vec3::Y * 1.2;
            let count = if number % 4 == 3 { 20 } else { 1 };
            self.let_go(good, count, at);
        }
    }

    fn let_go(&mut self, good: Good, count: u32, at: Vec3) {
        self.fill_bag();
        let mut one = Belongings::default();
        self.me.belongings.hand_over(&mut one, (good, count * good.one()), None);
        self.homeland.0.loose.restore(one, at);
    }

    fn build_chute(&mut self) {
        let realm = &mut self.homeland.0;
        house::build_chute(realm, self.me.body.feet);
        self.look_again.write(WildChanged(columns_near(self.me.body.feet)));
        self.homeland.0.builds.iter().for_each(|(place, _)| {
            self.built.write(BuiltChanged(place));
        });
        let top = Place::at(self.me.body.feet + Vec3::new(0.0, 0.3, -7.0)).up(9).foot();
        let kinds = Good::every().filter(|good| matches!(good, Good::Crop(_) | Good::Find(_)));
        for (number, good) in (0_u8..).zip(kinds) {
            let aside = f32::from(number % 3) - 1.0;
            self.let_go(good, 1, top + Vec3::new(aside * 0.25, f32::from(number) * 1.5, 0.0));
        }
    }

    fn ahead(&self, forth: f32, right: f32) -> Vec3 {
        self.me.body.feet + self.me.gaze.heading() * Vec3::new(right, 0.0, -forth)
    }

    fn plant_field(&mut self) {
        let mut chance = Chance::new(5);
        for number in 0_u8..9 * 12 {
            let (row, column) = (number / 12, number % 12);
            let at = self.ahead(2.6 + f32::from(row), f32::from(column) - 5.5);
            let heritage = Heritage::wild(&mut chance);
            let growth = (0.1 + f32::from(row) * 0.13).min(1.0);
            let plant = Plant { crop: Crop::ALL[usize::from(column / 3)], heritage, growth };
            let moisture = if row % 2 == 0 { 200.0 } else { 0.0 };
            if let Some(height) = self.homeland.0.land.floor_below(at + Vec3::Y * 2.0, 5.0) {
                let plot = Plot { height, moisture, plant: Some(plant) };
                self.homeland.0.field.restore(PlotPos::at(at), plot);
            }
        }
        self.field.write(FieldChanged);
    }

    fn dig_and_heap(&mut self) {
        let land = &self.homeland.0.land;
        let floor = |at: Vec3, down: f32| {
            let y = land.floor_below(at + Vec3::Y * 3.0, 9.0).unwrap_or(at.y);
            at.with_y(y - down)
        };
        let mut deeds = Vec::new();
        for step in 0_u8..14 {
            let away = f32::from(step % 4) * 0.55;
            let down = f32::from(step / 4) * 0.5;
            deeds.push(Deed::Dig(floor(self.ahead(3.6 + away, -1.4), down)));
        }
        let heap = floor(self.ahead(4.2, 1.6), 0.0);
        for step in 0_u8..12 {
            deeds.push(Deed::Fill(heap + Vec3::Y * f32::from(step) * 0.1, Ground::Soil));
        }
        self.asked.write_batch(deeds.into_iter().map(Do));
    }
}
