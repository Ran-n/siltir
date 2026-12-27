//! The farmer, as seen from behind.

use crate::Step;
use crate::walk::Footprint;
use crate::work::Stroke;
use bevy::prelude::*;
use crate::figure::{arm, leg, torso};
use siltir_ui_shared::{Me, View, Worked};

/// How much shorter the legs are than sculpted, in metres.
const SHORTER: f32 = 0.24;
const LEG: Vec3 = Vec3::new(1.22, 1.0 - SHORTER / 0.9, 1.22);
const ARM: Vec3 = Vec3::new(1.2, 0.98, 1.2);

/// The whole figure. Its origin is between the feet.
#[derive(Component)]
struct Farmer;

/// Which limb a part is, for walking and working.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Part {
    LeftLeg,
    RightLeg,
    LeftArm,
    RightArm,
}

/// The right hand, where the tool goes.
#[derive(Component)]
pub struct Grip;

/// How far through a stride the legs are.
#[derive(Resource, Default)]
struct Gait {
    phase: f32,
    size: f32,
}

pub fn build(app: &mut App) {
    app.init_resource::<Gait>();
    app.add_systems(Startup, dress);
    app.add_systems(Update, (stand, stride).after(Step::Work).run_if(resource_exists::<Me>));
}

fn dress(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    worked: Res<Worked>,
) {
    let cloth = MeshMaterial3d(worked.0.clone());
    let farmer = commands.spawn((Farmer, Transform::default(), Visibility::default())).id();
    let torso = Mesh3d(meshes.add(torso().worked()));
    let sunk = Transform::from_translation(Vec3::NEG_Y * SHORTER);
    commands.spawn((torso, cloth.clone(), sunk, ChildOf(farmer)));
    let (leg, arm) = (meshes.add(leg().worked()), meshes.add(arm().worked()));
    let parts = [
        (Part::LeftLeg, leg.clone(), Vec3::new(-0.095, 0.9, 0.0)),
        (Part::RightLeg, leg, Vec3::new(0.095, 0.9, 0.0)),
        (Part::LeftArm, arm.clone(), Vec3::new(-0.2, 1.365, 0.01)),
        (Part::RightArm, arm, Vec3::new(0.2, 1.365, 0.01)),
    ];
    for (part, mesh, joint) in parts {
        // One arm is the other in a mirror, so that both thumbs point inwards.
        let side = if part == Part::LeftArm { -1.0 } else { 1.0 };
        let size = if matches!(part, Part::LeftLeg | Part::RightLeg) { LEG } else { ARM };
        let place = Transform::from_translation(joint - Vec3::Y * SHORTER)
            .with_scale(size * Vec3::new(side, 1.0, 1.0));
        let limb = commands.spawn((part, Mesh3d(mesh), cloth.clone(), place, ChildOf(farmer))).id();
        if part == Part::RightArm {
            let hand = Transform::from_xyz(0.012, -0.575, -0.105);
            commands.spawn((Grip, hand, Visibility::default(), ChildOf(limb)));
        }
    }
}

fn stand(
    time: Res<Time<Fixed>>,
    mine: (Res<Me>, Res<Footprint>),
    mut farmer: Single<(&mut Transform, &mut Visibility), With<Farmer>>,
) {
    let (me, footprint) = mine;
    farmer.0.translation = footprint.between(me.body.feet, time.overstep_fraction());
    farmer.0.rotation = me.gaze.heading();
    let shown = me.view == View::FromBehind;
    farmer.1.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
}

fn stride(
    time: Res<Time>,
    me: Res<Me>,
    moving: (Res<Stroke>, ResMut<Gait>),
    mut parts: Query<(&Part, &mut Transform)>,
) {
    let (stroke, mut gait) = moving;
    let pace = me.body.velocity.xz().length();
    let wanted = if me.body.on_ground { (pace / 8.0).min(1.0) } else { 0.25 };
    gait.size += (wanted - gait.size) * (time.delta_secs() * 10.0).min(1.0);
    gait.phase += time.delta_secs() * (2.0 + pace * 1.35);
    let step = gait.phase.sin() * gait.size * 0.95;
    let push = (stroke.swing * std::f32::consts::PI).sin();
    for (part, mut place) in &mut parts {
        place.rotation = match part {
            Part::LeftLeg => Quat::from_rotation_x(step),
            Part::RightLeg => Quat::from_rotation_x(-step),
            Part::LeftArm => Quat::from_euler(EulerRot::XYZ, 0.12 - step * 0.8 + push * 0.6, 0.0, -0.1),
            Part::RightArm => Quat::from_euler(EulerRot::XYZ, 0.5 + step * 0.35 + push * 0.8, 0.0, 0.1),
        };
    }
}
