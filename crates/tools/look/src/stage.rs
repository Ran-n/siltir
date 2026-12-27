//! Sets each scene, waits for the land and takes the picture.

use crate::plan::{Plan, Scene};
use bevy::app::AppExit;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use siltir_farming::{Crop, Plant, Plot, PlotPos};
use siltir_heredity::{Chance, Heritage};
use siltir_language::Language;
use siltir_realm::Deed;
use siltir_realm::clock::DAY;
use siltir_ui_animals::sheep::sheep;
use siltir_ui_player::{Eye, keys::Wish};
use siltir_ui_screen::theme::Theme;
use siltir_ui_shared::{Do, FieldChanged, Hand, Homeland, Me, Speech, Stage, Tool, View, Worked, paint};
use siltir_world::Ground;

/// Seconds that light and shadows need to settle after a scene is set.
const SETTLING: f32 = 2.5;

#[derive(Resource)]
struct Show {
    plan: Plan,
    next: usize,
    picture: Handle<Image>,
    /// Seconds and frames since the scene was set.
    waited: (f32, u32),
    step: Step,
    start: Vec3,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Set,
    Wait,
    Taking,
}

pub fn build(app: &mut App, plan: Plan) {
    let start = app.world().resource::<Me>().body.feet;
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut picture = Image::new_target_texture(plan.width, plan.height, format, None);
    picture.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let picture = app.world_mut().resource_mut::<Assets<Image>>().add(picture);
    let step = Step::Set;
    app.insert_resource(Show { plan, next: 0, picture, waited: (0.0, 0), step, start });
    app.add_systems(PostStartup, aim_camera);
    app.add_systems(Update, direct);
    app.add_systems(PostUpdate, portray.before(TransformSystems::Propagate));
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
    let flock = [(1.25, -0.5, 0x00FF_F6E6, 1.0), (-1.45, 0.3, 0x00D8_B4F0, 0.95), (0.75, 1.0, 0x00FF_F6E6, 0.55)];
    for (index, (right, back, wool, size)) in flock.into_iter().enumerate() {
        let place = me.body.feet + me.gaze.heading() * Vec3::new(right, 0.0, back);
        let floor = homeland.0.land.floor_below(place + Vec3::Y * 2.0, 5.0).unwrap_or(place.y);
        let turn = me.gaze.heading() * Quat::from_rotation_y(2.75 + right * 0.22);
        commands.spawn((
            Mesh3d(meshes.add(sheep(index as u64 + 1, paint(wool)).worked())),
            MeshMaterial3d(worked.0.clone()),
            Transform::from_translation(place.with_y(floor)).with_rotation(turn).with_scale(Vec3::splat(size)),
        ));
    }
}

/// Puts the camera in front of the farmer for a portrait.
fn portray(show: Res<Show>, me: Res<Me>, mut eye: Single<&mut Transform, With<Eye>>) {
    let scene = show.plan.scenes.get(show.next);
    let Some(round) = scene.and_then(|scene| scene.portrait) else { return };
    let middle = me.body.feet + Vec3::Y * 0.85;
    let away = me.gaze.heading() * Quat::from_rotation_y(round.to_radians()) * Vec3::Z * if scene.is_some_and(|scene| scene.sheep) { 3.6 } else { 2.3 };
    **eye = Transform::from_translation(middle + away + Vec3::Y * 0.35).looking_at(middle, Vec3::Y);
}

/// Everything a scene can change.
#[derive(bevy::ecs::system::SystemParam)]
struct Props<'w, 's> {
    homeland: ResMut<'w, Homeland>,
    me: ResMut<'w, Me>,
    hand: ResMut<'w, Hand>,
    speech: ResMut<'w, Speech>,
    theme: ResMut<'w, Theme>,
    wish: ResMut<'w, Wish>,
    next: ResMut<'w, NextState<Stage>>,
    asked: MessageWriter<'w, Do>,
    field: MessageWriter<'w, FieldChanged>,
    flat: Query<'w, 's, &'static mut Node, Without<ChildOf>>,
}

