/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.562425
+ Revised: 	2026/12/27 19:49:19.562425
*/

//! Puts trees and rocks where they grow, near and far, and lets them fall.

use crate::foliage;
use crate::rocks::rock;
use crate::trees::{Detail, tree};
use bevy::camera::visibility::VisibilityRange;
use bevy::light::TransmittedShadowReceiver;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use siltir_realm::wilds::column_of;
use siltir_ui_land::material::{GroundMaterial, LandMaterials};
use siltir_ui_shared::style::renewed;
use siltir_ui_shared::worked::WorkedMaterial;
use siltir_ui_shared::{
    Drawn, Homeland, LandChanged, Look, Me, Stage, WildChanged, Worked, world_is_open,
};
use siltir_world::scatter::{Kind, PATCH, Scatter, Thing};
use std::collections::HashSet;

/// Patches along each side of a glade, the square of woods that comes and goes at once.
const PATCHES: i32 = 4;
/// How far trees can be seen, in metres.
const REACH: f32 = 430.0;
/// Where a tree changes from its fine shape to its coarse one.
const NEAR: f32 = 58.0;

const LOOKS: usize = 3;
const TREES: [Kind; 4] = [Kind::Broadleaf, Kind::Blossom, Kind::Golden, Kind::Pine];

/// The wood and, if it has any, the leaves of one tree.
type Form = (Handle<Mesh>, Option<Handle<Mesh>>);

/// The meshes of one kind of thing, for each of its looks.
#[derive(Clone, Default)]
struct Forms {
    near: Vec<Form>,
    far: Vec<Form>,
}

/// Every shape and material of the woods, in one look.
#[derive(Resource)]
struct Nursery {
    look: Look,
    trees: HashMap<Kind, Forms>,
    rocks: Vec<Handle<Mesh>>,
    bark: Handle<WorkedMaterial>,
    leaves: Handle<StandardMaterial>,
    needles: Handle<StandardMaterial>,
    stone: Handle<GroundMaterial>,
}

enum Glade {
    Growing(Task<Vec<Thing>>),
    Here(Entity),
}

/// The squares of woods around the player.
#[derive(Resource, Default)]
struct Woods(HashMap<IVec2, Glade>);

/// A tree or rock on the screen.
#[derive(Component)]
struct Standing(Thing);

/// A tree on its way to the ground.
#[derive(Component)]
struct Falling {
    since: f32,
    /// The way it falls over.
    around: Vec3,
    from: Quat,
}

pub fn build(app: &mut App) {
    renewed::<Woods>(app);
    app.add_systems(OnEnter(Stage::Growing), plant_nursery);
    app.add_systems(Update, (seek, raise, topple, fall).run_if(world_is_open));
}

