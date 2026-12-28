/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.254699
+ Revised: 	2026/12/28 19:51:09.839153
*/

//! The farmer, as seen from outside.

use crate::Step;
use crate::figure::{self, figure};
use crate::walk::Footprint;
use crate::work::Stroke;
use bevy::prelude::*;
use siltir_ui_shared::{Look, Me, Stage, View, Worked};

/// The whole figure, in one look. Its origin is between the feet.
#[derive(Component)]
pub struct Farmer(Look);

/// Which limb a part is, for walking and working.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Part {
    Trunk,
    LeftLeg,
    RightLeg,
    LeftArm,
    RightArm,
}

/// Where a part hangs while the farmer stands upright.
#[derive(Component)]
struct Joint(Vec3);

/// How high the hips are, before `Build::shorter`.
const HIPS: f32 = 0.9;
/// How far the hips sink in a crouch, how far the trunk leans over, and how far apart the legs go.
const SINK: f32 = 0.07;
const STOOP: f32 = 0.55;
const SPREAD: f32 = 0.36;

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
    app.add_systems(OnEnter(Stage::Growing), dress);
    app.add_systems(Update, (stand, stride).after(Step::Work).run_if(resource_exists::<Me>));
}

/// Makes the farmer, or makes them again when the look has changed.
pub fn dress(
    old: Query<(Entity, &Farmer)>,
    style: (Res<Look>, Res<Worked>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let (look, worked) = style;
    if old.iter().any(|(_, farmer)| farmer.0 == *look) {
        return;
    }
    old.iter().for_each(|(entity, _)| commands.entity(entity).despawn());
    let figure = figure(*look);
    let build = figure.build;
    let cloth = MeshMaterial3d(worked.0.clone());
    let farmer = commands.spawn((Farmer(*look), Transform::default(), Visibility::default())).id();
    let torso = Mesh3d(meshes.add(figure.torso.worked()));
    let sunk = Vec3::NEG_Y * build.shorter;
    let trunk = (Part::Trunk, Joint(sunk), Transform::from_translation(sunk));
    commands.spawn((torso, cloth.clone(), trunk, ChildOf(farmer)));
    let (leg, arm) = (meshes.add(figure.leg.worked()), meshes.add(figure.arm.worked()));
    let parts = [
        (Part::LeftLeg, &leg, Vec3::new(-build.hip, HIPS, 0.0), build.leg),
        (Part::RightLeg, &leg, Vec3::new(build.hip, HIPS, 0.0), build.leg),
        (Part::LeftArm, &arm, Vec3::new(-0.2, 1.365, 0.01), build.arm),
        (Part::RightArm, &arm, Vec3::new(0.2, 1.365, 0.01), build.arm),
    ];
    for (part, mesh, joint, size) in parts {
        // One arm is the other in a mirror, so that both thumbs point inwards.
        let is_right_arm = part == Part::RightArm;
        let side = if part == Part::LeftArm { -1.0 } else { 1.0 };
        let joint = joint - Vec3::Y * build.shorter;
        let place = Transform::from_translation(joint).with_scale(size * Vec3::new(side, 1.0, 1.0));
        let part = (part, Joint(joint));
        let limb = (part, Mesh3d(mesh.clone()), cloth.clone(), place, ChildOf(farmer));
        let limb = commands.spawn(limb).id();
        if is_right_arm {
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
    let shown = me.view != View::ThroughTheEyes;
    farmer.1.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
}

fn stride(
    time: Res<Time>,
    me: Res<Me>,
    (farmer, stroke, mut gait): (Single<&Farmer>, Res<Stroke>, ResMut<Gait>),
    mut parts: Query<(&Part, &Joint, &mut Transform)>,
) {
    let pace = me.body.velocity.xz().length();
    let wanted = if me.body.on_ground { (pace / 8.0).min(1.0) } else { 0.25 };
    gait.size += (wanted - gait.size) * (time.delta_secs() * 10.0).min(1.0);
    gait.phase += time.delta_secs() * (2.0 + pace * 1.35);
    let step = gait.phase.sin() * gait.size * 0.95;
    let push = (stroke.swing * std::f32::consts::PI).sin();
    let low = me.body.crouch;
    let hips = Vec3::Y * (HIPS - figure::build_of(farmer.0).shorter);
    let stoop = Quat::from_rotation_x(-STOOP * low);
    for (part, joint, mut place) in &mut parts {
        place.rotation = match part {
            Part::Trunk => stoop,
            Part::LeftLeg => Quat::from_rotation_x(step + SPREAD * low),
            Part::RightLeg => Quat::from_rotation_x(-step - SPREAD * low),
            Part::LeftArm => {
                Quat::from_euler(EulerRot::XYZ, 0.12 - step * 0.8 + push * 0.6, 0.0, -0.1)
            }
            Part::RightArm => {
                Quat::from_euler(EulerRot::XYZ, 0.5 + step * 0.35 + push * 0.8, 0.0, 0.1)
            }
        };
        // Everything above the hips turns about them.
        let lean =
            if matches!(part, Part::LeftLeg | Part::RightLeg) { Quat::IDENTITY } else { stoop };
        place.translation = hips + lean * (joint.0 - hips) - Vec3::Y * SINK * low;
    }
}
