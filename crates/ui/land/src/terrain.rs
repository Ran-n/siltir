/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.231644
+ Revised: 	2026/12/27 19:49:18.231644
*/

//! Keeps the right land on the screen as the player moves and digs.

use crate::drape::{Sources, drape, water};
use crate::material::LandMaterials;
use crate::piece::{Piece, Surroundings, mesh};
use crate::quarry::{Column, Quarry};
use crate::tile::{Choice, Tile, choose};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use siltir_ui_shared::style::renewed;
use siltir_ui_shared::{Drawn, Homeland, LandChanged, Look, Me, Stage, world_is_open};
use siltir_world::scatter::Scatter;
use siltir_world::surface::Surface;
use siltir_world::{CHUNK_METRES, ChunkPos, Land};
use std::collections::HashSet;
use std::sync::Arc;

/// Coarse squares worked on at once.
const DRAPING: usize = 16;
/// Seconds that land stays in memory after it was last needed.
const MEMORY: f32 = 12.0;
/// How far around the player ground is drawn in full depth, in chunks: caves and pits.
const DEPTH_REACH: i32 = 2;

type Meshes2 = (Option<Mesh>, Option<Mesh>);

/// A coarse square on the screen.
struct Sheet {
    entity: Entity,
    needed_at: f32,
}

/// Everything about the land on the screen.
#[derive(Resource, Default)]
pub struct Terrain {
    sheets: HashMap<Tile, Sheet>,
    draping: HashMap<Tile, Task<Meshes2>>,
    columns: HashMap<IVec2, Column>,
    needed_at: HashMap<IVec2, f32>,
    quarry: Quarry,
    choice: Choice,
}

/// Marks the land, so that what stands on it can tell it apart.
#[derive(Component)]
pub struct Ground;

/// The systems that put land on the screen and take it away. What stands on the land runs after
/// them, so that it never deals with ground that is gone.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LandDrawn;

pub fn build(app: &mut App) {
    renewed::<Terrain>(app);
    app.add_systems(
        Update,
        (redraw_changes, collect, plan, show).chain().in_set(LandDrawn).run_if(world_is_open),
    );
    app.add_systems(Update, begin.run_if(in_state(Stage::Growing)).after(show));
}

/// The means to put land on the screen.
#[derive(SystemParam)]
struct Easel<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: Res<'w, LandMaterials>,
    look: Res<'w, Look>,
}

impl Easel<'_, '_> {
    fn stand(&mut self, corner: Vec3) -> Entity {
        let place = Transform::from_translation(corner);
        self.commands.spawn((Drawn, place, Visibility::Hidden)).id()
    }

    fn put_water(&mut self, parent: Entity, water: Mesh) {
        let material = MeshMaterial3d(self.materials.water.clone());
        let mesh = Mesh3d(self.meshes.add(water));
        self.commands.spawn((mesh, material, NotShadowCaster, ChildOf(parent)));
    }

    fn put_ground(&mut self, parent: Entity, ground: Mesh) -> Entity {
        let material = MeshMaterial3d(self.materials.ground.clone());
        let mesh = Mesh3d(self.meshes.add(ground));
        self.commands.spawn((mesh, material, Ground, ChildOf(parent))).id()
    }
}

impl Terrain {
    /// Whether all land near the player is there.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        !self.choice.needed.is_empty() && self.choice.needed.iter().all(|tile| self.is_ready(*tile))
    }

    /// The part of the needed land that is there, from 0 to 1.
    #[must_use]
    pub fn progress(&self) -> f32 {
        let ready = self.choice.needed.iter().filter(|tile| self.is_ready(**tile)).count();
        ready as f32 / self.choice.needed.len().max(1) as f32
    }

    fn is_ready(&self, tile: Tile) -> bool {
        if tile.level == 0 {
            self.columns.get(&tile.at).is_some_and(Column::is_ready)
        } else {
            self.sheets.contains_key(&tile)
        }
    }

    /// Puts a new surface in the place of the old one.
    fn place(&mut self, easel: &mut Easel, pos: ChunkPos, surface: Surface) {
        let Some(column) = self.columns.get_mut(&pos.0.xz()) else { return };
        let old = column.drawn.remove(&pos.0.y).flatten();
        let climate = column.climate;
        let fresh = mesh(&surface, &climate, *easel.look).map(|mesh| {
            let surface = Arc::new(surface);
            let entity = easel.put_ground(column.entity, mesh);
            let height = Transform::from_xyz(0.0, pos.corner().y, 0.0);
            easel.commands.entity(entity).insert((Piece { pos, surface, climate }, height));
            entity
        });
        column.drawn.insert(pos.0.y, fresh);
        if let Some(old) = old {
            easel.commands.entity(old).despawn();
        }
    }
}

/// Changed ground is drawn at once, so that a spade never feels late.
fn redraw_changes(
    mut changes: MessageReader<LandChanged>,
    mut terrain: ResMut<Terrain>,
    homeland: Res<Homeland>,
    mut easel: Easel,
) {
    let changed: HashSet<ChunkPos> = changes.read().flat_map(|change| change.0.clone()).collect();
    if changed.is_empty() {
        return;
    }
    let land = &homeland.0.land;
    let around: Vec<Surroundings> =
        changed.iter().filter_map(|pos| Surroundings::gather(land, *pos)).collect();
    let surfaces = AsyncComputeTaskPool::get().scope(|scope| {
        for one in &around {
            scope.spawn(async move { (one.pos(), one.surface()) });
        }
    });
    for pos in &changed {
        terrain.quarry.outdate(*pos);
        if let Some(column) = terrain.columns.get_mut(&pos.0.xz()) {
            column.include(pos.0.y);
        }
    }
    for (pos, surface) in surfaces {
        terrain.place(&mut easel, pos, surface);
    }
}

