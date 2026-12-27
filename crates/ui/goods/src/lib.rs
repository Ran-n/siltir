/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 23:39:57.771461
+ Revised: 	2026/12/28 00:20:44.636630
*/

//! Draws what lies loose in the world: thrown things and what machines let out.

use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use siltir_realm::loose::RADIUS;
use siltir_realm::{Good, Pile};
use siltir_ui_shared::goods::good_shape;
use siltir_ui_shared::style::renewed;
use siltir_ui_shared::{Drawn, Homeland, Look, Me, Shape, Worked, world_is_open};
use siltir_world::WATER_LEVEL;

/// How far away loose things are drawn, in metres.
const SIGHT: f32 = 60.0;

/// Shows everything loose.
pub struct GoodsPlugin;

impl Plugin for GoodsPlugin {
    fn build(&self, app: &mut App) {
        renewed::<Lying>(app);
        app.add_systems(PostUpdate, show.before(TransformSystems::Propagate).run_if(world_is_open));
    }
}

/// What a pile looks like: one, a few or many of something.
type Face = (Good, u8);

/// The piles on the screen, by their numbers.
#[derive(Resource, Default)]
struct Lying {
    shapes: HashMap<Face, Handle<Mesh>>,
    shown: HashMap<u64, (Face, Entity)>,
}

/// The means to draw piles.
#[derive(bevy::ecs::system::SystemParam)]
struct Easel<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    worked: Res<'w, Worked>,
    look: Res<'w, Look>,
}

fn show(
    world: (Res<Homeland>, Res<Me>, Res<Time>),
    mut lying: ResMut<Lying>,
    mut places: Query<&mut Transform>,
    mut easel: Easel,
) {
    let (homeland, me, time) = world;
    let loose = &homeland.0.loose;
    let part = loose.part_of_step();
    let mut seen = HashSet::new();
    for (number, pile) in loose.iter().filter(|(_, pile)| pile.at.distance(me.body.feet) < SIGHT) {
        seen.insert(number);
        let middle = pile.before.lerp(pile.at, part) + bob(number, pile, time.elapsed_secs());
        let face = (pile.good, crowd(pile));
        let known = lying.shown.get(&number).filter(|(before, _)| *before == face);
        if let Some(mut place) = known.and_then(|(_, entity)| places.get_mut(*entity).ok()) {
            let rotation = roll(pile, place.translation, middle) * place.rotation;
            let now = Transform { translation: middle, rotation, ..*place };
            place.set_if_neq(now);
            continue;
        }
        let entity = easel.lay(&mut lying.shapes, face, (number, middle));
        if let Some((_, old)) = lying.shown.insert(number, (face, entity)) {
            easel.commands.entity(old).despawn();
        }
    }
    lying.shown.retain(|number, (_, entity)| {
        let stays = seen.contains(number);
        if !stays {
            easel.commands.entity(*entity).despawn();
        }
        stays
    });
}

/// How many of a thing to draw for what is there.
fn crowd(pile: &Pile) -> u8 {
    match pile.inside().whole(pile.good) {
        0 | 1 => 1,
        2..=15 => 2,
        _ => 3,
    }
}

/// Things on the water rise and sink a little, each in its own time.
fn bob(number: u64, pile: &Pile, seconds: f32) -> Vec3 {
    let swims = pile.good.floats() && (pile.at.y - WATER_LEVEL).abs() < 0.05;
    let own = f32::from(u8::try_from(number % 64).unwrap_or(0));
    Vec3::Y * if swims { (seconds * 2.1 + own).sin() * 0.018 } else { 0.0 }
}

/// Round things turn as they go. Long ones slide.
fn roll(pile: &Pile, before: Vec3, now: Vec3) -> Quat {
    let is_round = matches!(pile.good, Good::Earth(_) | Good::Crop(_) | Good::Seeds(_));
    let way = (now - before).with_y(0.0);
    match Vec3::Y.cross(way).try_normalize() {
        Some(axis) if is_round && way.length() > 0.0005 => {
            Quat::from_axis_angle(axis, way.length() / RADIUS)
        }
        _ => Quat::IDENTITY,
    }
}

impl Easel<'_, '_> {
    fn lay(
        &mut self,
        shapes: &mut HashMap<Face, Handle<Mesh>>,
        face: Face,
        (number, middle): (u64, Vec3),
    ) -> Entity {
        let look = *self.look;
        let mesh = shapes.entry(face).or_insert_with(|| self.meshes.add(heap(face, look).worked()));
        let own = f32::from(u8::try_from(number % 256).unwrap_or(0));
        let place =
            Transform::from_translation(middle).with_rotation(Quat::from_rotation_y(own * 2.4));
        let looks = (Mesh3d(mesh.clone()), MeshMaterial3d(self.worked.0.clone()));
        self.commands.spawn((Drawn, looks, place)).id()
    }
}

/// One of a thing, or some of them close together.
fn heap((good, crowd): Face, look: Look) -> Shape {
    let one = good_shape(good, look);
    let beside = [
        Transform::IDENTITY,
        Transform::from_xyz(0.13, 0.0, 0.1).with_rotation(Quat::from_rotation_y(1.1)),
        Transform::from_xyz(-0.04, 0.0, 0.17).with_rotation(Quat::from_rotation_y(2.7)),
        Transform::from_xyz(0.04, 0.13, 0.08).with_rotation(Quat::from_rotation_y(4.0)),
    ];
    let count = match crowd {
        1 => 1,
        2 => 2,
        _ => 4,
    };
    let mut shape = Shape::default();
    beside.iter().take(count).for_each(|place| shape.add(&one, place));
    shape
}
