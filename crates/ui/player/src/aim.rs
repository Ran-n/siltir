//! Finds the ground the player looks at and marks it.

use crate::Step;
use crate::camera::Eye;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use siltir_farming::PlotPos;
use siltir_player::body::EYES;
use siltir_ui_shared::{Aim, Aimed, Hand, Homeland, Me, Stage};
use siltir_world::{CELL, Land};

/// How far an arm and a tool reach, in metres.
const REACH: f32 = 4.6;

#[derive(Component)]
struct Ring;

#[derive(Component)]
struct Square;

pub fn build(app: &mut App) {
    app.add_systems(Startup, make_marks);
    app.add_systems(Update, (aim, show_marks).chain().in_set(Step::Aim));
}

fn make_marks(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let white = MeshMaterial3d(materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.85),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        fog_enabled: false,
        depth_bias: 400.0,
        ..StandardMaterial::default()
    }));
    let ring = Torus { minor_radius: 0.016, major_radius: 0.52 };
    let hidden = (Visibility::Hidden, NotShadowCaster);
    commands.spawn((Ring, Mesh3d(meshes.add(ring)), white.clone(), hidden.clone()));
    let bar = meshes.add(Cuboid::new(1.0, 0.025, 0.035));
    let square = commands.spawn((Square, Transform::default(), Visibility::Hidden)).id();
    for side in 0_u8..4 {
        let turn = Quat::from_rotation_y(f32::from(side) * std::f32::consts::FRAC_PI_2);
        let place = Transform::from_translation(turn * Vec3::Z * 0.5).with_rotation(turn);
        commands.spawn((Mesh3d(bar.clone()), white.clone(), NotShadowCaster, place, ChildOf(square)));
    }
}

fn aim(
    eye: Single<&Transform, With<Eye>>,
    homeland: Res<Homeland>,
    me: Res<Me>,
    mut aim: ResMut<Aim>,
) {
    let head = me.body.feet + Vec3::Y * EYES;
    let way = eye.forward().as_vec3();
    // From behind, the search starts level with the farmer, not at the camera.
    let start = eye.translation + way * (head - eye.translation).dot(way).max(0.0);
    let land = &homeland.0.land;
    let found = land.aim(start, way, REACH).filter(|point| point.distance(head) < REACH + 0.6);
    aim.set_if_neq(Aim(found.map(|point| Aimed { point, up: facing(land, point) })));
}

fn facing(land: &Land, point: Vec3) -> Vec3 {
    let across = |axis: Vec3| land.density(point - axis * CELL) - land.density(point + axis * CELL);
    Vec3::new(across(Vec3::X), across(Vec3::Y), across(Vec3::Z)).normalize_or(Vec3::Y)
}

type Mark<'w, 's, This, Other> =
    Single<'w, 's, (&'static mut Transform, &'static mut Visibility), (With<This>, Without<Other>)>;

fn show_marks(
    seen: (Res<Aim>, Res<Hand>, Res<State<Stage>>),
    homeland: Res<Homeland>,
    mut ring: Mark<Ring, Square>,
    mut square: Mark<Square, Ring>,
) {
    let (aim, hand, stage) = seen;
    let aimed = aim.0.filter(|_| *stage.get() == Stage::Playing);
    let for_fields = hand.tool.is_for_fields();
    let sight = |shown: bool| if shown { Visibility::Inherited } else { Visibility::Hidden };
    *ring.1 = sight(aimed.is_some() && !for_fields);
    *square.1 = sight(aimed.is_some() && for_fields);
    let Some(aimed) = aimed else { return };
    if for_fields {
        let pos = PlotPos::at(aimed.point);
        let height = homeland.0.field.plot(pos).map_or(aimed.point.y, |plot| plot.height);
        square.0.translation = pos.centre(height + 0.14);
    } else {
        ring.0.translation = aimed.point + aimed.up * 0.05;
        ring.0.rotation = Quat::from_rotation_arc(Vec3::Y, aimed.up);
    }
}
