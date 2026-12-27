/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.155339
+ Revised: 	2026/12/27 22:49:19.354448
*/

//! The eye of the player, inside the head or behind the back.

use crate::Step;
use crate::walk::Footprint;
use bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::camera::Exposure;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::{AtmosphereEnvironmentMapLight, ShadowFilteringMethod};
use bevy::pbr::{AtmosphereSettings, ScreenSpaceAmbientOcclusion};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use siltir_player::body::EYES;
use siltir_ui_shared::{Homeland, Look, Me, Stage, View};
use siltir_world::WATER_LEVEL;

/// How far behind the back the eye is, in metres.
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
}

fn open_eye(mut commands: Commands) {
    let sight = PerspectiveProjection {
        fov: 62.0_f32.to_radians(),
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
        ScreenSpaceAmbientOcclusion::default(),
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
    let head = feet + Vec3::Y * EYES;
    eye.rotation = me.gaze.rotation();
    eye.translation = match me.view {
        View::ThroughTheEyes => head,
        View::FromBehind => {
            let away = eye.rotation * Vec3::new(ASIDE, 0.25, BEHIND);
            let way = away.normalize();
            // Land in between would hide the farmer, so the eye comes closer.
            let reach = away.length() + 0.4;
            let land = homeland.0.land.aim(head, way, reach);
            let wall = homeland.0.builds.aim(head, way, reach).map(|hit| hit.point);
            let near = land.into_iter().chain(wall).map(|hit| hit.distance(head));
            let room = (near.fold(reach, f32::min) - 0.4).max(0.3);
            let place = head + way * room;
            place.with_y(place.y.max(if head.y > WATER_LEVEL {
                WATER_LEVEL + 0.15
            } else {
                f32::MIN
            }))
        }
    };
}