fn collect(mut terrain: ResMut<Terrain>, mut homeland: ResMut<Homeland>, mut easel: Easel) {
    let land = &mut homeland.bypass_change_detection().0.land;
    for (pos, surface) in terrain.quarry.collect(land) {
        terrain.place(&mut easel, pos, surface);
    }
    let mut done = Vec::new();
    terrain
        .draping
        .retain(|tile, task| check_ready(task).map(|meshes| done.push((*tile, meshes))).is_none());
    for (tile, (ground, water)) in done {
        let corner = tile.corner();
        let entity = easel.stand(Vec3::new(corner.x, 0.0, corner.y));
        if let Some(ground) = ground {
            let ground = easel.put_ground(entity, ground);
            easel.commands.entity(ground).insert(NotShadowCaster);
        }
        if let Some(water) = water {
            easel.put_water(entity, water);
        }
        terrain.sheets.insert(tile, Sheet { entity, needed_at: 0.0 });
    }
}

fn plan(
    mut terrain: ResMut<Terrain>,
    homeland: Res<Homeland>,
    me: Res<Me>,
    time: (Res<Time>, Easel),
) {
    let (time, mut easel) = time;
    let terrain = &mut *terrain;
    let feet = me.body.feet;
    terrain.choice = choose(feet.xz(), |tile| terrain.is_ready(tile));
    let now = time.elapsed_secs();
    let land = &homeland.0.land;
    for index in 0..terrain.choice.needed.len() {
        let tile = terrain.choice.needed[index];
        if tile.level == 0 {
            terrain.needed_at.insert(tile.at, now);
            if !terrain.columns.contains_key(&tile.at) {
                terrain.columns.insert(tile.at, start_column(land, &mut easel, tile));
            }
        } else if let Some(sheet) = terrain.sheets.get_mut(&tile) {
            sheet.needed_at = now;
        } else if terrain.draping.len() < DRAPING {
            terrain.draping.entry(tile).or_insert_with(|| start_sheet(land, tile, *easel.look));
        }
    }
    include_depths(&mut terrain.columns, feet);
    let near = terrain.choice.needed.iter().filter(|tile| tile.level == 0);
    let columns = near.filter_map(|tile| Some((tile.at, terrain.columns.get(&tile.at)?)));
    terrain.quarry.dig(land, columns);
}

fn start_column(land: &Land, easel: &mut Easel, tile: Tile) -> Column {
    let corner = tile.corner();
    let entity = easel.stand(Vec3::new(corner.x, 0.0, corner.y));
    if let Some(water) = water(&land.strata().landforms, tile) {
        easel.put_water(entity, water);
    }
    Column::plan(land, tile.at, entity)
}

fn start_sheet(land: &Land, tile: Tile, look: Look) -> Task<Meshes2> {
    let (strata, scatter) = (land.strata(), Scatter::new(land.seed()));
    AsyncComputeTaskPool::get().spawn(async move {
        let ground = drape(Sources { strata: &strata, scatter: &scatter, look }, tile);
        (Some(ground), water(&strata.landforms, tile))
    })
}

/// Caves and pits around the player are drawn too, not only the surface.
fn include_depths(columns: &mut HashMap<IVec2, Column>, feet: Vec3) {
    let here = ChunkPos::at(feet).0;
    for z in -DEPTH_REACH..=DEPTH_REACH {
        for x in -DEPTH_REACH..=DEPTH_REACH {
            if let Some(column) = columns.get_mut(&(here.xz() + IVec2::new(x, z))) {
                (-1..=1).for_each(|step| column.include_if_near(here.y + step));
            }
        }
    }
}

fn show(
    mut terrain: ResMut<Terrain>,
    mut sights: Query<&mut Visibility>,
    mut homeland: ResMut<Homeland>,
    time: (Res<Time>, Commands),
) {
    let (time, mut commands) = time;
    let Terrain { sheets, columns, needed_at, choice, .. } = &mut *terrain;
    let mut set = |entity: Entity, shown: bool| {
        if let Ok(mut sight) = sights.get_mut(entity) {
            let wanted = if shown { Visibility::Inherited } else { Visibility::Hidden };
            sight.set_if_neq(wanted);
        }
    };
    sheets.iter().for_each(|(tile, sheet)| set(sheet.entity, choice.shown.contains(tile)));
    for (at, column) in &*columns {
        set(column.entity, choice.shown.contains(&Tile { level: 0, at: *at }));
    }
    let old = time.elapsed_secs() - MEMORY;
    sheets.retain(|_, sheet| {
        let keep = sheet.needed_at >= old || sheet.needed_at <= 0.0;
        if !keep {
            commands.entity(sheet.entity).despawn();
        }
        keep
    });
    let before = columns.len();
    columns.retain(|at, column| {
        let keep = needed_at.get(at).is_some_and(|needed| *needed >= old);
        if !keep {
            commands.entity(column.entity).despawn();
        }
        keep
    });
    if columns.len() < before {
        needed_at.retain(|at, _| columns.contains_key(at));
        let near = |pos: ChunkPos| {
            (-1..=1)
                .any(|z| (-1..=1).any(|x| columns.contains_key(&(pos.0.xz() + IVec2::new(x, z)))))
        };
        homeland.bypass_change_detection().0.land.forget_unless(near);
    }
}

/// The game begins once there is ground to stand on and a view to look at.
fn begin(terrain: Res<Terrain>, mut next: ResMut<NextState<Stage>>) {
    if terrain.is_complete() {
        info!("the land around the player is ready");
        next.set(Stage::Playing);
    }
}

/// The side of a column, for whoever places things on it.
pub const COLUMN: f32 = CHUNK_METRES;
