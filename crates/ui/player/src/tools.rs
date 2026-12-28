/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.305141
+ Revised: 	2026/12/28 19:51:10.508386
*/

//! The tools as things in the hand.

mod shapes;

use crate::Step;
use crate::camera::Eye;
use crate::farmer::{Grip, dress};
use crate::work::Stroke;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use siltir_ui_shared::worked::WorkedMaterial;
use siltir_ui_shared::{FieldOfView, Hand, Look, Me, Stage, Tool, View, Worked};

/// The field of view that the tool before the eye was placed for, in degrees.
const PLACED_FOR: f32 = 62.0;

/// The tool seen in the hand. There is one before the eye and one in the farmer's grip.
#[derive(Component, PartialEq, Eq)]
enum Held {
    BeforeTheEye,
    InTheGrip,
}

/// What the tool before the eye hangs from. It is as much wider as the view is, so that the tool looks the
/// same whatever the field of view, as in Minecraft.
#[derive(Component)]
struct Sleeve;

#[derive(Resource)]
struct Shed {
    meshes: HashMap<Tool, Handle<Mesh>>,
    material: Handle<WorkedMaterial>,
}

pub fn build(app: &mut App) {
    app.add_systems(OnEnter(Stage::Growing), (stock_shed, take_in_hand.after(dress)).chain());
    app.add_systems(
        Update,
        (change_tool, swing, fit_sleeve).after(Step::Work).run_if(resource_exists::<Me>),
    );
}

fn stock_shed(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    style: (Res<Worked>, Res<Look>),
) {
    let (worked, look) = style;
    let shape = |tool| meshes.add(shapes::shape_of(tool, *look).worked());
    let meshes = Tool::every().zip(Tool::every().map(shape)).collect();
    commands.insert_resource(Shed { meshes, material: worked.0.clone() });
}

/// Puts a tool in the hand of a farmer who has none yet, and one before the eye.
fn take_in_hand(
    mut commands: Commands,
    shed: Res<Shed>,
    eye: Query<Entity, (With<Eye>, Without<Children>)>,
    grip: Query<Entity, (With<Grip>, Without<Children>)>,
) {
    let look = || (MeshMaterial3d(shed.material.clone()), Mesh3d::default(), Transform::default());
    for eye in &eye {
        let sleeve = (Sleeve, Transform::default(), Visibility::default(), ChildOf(eye));
        let sleeve = commands.spawn(sleeve).id();
        commands.spawn((Held::BeforeTheEye, look(), NotShadowCaster, ChildOf(sleeve)));
    }
    for grip in &grip {
        commands.spawn((Held::InTheGrip, look(), ChildOf(grip)));
    }
}

fn fit_sleeve(field: Res<FieldOfView>, mut sleeves: Query<(Ref<Sleeve>, &mut Transform)>) {
    for (sleeve, mut place) in &mut sleeves {
        if field.is_changed() || sleeve.is_added() {
            let wider = (field.radians() / 2.0).tan() / (PLACED_FOR.to_radians() / 2.0).tan();
            place.scale = Vec3::new(wider, wider, 1.0);
        }
    }
}

fn change_tool(hand: Res<Hand>, shed: Res<Shed>, mut held: Query<&mut Mesh3d, With<Held>>) {
    for mut mesh in &mut held {
        if let Some(wanted) = shed.meshes.get(&hand.tool()) {
            mesh.set_if_neq(Mesh3d(wanted.clone()));
        }
    }
}

fn swing(
    time: Res<Time>,
    me: Res<Me>,
    using: (Res<Stroke>, Res<Hand>, Res<Look>),
    mut held: Query<(&Held, &mut Transform, &mut Visibility)>,
) {
    let (stroke, hand, look) = using;
    let push = (stroke.swing * std::f32::consts::PI).sin();
    let pace = me.body.velocity.xz().length().min(8.0) / 8.0;
    let beat = time.elapsed_secs() * 9.0;
    let seen = if me.view == View::ThroughTheEyes { Held::BeforeTheEye } else { Held::InTheGrip };
    for (held, mut place, mut sight) in &mut held {
        *sight = if *held == seen { Visibility::Inherited } else { Visibility::Hidden };
        if *held == Held::InTheGrip {
            // The cartoon farmer is shorter, and so are the tools.
            *place = Transform::from_rotation(Quat::from_rotation_x(-0.35 + push * 0.5))
                .with_scale(Vec3::splat(look.choose(1.0, 0.74)));
            continue;
        }
        let bob = Vec3::new((beat * 0.5).cos() * 0.014, beat.sin().abs() * -0.018, 0.0) * pace;
        let small = matches!(
            hand.tool(),
            Tool::Seeds(_) | Tool::WateringCan | Tool::Find(_) | Tool::Piece(_)
        );
        let rest =
            if small { Vec3::new(0.30, -0.34, -0.62) } else { Vec3::new(0.34, -0.38, -0.62) };
        place.translation = rest + bob + Vec3::new(-0.05, -0.02, -0.16) * push;
        place.rotation = if small {
            Quat::from_euler(EulerRot::YXZ, 0.35, -push * 0.8, push * 0.4)
        } else {
            // The working end points forwards and up, and comes down with the stroke.
            Quat::from_euler(EulerRot::YXZ, 0.25, 2.05 - push * 0.9, 0.1)
        };
        place.scale = Vec3::splat(if small { 0.75 } else { 0.62 });
    }
}
