/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.155339
+ Revised: 	2026/12/28 19:51:09.430371
*/

//! The eye of the player: inside the head, behind the back or in front of the face.

use crate::Step;
use crate::walk::Footprint;
use bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::camera::Exposure;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::{AtmosphereEnvironmentMapLight, ShadowFilteringMethod};
use bevy::pbr::{
    AtmosphereSettings, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use siltir_ui_shared::{FieldOfView, Homeland, Look, Me, Stage, View};
use siltir_world::WATER_LEVEL;

/// How far behind the back or in front of the face the eye is, in metres.
const BEHIND: f32 = 3.6;
/// How far to the right, so that the farmer does not hide what is aimed at.
const ASIDE: f32 = 0.75;

/// The camera the player sees through.
#[derive(Component)]
pub struct Eye;

pub fn build(app: &mut App) {
    app.add_systems(Startup, open_eye);
    app.add_systems(OnEnter(Stage::Growing), restyle);
    app.add_systems(Update, follow.in_set(Step::Look));
    app.add_systems(Update, widen.run_if(resource_changed::<FieldOfView>));
}

fn open_eye(mut commands: Commands, field: Res<FieldOfView>) {
    let sight = PerspectiveProjection {
        fov: field.radians(),
        near: 0.08,
        far: 12_000.0,
        ..PerspectiveProjection::default()
    };
    commands.spawn((
        (Eye, IsDefaultUiCamera),
        Camera3d::default(),
        Projection::Perspective(sight),
        Msaa::Off,
        TemporalAntiAliasing::default(),
        ShadowFilteringMethod::Temporal,
        // Half the samples of the usual level: smoothing over time hides the difference.
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
            ..default()
        },
        // Smoothing over time softens the picture a little; this brings the edges back.
        ContrastAdaptiveSharpening { sharpening_strength: 0.65, ..default() },
        (
            Exposure { ev100: 13.0 },
            Tonemapping::AcesFitted,
            Bloom::NATURAL,
            AtmosphereSettings::default(),
            AtmosphereEnvironmentMapLight::default(),
        ),
    ));
}

fn widen(field: Res<FieldOfView>, mut sight: Single<&mut Projection, With<Eye>>) {
    if let Projection::Perspective(sight) = &mut **sight {
        sight.fov = field.radians();
    }
}

/// Shadows are brighter in the cartoon look.
fn restyle(look: Res<Look>, mut sky: Single<&mut AtmosphereEnvironmentMapLight, With<Eye>>) {
    sky.intensity = look.choose(1.0, 1.7);
}

fn follow(
    time: Res<Time<Fixed>>,
    homeland: Res<Homeland>,
    mine: (Res<Me>, Res<Footprint>),
    mut eye: Single<&mut Transform, With<Eye>>,
) {
    let (me, footprint) = mine;
    let feet = footprint.between(me.body.feet, time.overstep_fraction());
    let head = feet + me.body.eyes() - me.body.feet;
    let ahead = me.gaze.rotation();
    (eye.rotation, eye.translation) = match me.view {
        View::ThroughTheEyes => (ahead, head),
        View::FromBehind => {
            (ahead, step_back(&homeland, head, ahead * Vec3::new(ASIDE, 0.25, BEHIND)))
        }
        View::FromFront => {
            let away = me.gaze.direction() * BEHIND;
            let back = Transform::default().looking_to(-away, Vec3::Y).rotation;
            (back, step_back(&homeland, head, away))
        }
    };
}

/// A place `away` from the head, or closer if there is something in between, which would hide the farmer.
fn step_back(homeland: &Homeland, head: Vec3, away: Vec3) -> Vec3 {
    let way = away.normalize();
    let reach = away.length() + 0.4;
    let land = homeland.0.land.aim(head, way, reach);
    let wall = homeland.0.builds.aim(head, way, reach).map(|hit| hit.point);
    let near = land.into_iter().chain(wall).map(|hit| hit.distance(head));
    let room = (near.fold(reach, f32::min) - 0.4).max(0.3);
    let place = head + way * room;
    let lowest = if head.y > WATER_LEVEL { WATER_LEVEL + 0.15 } else { f32::MIN };
    place.with_y(place.y.max(lowest))
}
