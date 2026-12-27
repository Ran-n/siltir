//! What ground and water look like to the graphics card.

use bevy::asset::embedded_asset;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

/// Adds grain, bumps and moss to the ground.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub struct GroundDetail {}

impl MaterialExtension for GroundDetail {
    fn fragment_shader() -> ShaderRef {
        "embedded://siltir_ui_land/ground.wesl".into()
    }
}

/// Adds waves, depth and foam to water.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub struct WaterDetail {}

impl MaterialExtension for WaterDetail {
    fn fragment_shader() -> ShaderRef {
        "embedded://siltir_ui_land/water.wesl".into()
    }
}

pub type GroundMaterial = ExtendedMaterial<StandardMaterial, GroundDetail>;
pub type WaterMaterial = ExtendedMaterial<StandardMaterial, WaterDetail>;

/// The one material of all ground, and the one of all water.
#[derive(Resource)]
pub struct LandMaterials {
    pub ground: Handle<GroundMaterial>,
    pub water: Handle<WaterMaterial>,
}

pub fn build(app: &mut App) {
    embedded_asset!(app, "ground.wesl");
    embedded_asset!(app, "water.wesl");
    app.add_plugins((
        MaterialPlugin::<GroundMaterial>::default(),
        MaterialPlugin::<WaterMaterial>::default(),
    ));
    app.add_systems(PreStartup, make_materials);
}

fn make_materials(
    mut commands: Commands,
    mut grounds: ResMut<Assets<GroundMaterial>>,
    mut waters: ResMut<Assets<WaterMaterial>>,
) {
    let ground = StandardMaterial { reflectance: 0.25, ..StandardMaterial::default() };
    let water = StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        reflectance: 0.45,
        cull_mode: None,
        ..StandardMaterial::default()
    };
    commands.insert_resource(LandMaterials {
        ground: grounds.add(GroundMaterial { base: ground, extension: GroundDetail {} }),
        water: waters.add(WaterMaterial { base: water, extension: WaterDetail {} }),
    });
}
