/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.610691
+ Revised: 	2026/12/27 23:27:29.583811
*/

//! Shows, see-through, the piece that the right button would build.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use siltir_building::Piece;
use siltir_building::part::quarter;
use siltir_ui_shared::pieces::{Setting, piece_shape};
use siltir_ui_shared::{Aim, Hand, Homeland, Look, Me, Stage, Tool, world_is_open};

/// The piece in sight. It is a little larger than the real one, or the two would fight for the
/// same dots.
const LARGER: f32 = 1.012;

#[derive(Component, Default)]
struct Ghost(Option<(Piece, Look)>);

#[derive(Resource)]
struct Mist {
    good: Handle<StandardMaterial>,
    bad: Handle<StandardMaterial>,
}

pub fn build(app: &mut App) {
    app.add_systems(Startup, make_ghost);
    app.add_systems(PostUpdate, haunt.before(TransformSystems::Propagate).run_if(world_is_open));
}

fn make_ghost(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut mist = |colour: Color| {
        materials.add(StandardMaterial {
            base_color: colour,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..StandardMaterial::default()
        })
    };
    let good = mist(Color::srgba(1.0, 1.0, 1.0, 0.42));
    let bad = mist(Color::srgba(1.0, 0.25, 0.2, 0.42));
    let look = (Mesh3d::default(), MeshMaterial3d(good.clone()));
    commands.spawn((Ghost::default(), look, NotShadowCaster, Visibility::Hidden));
    commands.insert_resource(Mist { good, bad });
}

type Parts<'a> = (
    &'a mut Ghost,
    &'a mut Mesh3d,
    &'a mut MeshMaterial3d<StandardMaterial>,
    &'a mut Transform,
    &'a mut Visibility,
);

fn haunt(
    seen: (Res<Aim>, Res<Hand>, Res<State<Stage>>, Res<Look>),
    world: (Res<Homeland>, Res<Me>, Res<Mist>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut ghost: Single<Parts<'static>>,
) {
    let (aim, hand, stage, look) = seen;
    let (homeland, me, mist) = world;
    let (shown, mesh, material, place, sight) = &mut *ghost;
    let target = match hand.tool() {
        Tool::Piece(piece) if *stage.get() == Stage::Playing => {
            let room = aim.0.and_then(|aimed| aimed.room_for(piece, &homeland.0, &me));
            // Where it does not fit nothing shows, or it would hide what is in the way.
            room.filter(|(at, turn)| homeland.0.takes(piece, *at) && !me.is_in(piece, *at, *turn))
                .map(|room| (piece, room))
        }
        _ => None,
    };
    sight.set_if_neq(if target.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some((piece, (at, turn))) = target else { return };
    if shown.0 != Some((piece, *look)) {
        shown.0 = Some((piece, *look));
        let setting = Setting { look: *look, number: 1, joins: Vec::new() };
        mesh.0 = meshes.add(piece_shape(piece, &setting).mesh());
    }
    let can = me.belongings.possible(piece) > 0;
    let wanted = if can { &mist.good } else { &mist.bad };
    if material.0 != *wanted {
        material.0 = wanted.clone();
    }
    let middle = Vec3::Y * 0.25 * f32::from(i8::try_from(piece.height()).unwrap_or(0));
    **place = Transform::from_translation(at.foot() + middle * (1.0 - LARGER))
        .with_rotation(quarter(turn))
        .with_scale(Vec3::splat(LARGER));
}
