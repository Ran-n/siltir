/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.088511
+ Revised: 	2026/12/27 19:49:19.088511
*/

//! Sun, moon, sky and clouds.

use bevy::asset::embedded_asset;
use bevy::camera::Exposure;
use bevy::light::atmosphere::ScatteringMedium;
use bevy::light::light_consts::lux;
use bevy::light::{
    Atmosphere, CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, SunDisk,
};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use siltir_ui_shared::{Homeland, Me, world_is_open};
use siltir_world::noise::{lerp, ramp};
use std::f32::consts::TAU;

const CLOUD_HEIGHT: f32 = 620.0;
const MOONLIGHT: f32 = 1100.0;
/// The faint light from everywhere that keeps nights playable.
const STARLIGHT: f32 = 130.0;

#[derive(Component)]
struct Sun;

#[derive(Component)]
struct Moon;

#[derive(Component)]
struct Clouds;

/// The colours of the clouds.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct CloudMaterial {
    #[uniform(0)]
    light: Vec4,
    #[uniform(0)]
    shade: Vec4,
}

impl Material for CloudMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://siltir_ui_nature/clouds.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
}

/// The light at one time of the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Daylight {
    /// The way to the sun.
    pub sun: Vec3,
    /// How much of the day's light there is, from 0 at night to 1.
    pub day: f32,
}

impl Daylight {
    /// The light at a part of the day, from 0 at midnight through a half at noon.
    #[must_use]
    pub fn at(part_of_day: f32) -> Self {
        let turn = (part_of_day - 0.25) * TAU;
        // The sun crosses the south, so that even noon has shadows with a side.
        let sun = Vec3::new(turn.cos(), turn.sin() * 0.86, turn.sin().abs().mul_add(0.42, 0.12));
        let sun = sun.normalize();
        Self { sun, day: ramp(sun.y, -0.24, 0.10) }
    }

    /// How sensitive the eye is: far more at night.
    #[must_use]
    pub fn exposure(self) -> f32 {
        lerp(8.3, 13.1, self.day)
    }
}

pub fn build(app: &mut App) {
    embedded_asset!(app, "clouds.wesl");
    app.add_plugins(MaterialPlugin::<CloudMaterial>::default());
    app.insert_resource(GlobalAmbientLight::NONE);
    app.insert_resource(DirectionalLightShadowMap { size: 4096 });
    app.add_systems(Startup, (raise_sky, raise_clouds));
    app.add_systems(Update, (turn_sky, light_clouds).run_if(world_is_open));
}

fn raise_sky(mut commands: Commands, mut mediums: ResMut<Assets<ScatteringMedium>>) {
    commands.spawn(Atmosphere::earth(mediums.add(ScatteringMedium::earth(256, 256))));
    let shadows = CascadeShadowConfigBuilder {
        num_cascades: 4,
        first_cascade_far_bound: 9.0,
        maximum_distance: 190.0,
        ..CascadeShadowConfigBuilder::default()
    };
    let sun = DirectionalLight {
        illuminance: lux::RAW_SUNLIGHT,
        shadow_maps_enabled: true,
        ..DirectionalLight::default()
    };
    commands.spawn((Sun, sun, SunDisk::EARTH, shadows.build()));
    let moon = DirectionalLight {
        color: Color::srgb(0.72, 0.82, 1.0),
        illuminance: 0.0,
        ..DirectionalLight::default()
    };
    commands.spawn((Moon, moon));
}

fn raise_clouds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CloudMaterial>>,
) {
    let sheet = Plane3d::new(Vec3::NEG_Y, Vec2::splat(9000.0));
    commands.spawn((
        Clouds,
        Mesh3d(meshes.add(sheet)),
        MeshMaterial3d(materials.add(CloudMaterial { light: Vec4::ONE, shade: Vec4::ONE })),
        NotShadowCaster,
        Transform::from_xyz(0.0, CLOUD_HEIGHT, 0.0),
    ));
}

type SunOnly = (With<Sun>, Without<Moon>);

fn turn_sky(
    homeland: Res<Homeland>,
    mut sun: Single<(&mut Transform, &mut DirectionalLight), SunOnly>,
    mut moon: Single<(&mut Transform, &mut DirectionalLight), With<Moon>>,
    mut eyes: (Query<&mut Exposure>, ResMut<GlobalAmbientLight>),
) {
    let light = Daylight::at(homeland.0.clock.part_of_day());
    *sun.0 = Transform::IDENTITY.looking_to(-light.sun, Vec3::Y);
    // Below the horizon the sun still colours the sky for a while. The air itself keeps its
    // light off the ground by then.
    let up = ramp(light.sun.y, -0.22, -0.06);
    sun.1.illuminance = lux::RAW_SUNLIGHT * up.max(0.0005);
    sun.1.shadow_maps_enabled = up > 0.0;
    let over = Vec3::new(-light.sun.x * 0.6, 0.75, -0.35).normalize();
    *moon.0 = Transform::IDENTITY.looking_to(-over, Vec3::Y);
    moon.1.illuminance = MOONLIGHT * (1.0 - light.day);
    moon.1.shadow_maps_enabled = up <= 0.0;
    eyes.1.color = Color::srgb(0.55, 0.68, 1.0);
    eyes.1.brightness = STARLIGHT * (1.0 - light.day);
    for mut exposure in &mut eyes.0 {
        exposure.ev100 = light.exposure();
    }
}

fn light_clouds(
    homeland: Res<Homeland>,
    me: Res<Me>,
    mut clouds: Single<(&mut Transform, &MeshMaterial3d<CloudMaterial>), With<Clouds>>,
    mut materials: ResMut<Assets<CloudMaterial>>,
) {
    let feet = me.body.feet;
    clouds.0.translation = Vec3::new(feet.x, CLOUD_HEIGHT, feet.z);
    let light = Daylight::at(homeland.0.clock.part_of_day());
    let low = ramp(light.sun.y, 0.42, 0.02);
    let white = Vec3::splat(1.0).lerp(Vec3::new(1.0, 0.62, 0.40), low);
    let bright = lerp(12.0, 24_000.0, light.day * light.day);
    let grey = Vec3::new(0.62, 0.69, 0.80).lerp(Vec3::new(0.50, 0.42, 0.50), low);
    if let Some(mut material) = materials.get_mut(&clouds.1.0) {
        material.light = (white * bright).extend(1.0 - light.day);
        material.shade = (grey * bright * 0.62).extend(0.0);
    }
}
