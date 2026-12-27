//! Grass and meadow flowers on the ground around the player.

use bevy::asset::embedded_asset;
use bevy::light::NotShadowCaster;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use siltir_farming::PlotPos;
use siltir_ui_land::palette::grass_colour;
use siltir_ui_land::{LandDrawn, Piece};
use siltir_ui_shared::shape::{Corner, Shape};
use siltir_ui_shared::{Dice, FieldChanged, Homeland, Me, paint, world_is_open};
use siltir_world::noise::{plane, ramp};
use siltir_world::seed::mix;
use siltir_world::{CHUNK_METRES, Ground};
use std::collections::HashSet;
use std::sync::Arc;

/// Blades on each square metre.
const DENSITY: f32 = 130.0;
/// The part of them that is left further away, where each is wider and simpler.
const SPARSE: f32 = 0.55;
/// How near grass has all its blades, in metres.
const FINE: f32 = 13.0;
/// How far from the player grass grows, in metres. The shader sinks it just before.
const REACH: f32 = 54.0;
const FLOWERS: [u32; 5] = [0x00F4_F0E4, 0x00E8_C43C, 0x00C8_4A3A, 0x007C_78D8, 0x00E0_96BC];

/// Lets a material sway in the wind.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub struct Sway {}

impl MaterialExtension for Sway {
    fn vertex_shader() -> ShaderRef {
        "embedded://siltir_ui_nature/grass.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

type GrassMaterial = ExtendedMaterial<StandardMaterial, Sway>;

#[derive(Resource)]
struct Meadow(Handle<GrassMaterial>);

/// Grass being worked out for a piece of ground.
#[derive(Component)]
struct Sprouting {
    task: Task<Option<Mesh>>,
    fine: bool,
}

/// Points from a piece of ground to its grass.
#[derive(Component)]
struct Grown {
    grass: Option<Entity>,
    fine: bool,
}

pub fn build(app: &mut App) {
    embedded_asset!(app, "grass.wesl");
    app.add_plugins(MaterialPlugin::<GrassMaterial>::default());
    app.add_systems(Startup, prepare);
    app.add_systems(
        Update,
        (mow_fields, refine, wither, sprout, unfold)
            .chain()
            .after(LandDrawn)
            .run_if(world_is_open),
    );
}

fn prepare(mut commands: Commands, mut materials: ResMut<Assets<GrassMaterial>>) {
    let base = StandardMaterial {
        perceptual_roughness: 0.78,
        reflectance: 0.22,
        cull_mode: None,
        ..StandardMaterial::default()
    };
    commands.insert_resource(Meadow(materials.add(GrassMaterial { base, extension: Sway {} })));
}

fn distance(piece: &Piece, me: &Me) -> f32 {
    let low = piece.pos.corner();
    let feet = me.body.feet;
    feet.distance(feet.clamp(low, low + CHUNK_METRES))
}

/// Gives grass its full detail when the player comes close, and takes it away far off.
fn refine(pieces: Query<(Entity, &Piece, &Grown)>, me: Res<Me>, mut commands: Commands) {
    for (entity, piece, grown) in &pieces {
        let away = distance(piece, &me);
        // The gap between the two distances keeps grass from flickering at the border.
        let change = if grown.fine { away > FINE + 8.0 } else { away < FINE };
        if change && grown.grass.is_some() {
            commands.entity(entity).remove::<Grown>().insert(Old(grown.grass));
        }
    }
}

/// A changed field means different grass: plots carry none.
fn mow_fields(
    mut changes: MessageReader<FieldChanged>,
    homeland: Res<Homeland>,
    pieces: Query<(Entity, &Piece, &Grown)>,
    mut commands: Commands,
) {
    if changes.read().next().is_none() {
        return;
    }
    let tilled: HashSet<IVec2> = homeland.0.field.plots().map(|(pos, _)| square_of(pos)).collect();
    for (entity, piece, grown) in &pieces {
        if tilled.contains(&piece.pos.0.xz()) {
            // The old grass stays until the new is ready, or the whole square would blink.
            commands.entity(entity).remove::<Grown>().insert(Old(grown.grass));
        }
    }
}

fn square_of(pos: PlotPos) -> IVec2 {
    (pos.centre(0.0).xz() / CHUNK_METRES).floor().as_ivec2()
}

/// Grass that is about to be replaced.
#[derive(Component)]
struct Old(Option<Entity>);

fn wither(pieces: Query<(Entity, &Piece, &Grown)>, me: Res<Me>, mut commands: Commands) {
    for (entity, piece, grown) in &pieces {
        if distance(piece, &me) >= REACH {
            commands.entity(entity).remove::<Grown>();
            if let Some(grass) = grown.grass {
                commands.entity(grass).despawn();
            }
        }
    }
}

type Bare = (Without<Grown>, Without<Sprouting>);

fn sprout(
    pieces: Query<(Entity, &Piece), Bare>,
    me: Res<Me>,
    homeland: Res<Homeland>,
    mut commands: Commands,
) {
    for (entity, piece) in pieces.iter().filter(|(_, piece)| distance(piece, &me) < REACH) {
        let at = piece.pos.0.xz();
        let plots = homeland.0.field.plots().map(|(pos, _)| pos);
        let tilled: HashSet<PlotPos> = plots.filter(|pos| square_of(*pos) == at).collect();
        let seed = homeland.0.land.seed().stream(70);
        let fine = distance(piece, &me) < FINE;
        let plan = Plan { piece: piece.clone(), tilled, seed, fine };
        let task = AsyncComputeTaskPool::get().spawn(async move { plan.grow() });
        commands.entity(entity).insert(Sprouting { task, fine });
    }
}

fn unfold(
    mut pieces: Query<(Entity, &mut Sprouting, Option<&Old>)>,
    meadow: Res<Meadow>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    for (entity, mut sprouting, old) in &mut pieces {
        let Some(mesh) = check_ready(&mut sprouting.task) else { continue };
        let grass = mesh.map(|mesh| {
            let look = MeshMaterial3d(meadow.0.clone());
            commands.spawn((Mesh3d(meshes.add(mesh)), look, NotShadowCaster, ChildOf(entity))).id()
        });
        if let Some(old) = old.and_then(|old| old.0) {
            commands.entity(old).despawn();
        }
        let fine = sprouting.fine;
        commands.entity(entity).remove::<(Sprouting, Old)>().insert(Grown { grass, fine });
    }
}

/// Everything needed to grow the grass of one piece of ground in the background.
struct Plan {
    piece: Piece,
    tilled: HashSet<PlotPos>,
    seed: u64,
    fine: bool,
}

/// One place where something grows.
#[derive(Clone, Copy)]
struct Root {
    at: Vec3,
    normal: Vec3,
    colour: Vec3,
    /// How tall things grow here, from 0 to 1.
    lush: f32,
}

impl Plan {
    fn grow(&self) -> Option<Mesh> {
        let surface = Arc::clone(&self.piece.surface);
        let pos = self.piece.pos.0;
        let start = u64::from(pos.x.cast_unsigned()) ^ (u64::from(pos.z.cast_unsigned()) << 32);
        let mut dice = Dice::new(self.seed ^ mix(start ^ u64::from(pos.y.cast_unsigned() << 8)));
        let mut shape = Shape::default();
        let mut owed = 0.0;
        let density = if self.fine { DENSITY } else { DENSITY * SPARSE };
        for triangle in surface.indices.chunks_exact(3) {
            let corners = [triangle[0], triangle[1], triangle[2]].map(|index| index as usize);
            if corners.iter().any(|corner| surface.grounds[*corner] != Ground::Turf) {
                continue;
            }
            let [a, b, c] = corners.map(|corner| surface.positions[corner]);
            let normal = corners.iter().map(|corner| surface.normals[*corner]).sum::<Vec3>();
            let normal = normal.normalize_or(Vec3::Y);
            if normal.y < 0.68 {
                continue;
            }
            owed += (b - a).cross(c - a).length() * 0.5 * density;
            while owed >= 1.0 {
                owed -= 1.0;
                let (mut u, mut v) = (dice.roll(), dice.roll());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                self.plant(&mut shape, &mut dice, (a + (b - a) * u + (c - a) * v, normal));
            }
        }
        (!shape.is_empty()).then(|| shape.mesh())
    }

    fn plant(&self, shape: &mut Shape, dice: &mut Dice, (at, normal): (Vec3, Vec3)) {
        let world = self.piece.pos.corner() + at;
        if self.tilled.contains(&PlotPos::at(world)) {
            return;
        }
        let place = world.xz();
        let moisture = self.piece.climate.at(at.xz() / CHUNK_METRES);
        let clumps = plane(self.seed, place / 1.7) * 0.5 + plane(self.seed ^ 5, place / 9.0) * 0.6;
        let lush = (0.55 + clumps * 0.6).clamp(0.12, 1.0) * (0.6 + moisture * 0.4);
        let dry = ramp(plane(self.seed ^ 9, place / 14.0), 0.0, 0.7) * 0.35;
        let colour = grass_colour((moisture - dry).max(0.0)) * dice.between(0.95, 1.2);
        let root = Root { at, normal, colour, lush };
        let bloom = ramp(plane(self.seed ^ 77, place / 11.0), 0.12, 0.6) * moisture;
        if dice.roll() < bloom * 0.022 + 0.0006 {
            let kind = plane(self.seed ^ 78, place / 23.0) * 3.2 + dice.between(0.0, 5.0);
            #[expect(clippy::cast_possible_truncation, reason = "a small whole number")]
            let kind = usize::try_from((kind.floor() as i32).rem_euclid(5)).unwrap_or(0);
            flower(shape, dice, root, FLOWERS[kind]);
        } else {
            blade(shape, dice, root, self.fine);
        }
    }
}

fn blade(shape: &mut Shape, dice: &mut Dice, root: Root, fine: bool) {
    let height = (0.11 + 0.25 * root.lush) * dice.between(0.6, 1.3);
    let turn = Vec2::from_angle(dice.turn());
    let wide = if fine { dice.between(0.013, 0.021) } else { dice.between(0.019, 0.03) };
    let side = Vec3::new(turn.x, 0.0, turn.y) * wide;
    let lean = Vec3::new(dice.around(0.55), 0.0, dice.around(0.55)) * height;
    let normal = (root.normal + Vec3::new(turn.y, 0.0, -turn.x) * 0.12).normalize();
    let tint = Vec3::new(dice.between(0.92, 1.12), 1.0, 1.0);
    let mut corner = |aside: f32, up: f32, light: f32| {
        // Blades bend over more and more towards the tip.
        let at = root.at + side * aside + lean * up * up + Vec3::Y * (height * up - 0.03);
        let uv = Vec2::new(up * height, up);
        shape.corner(Corner { at, normal, uv, colour: root.colour * tint * light })
    };
    let foot = [corner(-1.0, 0.0, 0.62), corner(1.0, 0.0, 0.62)];
    if !fine {
        let tip = corner(0.0, 1.0, 1.4);
        shape.triangle([foot[0], foot[1], tip]);
        return;
    }
    let waist = [corner(-0.9, 0.55, 0.95), corner(0.9, 0.55, 0.95)];
    let tip = corner(0.0, 1.0, 1.45);
    shape.quad([foot[0], foot[1], waist[1], waist[0]]);
    shape.triangle([waist[0], waist[1], tip]);
}

fn flower(shape: &mut Shape, dice: &mut Dice, root: Root, petals: u32) {
    let height = dice.between(0.2, 0.42);
    let head = root.at + Vec3::new(dice.around(0.05), height, dice.around(0.05));
    let look = |at: Vec3, up: f32, colour: Vec3| {
        let normal = Vec3::Y;
        Corner { at, normal, uv: Vec2::new(up * height, up), colour }
    };
    let green = root.colour * 0.6;
    let stem = Vec3::X * 0.006;
    let foot = [
        shape.corner(look(root.at - stem, 0.0, green)),
        shape.corner(look(root.at + stem, 0.0, green)),
        shape.corner(look(head, 1.0, green)),
    ];
    shape.triangle(foot);
    let (size, turn) = (dice.between(0.05, 0.075), dice.turn());
    let colour = paint(petals) * dice.between(0.85, 1.1);
    let heart = shape.corner(look(head + Vec3::Y * 0.012, 1.0, paint(0x00E0_A828)));
    for petal in 0_u8..5 {
        let at = |away: f32, reach: f32| {
            let way = Vec2::from_angle(turn + (f32::from(petal) + away) * 1.2566);
            head + Vec3::new(way.x * reach, 0.012, way.y * reach)
        };
        let left = shape.corner(look(at(-0.42, size), 1.0, colour));
        let right = shape.corner(look(at(0.42, size), 1.0, colour));
        shape.triangle([heart, right, left]);
    }
}
