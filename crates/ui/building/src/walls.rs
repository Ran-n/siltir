/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.749246
+ Revised: 	2026/12/27 23:27:29.636484
*/

//! Keeps the pieces on the screen in step with the world.
//!
//! All pieces in one column of chunks are one mesh, because thousands of single ones would be slow.

use bevy::light::NotShadowCaster;
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use siltir_building::part::quarter;
use siltir_building::{Builds, Built, Form, Piece, Place};
use siltir_realm::wilds::column_of;
use siltir_ui_shared::pieces::{FLAME, Setting, flame, piece_shape, seen_from_piece};
use siltir_ui_shared::style::renewed;
use siltir_ui_shared::{
    BuiltChanged, Drawn as OnScreen, Homeland, Look, Shape, Worked, world_is_open,
};
use siltir_world::CHUNK_METRES;
use siltir_world::seed::mix;

/// How far away pieces are drawn, in metres.
const SIGHT: f32 = 192.0;

/// The light of a torch, in lumens. It is far more than a real one gives, because the night is
/// brighter than a real one too.
const BRIGHT: f32 = 110_000.0;

/// The columns on the screen.
#[derive(Resource, Default)]
struct Walls {
    columns: HashMap<IVec2, Entity>,
    /// Whether everything was looked through once.
    begun: bool,
}

/// What fire looks like.
#[derive(Resource)]
struct Fire {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

/// A flame, with a number that makes it flicker in its own time.
#[derive(Component)]
struct Flicker(f32);

pub fn build(app: &mut App) {
    renewed::<Walls>(app);
    app.add_systems(Startup, light_fire);
    app.add_systems(Update, (raise, flicker).run_if(world_is_open));
}

fn light_fire(
    look: Res<Look>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let glow = LinearRgba::rgb(60.0, 24.0, 5.0) * 300.0;
    let material =
        materials.add(StandardMaterial { emissive: glow, ..StandardMaterial::default() });
    commands.insert_resource(Fire { mesh: meshes.add(flame(*look).mesh()), material });
}

/// The means to draw pieces.
#[derive(bevy::ecs::system::SystemParam)]
struct Easel<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    worked: Res<'w, Worked>,
    fire: Res<'w, Fire>,
    look: Res<'w, Look>,
}

fn raise(
    mut changes: MessageReader<BuiltChanged>,
    homeland: Res<Homeland>,
    mut walls: ResMut<Walls>,
    mut easel: Easel,
) {
    let mut stale: HashSet<IVec2> = changes.read().map(|change| column(change.0)).collect();
    // A fence reaches out to a neighbour that may be in the next column.
    let beside = |at: &IVec2| [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y].map(|way| *at + way);
    stale.extend(stale.iter().flat_map(beside).collect::<Vec<_>>());
    let builds = &homeland.0.builds;
    if !walls.begun {
        walls.begun = true;
        stale.extend(builds.iter().map(|(place, _)| column(place)));
    }
    if stale.is_empty() {
        return;
    }
    let mut pieces: HashMap<IVec2, Vec<(Place, Built)>> = HashMap::new();
    for (place, built) in builds.iter().filter(|(place, _)| stale.contains(&column(*place))) {
        pieces.entry(column(place)).or_default().push((place, built));
    }
    for at in stale {
        if let Some(old) = walls.columns.remove(&at) {
            easel.commands.entity(old).despawn();
        }
        if let Some(pieces) = pieces.get(&at) {
            walls.columns.insert(at, easel.draw(builds, at, pieces));
        }
    }
}

fn column(place: Place) -> IVec2 {
    column_of(place.foot().xz())
}

