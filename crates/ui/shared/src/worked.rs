/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.594023
+ Revised: 	2026/12/27 19:49:24.594023
*/

//! The one material of everything made by hand, and of bark.

use crate::stage::Stage;
use crate::style::Look;
use bevy::asset::embedded_asset;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

/// Adds weave, grain, scratches and cracks, after what each part is made of.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub struct WorkedDetail {
    #[uniform(100)]
    look: Vec4,
}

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
    app.add_systems(PreStartup, make);
    app.add_systems(OnEnter(Stage::Growing), restyle);
}

fn make(mut commands: Commands, mut all: ResMut<Assets<WorkedMaterial>>) {
    let base =
        StandardMaterial { reflectance: 0.35, cull_mode: None, ..StandardMaterial::default() };
    let extension = WorkedDetail::default();
    commands.insert_resource(Worked(all.add(WorkedMaterial { base, extension })));
}

fn restyle(look: Res<Look>, worked: Res<Worked>, mut all: ResMut<Assets<WorkedMaterial>>) {
    if let Some(mut material) = all.get_mut(&worked.0) {
        material.extension.look = look.for_shaders();
    }
}
