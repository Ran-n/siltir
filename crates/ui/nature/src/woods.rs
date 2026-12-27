//! Puts trees, rocks and flowers where they grow, near and far.

use crate::foliage::leaves;
use crate::plants::{flowers, rock};
use crate::trees::{Detail, Tree, broadleaf, pine};
use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use siltir_ui_land::material::{GroundMaterial, LandMaterials};
use siltir_ui_shared::worked::WorkedMaterial;
use siltir_ui_shared::{Homeland, LandChanged, Me, Worked, world_is_open};
use siltir_world::ChunkPos;
use std::collections::HashSet;
use siltir_world::scatter::{Kind, PATCH, Scatter, Thing};

/// Patches along each side of a glade, the square of woods that comes and goes at once.
const PATCHES: i32 = 4;
/// How far trees can be seen, in metres.
const REACH: f32 = 430.0;
/// Where a tree changes from its fine shape to its coarse one.
const NEAR: f32 = 58.0;

const LOOKS: usize = 3;

/// The wood and, if it has any, the leaves of one tree.
type Form = (Handle<Mesh>, Option<Handle<Mesh>>);

/// The meshes of one kind of thing, for each of its looks.
#[derive(Clone, Default)]
struct Forms {
    near: Vec<Form>,
    far: Vec<Form>,
}

/// Every shape and material of the woods.
#[derive(Resource)]
struct Nursery {
    trees: HashMap<Kind, Forms>,
    rocks: Vec<Handle<Mesh>>,
    flowers: Vec<Handle<Mesh>>,
    bark: Handle<WorkedMaterial>,
    leaves: Handle<StandardMaterial>,
    petals: Handle<StandardMaterial>,
    stone: Handle<GroundMaterial>,
}

enum Glade {
    Growing(Task<Vec<Thing>>),
    Here(Entity),
}

/// The squares of woods around the player.
#[derive(Resource, Default)]
struct Woods(HashMap<IVec2, Glade>);

/// A tree, rock or clump of flowers on the screen.
#[derive(Component)]
struct Standing(Thing);

pub fn build(app: &mut App) {
    app.init_resource::<Woods>();
    app.add_systems(Startup, plant_nursery);
    app.add_systems(
        Update,
        (seek, raise, topple).run_if(world_is_open),
    );
}

fn plant_nursery(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    others: (ResMut<Assets<Image>>, Res<LandMaterials>, Res<Worked>),
) {
    let (mut images, land, worked) = others;
    let mut forms = |make: &dyn Fn(u64, Detail) -> Tree| {
        let mut all = |detail: Detail| {
            let look = |look| {
                let tree = make(look, detail);
                let leaves = (!tree.leaves.is_empty()).then(|| meshes.add(tree.leaves.mesh()));
                (meshes.add(tree.wood.worked()), leaves)
            };
            (1..=LOOKS as u64).map(look).collect()
        };
        Forms { near: all(Detail::Near), far: all(Detail::Far) }
    };
    let mut trees = HashMap::default();
    let round = [(Kind::Broadleaf, 0x0064_B43E), (Kind::Blossom, 0x00F4_9CC2), (Kind::Golden, 0x00F2_A434)];
    for (kind, leaf) in round {
        trees.insert(kind, forms(&|look, detail| broadleaf(look, leaf, detail)));
    }
    trees.insert(Kind::Pine, forms(&|look, detail| pine(look, detail)));
    let mut card = |picture: Image| StandardMaterial {
        base_color_texture: Some(images.add(picture)),
        alpha_mode: AlphaMode::Mask(0.5),
        cull_mode: None,
        perceptual_roughness: 0.8,
        reflectance: 0.2,
        ..StandardMaterial::default()
    };
    let leaves = card(leaves());
    let plain = |rough: f32| StandardMaterial {
        perceptual_roughness: rough,
        reflectance: 0.2,
        cull_mode: None,
        ..StandardMaterial::default()
    };
    commands.insert_resource(Nursery {
        trees,
        rocks: (1..=LOOKS as u64).map(|look| meshes.add(rock(look))).collect(),
        flowers: [(1, 0x00F4_90C0), (2, 0x00FF_FAEC), (3, 0x0088_80F0)]
            .map(|(look, petals)| meshes.add(flowers(look, petals)))
            .to_vec(),
        bark: worked.0.clone(),
        petals: materials.add(plain(0.7)),
        leaves: materials.add(leaves),
        stone: land.ground.clone(),
    });
}

/// Decides which squares of woods to work out and which to clear.
fn seek(
    mut woods: ResMut<Woods>,
    homeland: Res<Homeland>,
    me: Res<Me>,
    mut commands: Commands,
) {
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
    let (from, to) = (((feet - REACH) / size).floor().as_ivec2(), ((feet + REACH) / size).floor().as_ivec2());
    let all = (from.y..=to.y).flat_map(|z| (from.x..=to.x).map(move |x| IVec2::new(x, z)));
    for at in all.filter(|at| distance(*at) < REACH) {
        woods.0.entry(at).or_insert_with(|| {
            let (strata, scatter) = (homeland.0.land.strata(), Scatter::new(homeland.0.land.seed()));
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
        let entity = commands.spawn((Transform::default(), Visibility::default())).id();
        let land = &homeland.0.land;
        for thing in things {
            let touched = !land.edits_of(ChunkPos::at(thing.at)).is_empty();
            if !touched || thing.stands(land) {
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

/// Takes away what lost the ground under it.
fn topple(
    mut changes: MessageReader<LandChanged>,
    standing: Query<(Entity, &Standing)>,
    homeland: Res<Homeland>,
    mut commands: Commands,
) {
    let changed: HashSet<ChunkPos> = changes.read().flat_map(|change| change.0.clone()).collect();
    if changed.is_empty() {
        return;
    }
    for (entity, thing) in &standing {
        if changed.contains(&ChunkPos::at(thing.0.at)) && !thing.0.stands(&homeland.0.land) {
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
            Kind::Flowers => {
                let mesh = Mesh3d(self.flowers[look].clone());
                let petals = MeshMaterial3d(self.petals.clone());
                let range = VisibilityRange::abrupt(0.0, 90.0);
                commands.spawn((mesh, petals, range, NotShadowCaster, ChildOf(root)));
            }
            kind => self.stand_tree(commands, root, (kind, look)),
        }
    }

    fn stand_tree(&self, commands: &mut Commands, root: Entity, (kind, look): (Kind, usize)) {
        let Some(forms) = self.trees.get(&kind) else { return };
        let near = VisibilityRange { start_margin: 0.0..0.0, end_margin: NEAR..NEAR + 8.0, use_aabb: false };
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
                let green = MeshMaterial3d(self.leaves.clone());
                commands.spawn((Mesh3d(leaves.clone()), green, range, ChildOf(root)));
            }
        }
    }
}