fn direct(
    time: Res<Time<Real>>,
    stage: Res<State<Stage>>,
    mut show: ResMut<Show>,
    mut props: Props,
    mut commands: Commands,
) {
    if *stage.get() == Stage::Growing {
        return;
    }
    let Some(scene) = show.plan.scenes.get(show.next).cloned() else {
        commands.write_message(AppExit::Success);
        return;
    };
    match show.step {
        Step::Set => {
            info!("world ready {:.1} s after the start", time.elapsed_secs());
            props.set(&scene, show.start);
            if scene.sheep {
                commands.run_system_cached(bring_sheep);
            }
            show.step = Step::Wait;
            show.waited = (0.0, 0);
        }
        Step::Wait => {
            if scene.lift > 0.0 {
                props.hover(&scene, show.start);
            }
            if time.delta_secs() > 0.4 {
                warn!("one frame took {:.1} s", time.delta_secs());
            }
            show.waited.0 += time.delta_secs();
            show.waited.1 += 1;
            if show.waited.0 >= SETTLING + scene.wait {
                let speed = f64::from(show.waited.1) / f64::from(show.waited.0);
                info!("{}: {speed:.0} frames a second", scene.file.display());
                take(&mut commands, &show, &scene);
                show.step = Step::Taking;
            }
        }
        Step::Taking => {}
    }
}

fn take(commands: &mut Commands, show: &Show, scene: &Scene) {
    commands
        .spawn(Screenshot::image(show.picture.clone()))
        .observe(save_to_disk(scene.file.clone()))
        .observe(|_: On<ScreenshotCaptured>, mut show: ResMut<Show>| {
            show.next += 1;
            show.step = Step::Set;
        });
}

impl Props<'_, '_> {
    fn set(&mut self, scene: &Scene, start: Vec3) {
        self.next.set(if scene.paused { Stage::Paused } else { Stage::Playing });
        let place = start + Vec3::new(scene.at[0], 0.0, scene.at[1]);
        let land = &self.homeland.0.land;
        let form = land.strata().landforms.at(place.xz());
        let floor = land.floor_below(place.with_y(form.height + 3.0), 40.0).unwrap_or(form.height);
        self.me.body.feet = place.with_y(floor.max(-1.0) + 0.05 + scene.lift);
        self.me.body.velocity = Vec3::ZERO;
        self.me.gaze.yaw = scene.turn.to_radians();
        self.me.gaze.pitch = scene.tilt.to_radians();
        self.me.view = if scene.from_behind { View::FromBehind } else { View::ThroughTheEyes };
        if let Some(tool) = scene.tool.and_then(|number| Tool::ALL.get(number - 1)) {
            self.hand.tool = *tool;
        }
        if let Some(code) = &scene.language {
            self.speech.0 = Language::from_code(code);
        }
        *self.theme = if scene.light { Theme::LIGHT } else { Theme::DARK };
        if let Some(hour) = scene.hour {
            let now = f64::from(self.homeland.0.clock.part_of_day());
            let ahead = (f64::from(hour) / 24.0 - now).rem_euclid(1.0) * DAY;
            #[expect(clippy::cast_possible_truncation, reason = "less than one day")]
            self.homeland.0.clock.pass(ahead as f32);
        }
        self.wish.0.walk = if scene.walk { Vec2::Y } else { Vec2::ZERO };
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

    fn ahead(&self, forth: f32, right: f32) -> Vec3 {
        self.me.body.feet + self.me.gaze.heading() * Vec3::new(right, 0.0, -forth)
    }

    fn plant_field(&mut self) {
        let mut chance = Chance::new(5);
        for row in 0_u8..9 {
            for column in 0_u8..12 {
                let at = self.ahead(2.6 + f32::from(row), f32::from(column) - 5.5);
                let Some(height) = self.homeland.0.land.floor_below(at + Vec3::Y * 2.0, 5.0) else {
                    continue;
                };
                let crop = Crop::ALL[usize::from(column / 3)];
                let plant = Plant {
                    crop,
                    heritage: Heritage::wild(&mut chance),
                    growth: 0.1 + f32::from(row) * 0.13,
                };
                let plant = Plant { growth: plant.growth.min(1.0), ..plant };
                let moisture = if row % 2 == 0 { 200.0 } else { 0.0 };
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