fn plant_nursery(
    others: (Option<Res<Nursery>>, Res<Look>, Res<LandMaterials>, Res<Worked>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut painting: (ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>),
    mut commands: Commands,
) {
    let (old, look, land, worked) = others;
    let look = *look;
    if old.is_some_and(|old| old.look == look) {
        return;
    }
    let trees = TREES.map(|kind| (kind, forms(&mut meshes, look, kind))).into();
    let (leaves, needles) = match look {
        Look::Realistic => (foliage::realistic::leaves(), foliage::realistic::needles()),
        Look::Cartoon => (foliage::cartoon::leaves(), foliage::cartoon::leaves()),
    };
    let mut card = |picture: Image| {
        painting.0.add(StandardMaterial {
            base_color_texture: Some(painting.1.add(picture)),
            alpha_mode: AlphaMode::Mask(0.5),
            cull_mode: None,
            perceptual_roughness: 0.8,
            reflectance: 0.2,
            // Leaves glow a little when the sun is behind them.
            diffuse_transmission: look.choose(0.35, 0.0),
            ..StandardMaterial::default()
        })
    };
    commands.insert_resource(Nursery {
        look,
        trees,
        rocks: (1..=LOOKS as u64).map(|number| meshes.add(rock(look, number))).collect(),
        bark: worked.0.clone(),
        leaves: card(leaves),
        needles: card(needles),
        stone: land.ground.clone(),
    });
}

fn forms(meshes: &mut Assets<Mesh>, look: Look, kind: Kind) -> Forms {
    let mut all = |detail: Detail| {
        let one = |number| {
            let tree = tree(look, kind, number, detail);
            let leaves = (!tree.leaves.is_empty()).then(|| meshes.add(tree.leaves.mesh()));
            (meshes.add(tree.wood.worked()), leaves)
        };
        (1..=LOOKS as u64).map(one).collect()
    };
    Forms { near: all(Detail::Near), far: all(Detail::Far) }
}

/// Decides which squares of woods to work out and which to clear.
fn seek(mut woods: ResMut<Woods>, homeland: Res<Homeland>, me: Res<Me>, mut commands: Commands) {
    let size = PATCH * PATCHES as f32;
    let feet = me.body.feet.xz();
    let distance = |glade: IVec2| {
        let low = glade.as_vec2() * size;
        feet.distance(feet.clamp(low, low + size))
    };
    woods.0.retain(|at, glade| {
        let keep = distance(*at) < REACH + size;
        if let (false, Glade::Here(entity)) = (keep, &*glade) {
            commands.entity(*entity).despawn();
        }
        keep
    });
    let (from, to) =
        (((feet - REACH) / size).floor().as_ivec2(), ((feet + REACH) / size).floor().as_ivec2());
    let all = (from.y..=to.y).flat_map(|z| (from.x..=to.x).map(move |x| IVec2::new(x, z)));
    for at in all.filter(|at| distance(*at) < REACH) {
        woods.0.entry(at).or_insert_with(|| {
            let (strata, scatter) =
                (homeland.0.land.strata(), Scatter::new(homeland.0.land.seed()));
            Glade::Growing(AsyncComputeTaskPool::get().spawn(async move {
                (0..PATCHES * PATCHES)
                    .map(|patch| at * PATCHES + IVec2::new(patch % PATCHES, patch / PATCHES))
                    .flat_map(|patch| scatter.patch(&strata, patch))
                    .collect()
            }))
        });
    }
}

/// Squares of woods to put on the screen in one frame.
const RAISED_AT_ONCE: usize = 4;

fn raise(
    mut woods: ResMut<Woods>,
    homeland: Res<Homeland>,
    nursery: Res<Nursery>,
    mut commands: Commands,
) {
    let mut raised = 0;
    for glade in woods.0.values_mut() {
        let Glade::Growing(task) = glade else { continue };
        let Some(things) = check_ready(task) else { continue };
        let entity = commands.spawn((Drawn, Transform::default(), Visibility::default())).id();
        for thing in things {
            if homeland.0.stands(&thing) {
                nursery.stand(&mut commands, entity, thing);
            }
        }
        *glade = Glade::Here(entity);
        raised += 1;
        if raised >= RAISED_AT_ONCE {
            return;
        }
    }
}

/// Takes away what was felled or lost the ground under it.
fn topple(
    mut changes: (MessageReader<LandChanged>, MessageReader<WildChanged>),
    standing: Query<(Entity, &Standing, &Transform)>,
    world: (Res<Homeland>, Res<Me>),
    mut commands: Commands,
) {
    let mut changed: HashSet<IVec2> =
        changes.0.read().flat_map(|change| change.0.iter().map(|pos| pos.0.xz())).collect();
    changed.extend(changes.1.read().flat_map(|change| change.0.clone()));
    if changed.is_empty() {
        return;
    }
    let (homeland, me) = world;
    for (entity, Standing(thing), place) in &standing {
        if !changed.contains(&column_of(thing.at.xz())) || homeland.0.stands(thing) {
            continue;
        }
        if !thing.kind.is_tree() {
            commands.entity(entity).despawn();
            continue;
        }
        // A tree falls away from whoever felled it.
        let away = (thing.at - me.body.feet).with_y(0.0).normalize_or(Vec3::X);
        let falling = Falling { since: 0.0, around: Vec3::Y.cross(away), from: place.rotation };
        commands.entity(entity).remove::<Standing>().insert(falling);
    }
}

/// Seconds a tree takes to reach the ground, and then lies there.
const FALL: f32 = 1.5;
const REST: f32 = 0.7;

fn fall(
    time: Res<Time>,
    mut falling: Query<(Entity, &mut Falling, &mut Transform)>,
    mut commands: Commands,
) {
    for (entity, mut tree, mut place) in &mut falling {
        tree.since += time.delta_secs();
        // Slowly at first and faster and faster, as heavy things do.
        let part = (tree.since / FALL).min(1.0).powi(3);
        let tilt = Quat::from_axis_angle(tree.around, part * 1.5);
        place.rotation = tilt * tree.from;
        if tree.since > FALL + REST {
            commands.entity(entity).despawn();
        }
    }
}

impl Nursery {
    fn stand(&self, commands: &mut Commands, glade: Entity, thing: Thing) {
        let place = Transform::from_translation(thing.at - Vec3::Y * 0.12)
            .with_rotation(Quat::from_rotation_y(thing.turn))
            .with_scale(Vec3::splat(thing.size));
        let root =
            commands.spawn((Standing(thing), place, Visibility::default(), ChildOf(glade))).id();
        let look = thing.variant as usize % LOOKS;
        match thing.kind {
            Kind::Rock => {
                let mesh = Mesh3d(self.rocks[look].clone());
                let range = VisibilityRange::abrupt(0.0, 260.0);
                commands.spawn((mesh, MeshMaterial3d(self.stone.clone()), range, ChildOf(root)));
            }
            kind => self.stand_tree(commands, root, (kind, look)),
        }
    }

    fn stand_tree(&self, commands: &mut Commands, root: Entity, (kind, look): (Kind, usize)) {
        let Some(forms) = self.trees.get(&kind) else { return };
        let green = if kind == Kind::Pine { &self.needles } else { &self.leaves };
        let near = VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: NEAR..NEAR + 8.0,
            use_aabb: false,
        };
        let far = VisibilityRange {
            start_margin: NEAR..NEAR + 8.0,
            end_margin: REACH - 40.0..REACH,
            use_aabb: false,
        };
        for (form, range) in [(&forms.near[look], near), (&forms.far[look], far)] {
            let (wood, leaves) = form;
            let bark = MeshMaterial3d(self.bark.clone());
            commands.spawn((Mesh3d(wood.clone()), bark, range.clone(), ChildOf(root)));
            if let Some(leaves) = leaves {
                let green = MeshMaterial3d(green.clone());
                let shape = Mesh3d(leaves.clone());
                commands.spawn((shape, green, range, TransmittedShadowReceiver, ChildOf(root)));
            }
        }
    }
}