impl Easel<'_, '_> {
    fn draw(&mut self, builds: &Builds, at: IVec2, pieces: &[(Place, Built)]) -> Entity {
        let low = pieces.iter().map(|(place, _)| place.y).min().unwrap_or(0);
        let corner = (at.as_vec2() * CHUNK_METRES).extend(0.0).xzy();
        let corner = corner.with_y(f32::from(i16::try_from(low).unwrap_or(0)) / 2.0);
        let mut shape = Shape::default();
        for (place, built) in pieces.iter().filter(|(place, _)| !is_hidden(builds, *place)) {
            let one = piece_shape(built.piece, &setting(builds, (*place, *built), *self.look));
            shape.add(&one, &standing(*place, *built, corner));
        }
        let look = MeshMaterial3d(self.worked.0.clone());
        let mesh = Mesh3d(self.meshes.add(shape.worked()));
        let sight = bevy::camera::visibility::VisibilityRange::abrupt(0.0, SIGHT);
        let place = Transform::from_translation(corner);
        let column = self.commands.spawn((OnScreen, mesh, look, place, sight)).id();
        for (place, _) in pieces.iter().filter(|(_, built)| built.piece == Piece::Torch) {
            self.light(column, place.foot() - corner + Vec3::Y * FLAME);
        }
        column
    }

    fn light(&mut self, column: Entity, at: Vec3) {
        let light = PointLight {
            color: Color::srgb(1.0, 0.68, 0.36),
            intensity: BRIGHT,
            range: 18.0,
            radius: 0.05,
            shadow_maps_enabled: false,
            ..PointLight::default()
        };
        let own = (at.x * 3.7 + at.z * 9.1).rem_euclid(10.0);
        let looks = (Mesh3d(self.fire.mesh.clone()), MeshMaterial3d(self.fire.material.clone()));
        let place = Transform::from_translation(at);
        self.commands.spawn((Flicker(own), looks, light, place, NotShadowCaster, ChildOf(column)));
    }
}

/// Where a piece stands, measured from the corner of its column.
fn standing(place: Place, built: Built, corner: Vec3) -> Transform {
    let foot = place.foot() - corner;
    let turn = quarter(built.turn);
    if !built.open {
        return Transform::from_translation(foot).with_rotation(turn);
    }
    // An open door has swung round its left edge.
    let hinge = Vec3::new(-0.44, 0.0, 0.44);
    let swung = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let at = foot + turn * (hinge - swung * Vec3::new(-0.44, 0.0, 0.415));
    Transform::from_translation(at).with_rotation(turn * swung)
}

fn setting(builds: &Builds, (place, built): (Place, Built), look: Look) -> Setting {
    let number = [place.x, place.y, place.z]
        .iter()
        .fold(77, |number, one| mix(number ^ u64::from(one.cast_unsigned())));
    let joins = seen_from_piece(builds.fence_joins(place), built.turn);
    Setting { look, number, joins }
}

/// Whether blocks all around hide a piece.
fn is_hidden(builds: &Builds, place: Place) -> bool {
    let is_block = |at: Place| {
        let there = builds.holding(at);
        there.is_some_and(|(_, one)| matches!(one.piece, Piece::Plain(Form::Block, _)))
    };
    // Blocks beside it may stand half a step higher or lower, so both halves are looked at.
    let sides = siltir_building::Face::ALL.map(|side| place.beside(side));
    sides.iter().all(|side| is_block(*side) && is_block(side.up(1)))
        && is_block(place)
        && is_block(place.up(-1))
        && is_block(place.up(2))
}

fn flicker(time: Res<Time>, mut flames: Query<(&Flicker, &mut Transform, &mut PointLight)>) {
    for (own, mut place, mut light) in &mut flames {
        let now = time.elapsed_secs() + own.0;
        let dance = (now * 11.0).sin() * 0.5 + (now * 17.3).sin() * 0.3 + (now * 29.0).sin() * 0.2;
        place.scale = Vec3::new(1.0 - dance * 0.06, 1.0 + dance * 0.14, 1.0 - dance * 0.06);
        light.intensity = BRIGHT * (1.0 + dance * 0.08);
    }
}
