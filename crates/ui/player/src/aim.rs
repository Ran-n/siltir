/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.995359
+ Revised: 	2026/12/28 19:51:09.200649
*/

//! Finds what the player looks at, ground or plant, and marks it.

use crate::Step;
use crate::camera::Eye;
use crate::obstacles::Obstacles;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use siltir_farming::PlotPos;
use siltir_realm::Realm;
use siltir_realm::standing::density_of;
use siltir_ui_shared::{Aim, Aimed, Caught, Hand, Homeland, Me, Stage, Tool, View};
use siltir_world::scatter::Thing;
use siltir_world::{CELL, Land, Wild, WildKind};
use std::collections::HashSet;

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
        commands.spawn((
            Mesh3d(bar.clone()),
            white.clone(),
            NotShadowCaster,
            place,
            ChildOf(square),
        ));
    }
}

fn aim(
    eye: Single<&Transform, With<Eye>>,
    world: (Res<Homeland>, Res<Obstacles>),
    me: Res<Me>,
    mut aim: ResMut<Aim>,
) {
    let (homeland, obstacles) = world;
    let head = me.body.eyes();
    let way = me.gaze.direction();
    let start = match me.view {
        // From behind, the search starts level with the farmer, not at the camera.
        View::ThroughTheEyes | View::FromBehind => {
            eye.translation + way * (head - eye.translation).dot(way).max(0.0)
        }
        View::FromFront => head,
    };
    let land = &homeland.0.land;
    let found = land.aim(start, way, REACH).filter(|point| point.distance(head) < REACH + 0.6);
    let room = found.map_or(REACH, |point| point.distance(start));
    let built = homeland.0.builds.aim(start, way, room);
    let built = built.filter(|hit| hit.point.distance(head) < REACH + 0.6);
    let room = built.map_or(room, |hit| hit.point.distance(start));
    let sight = Sight { start, way, room };
    let aimed = if let Some((point, thing)) = sight.thing(&obstacles.things) {
        Some(Aimed { point, up: Vec3::Y, caught: Some(Caught::Large(thing)) })
    } else if let Some(hit) = built {
        Some(Aimed { point: hit.point, up: hit.out, caught: Some(Caught::Built(hit)) })
    } else {
        let wild = sight.wild(&homeland.0);
        let point = found.or(wild.map(|wild| wild.at));
        let caught = wild.map(Caught::Small);
        point.map(|point| Aimed { point, up: facing(land, point), caught })
    };
    aim.set_if_neq(Aim(aimed));
}

/// The line the player looks along, up to the ground.
struct Sight {
    start: Vec3,
    way: Vec3,
    room: f32,
}

impl Sight {
    /// The first tree or rock on the line.
    fn thing(&self, things: &[Thing]) -> Option<(Vec3, Thing)> {
        let near = |thing: &&Thing| thing.at.distance(self.start) < REACH + 3.0;
        let near: Vec<&Thing> = things.iter().filter(near).collect();
        let steps = (0_u16..).map(|step| f32::from(step) * 0.07);
        steps.take_while(|away| *away <= self.room).find_map(|away| {
            let at = self.start + self.way * away;
            near.iter().find(|thing| density_of(thing, at) > 0.5).map(|thing| (at, **thing))
        })
    }

    /// The small thing closest to the line, if one is close enough.
    fn wild(&self, realm: &Realm) -> Option<Wild> {
        let mut spots = HashSet::new();
        for step in
            (0_u16..).map(|step| f32::from(step) * 0.5).take_while(|at| *at < self.room + 0.5)
        {
            let at = (self.start + self.way * step).xz();
            let reach = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
            spots.extend(reach.map(|aside| (at + aside * 0.35).floor().as_ivec2()));
        }
        let wilds = spots.into_iter().filter_map(|spot| realm.wild(spot));
        let caught = wilds.map(|wild| (self.miss(&wild), wild)).filter(|(miss, _)| *miss < 1.0);
        caught.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, wild)| wild)
    }

    /// How far the line passes from a small thing. Below 1 it touches.
    fn miss(&self, wild: &Wild) -> f32 {
        let wide = if wild.kind == WildKind::TallGrass { 0.24 } else { 0.15 };
        let part = |rise: f32| {
            let at = wild.at + Vec3::Y * wild.height() * rise;
            let along = (at - self.start).dot(self.way).clamp(0.0, self.room + 0.2);
            at.distance(self.start + self.way * along) / wide
        };
        [0.1, 0.4, 0.7, 1.0].map(part).into_iter().fold(f32::MAX, f32::min)
    }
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
    let for_fields = hand.tool().is_for_fields();
    let sight = |shown: bool| if shown { Visibility::Inherited } else { Visibility::Hidden };
    // Something large is seen well enough, and a piece in the hand shows where it would go.
    let large = matches!(hand.tool(), Tool::Piece(_))
        || aimed
            .is_some_and(|aimed| matches!(aimed.caught, Some(Caught::Large(_) | Caught::Built(_))));
    *ring.1 = sight(aimed.is_some() && !for_fields && !large);
    *square.1 = sight(aimed.is_some() && for_fields && !large);
    let Some(aimed) = aimed else { return };
    if let Some(Caught::Small(wild)) = aimed.caught {
        // What can be picked is ringed, whatever tool is in the hand.
        *ring.1 = Visibility::Inherited;
        *square.1 = Visibility::Hidden;
        ring.0.translation = wild.at + Vec3::Y * 0.05;
        ring.0.rotation = Quat::from_rotation_arc(Vec3::Y, aimed.up);
        ring.0.scale = Vec3::splat(0.55);
    } else if for_fields {
        let pos = PlotPos::at(aimed.point);
        let height = homeland.0.field.plot(pos).map_or(aimed.point.y, |plot| plot.height);
        square.0.translation = pos.centre(height + 0.14);
    } else {
        ring.0.translation = aimed.point + aimed.up * 0.05;
        ring.0.rotation = Quat::from_rotation_arc(Vec3::Y, aimed.up);
        ring.0.scale = Vec3::ONE;
    }
}
