//! The one material of everything made by hand, and of bark.

use bevy::asset::embedded_asset;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

/// Adds weave, grain, scratches and cracks, after what each part is made of.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub struct WorkedDetail {}

impl MaterialExtension for WorkedDetail {
    fn fragment_shader() -> ShaderRef {
        "embedded://siltir_ui_shared/worked.wesl".into()
    }
}

/// For meshes made with [`crate::Shape::worked`].
pub type WorkedMaterial = ExtendedMaterial<StandardMaterial, WorkedDetail>;

/// The material itself. One is enough, because the meshes carry colour and stuff.
#[derive(Resource, Clone)]
pub struct Worked(pub Handle<WorkedMaterial>);

pub fn build(app: &mut App) {
    embedded_asset!(app, "worked.wesl");
    app.add_plugins(MaterialPlugin::<WorkedMaterial>::default());
    app.add_systems(PreStartup, |mut commands: Commands, mut all: ResMut<Assets<WorkedMaterial>>| {
        let base =
            StandardMaterial { reflectance: 0.35, cull_mode: None, ..StandardMaterial::default() };
        commands.insert_resource(Worked(all.add(WorkedMaterial { base, extension: WorkedDetail {} })));
    });
}
