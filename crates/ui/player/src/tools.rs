/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.305141
+ Revised: 	2026/12/27 22:49:19.449170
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
use siltir_ui_shared::{Hand, Look, Me, Stage, Tool, View, Worked};

/// The tool seen in the hand. There is one for each view.
#[derive(Component)]
struct Held(View);

#[derive(Resource)]
struct Shed {
    meshes: HashMap<Tool, Handle<Mesh>>,
    material: Handle<WorkedMaterial>,
}

pub fn build(app: &mut App) {
    app.add_systems(OnEnter(Stage::Growing), (stock_shed, take_in_hand.after(dress)).chain());
    app.add_systems(Update, (change_tool, swing).after(Step::Work).run_if(resource_exists::<Me>));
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
    let eyes = eye.iter().map(|eye| (View::ThroughTheEyes, eye));
    for (view, parent) in eyes.chain(grip.iter().map(|grip| (View::FromBehind, grip))) {
        let look = (MeshMaterial3d(shed.material.clone()), Mesh3d::default());
        let held = commands.spawn((Held(view), look, Transform::default(), ChildOf(parent))).id();
        if view == View::ThroughTheEyes {
            commands.entity(held).insert(NotShadowCaster);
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
    for (view, mut place, mut sight) in &mut held {
        *sight = if view.0 == me.view { Visibility::Inherited } else { Visibility::Hidden };
        if view.0 == View::FromBehind {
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
