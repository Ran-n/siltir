/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:18.829423
+ Revised: 	2026/12/27 22:49:19.209510
*/

//! Grass on the ground around the player, and the small things that grow in it.
//!
//! Short grass is part of the turf itself: whoever digs up the turf has it. Everything taller
//! comes from [`siltir_world::wild`] and can be picked.

use crate::trees::Detail;
use bevy::asset::embedded_asset;
use bevy::light::NotShadowCaster;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use siltir_farming::PlotPos;
use siltir_realm::Realm;
use siltir_ui_land::palette::grass_colour;
use siltir_ui_land::{LandDrawn, Piece};
use siltir_ui_shared::shape::{Corner, Shape};
use siltir_ui_shared::small::{Sketch, draw};
use siltir_ui_shared::{Dice, FieldChanged, Homeland, Look, Me, WildChanged, world_is_open};
use siltir_world::noise::{plane, ramp};
use siltir_world::scatter::Scatter;
use siltir_world::seed::mix;
use siltir_world::strata::Strata;
use siltir_world::{CHUNK_METRES, Ground, Wild};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// How near grass has all its blades, in metres.
const FINE: f32 = 13.0;
/// How far from the player grass grows, in metres. The shader sinks it just before.
const REACH: f32 = 54.0;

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
        (mow, refine, wither, sprout, unfold).chain().after(LandDrawn).run_if(world_is_open),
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

/// A changed field or a picked flower means different grass on its square.
fn mow(
    mut changes: (MessageReader<FieldChanged>, MessageReader<WildChanged>),
    homeland: Res<Homeland>,
    pieces: Query<(Entity, &Piece, Option<&Grown>)>,
    mut commands: Commands,
) {
    let mut squares: HashSet<IVec2> =
        changes.1.read().flat_map(|change| change.0.clone()).collect();
    if changes.0.read().count() > 0 {
        squares.extend(homeland.0.field.plots().map(|(pos, _)| square_of(pos)));
    }
    if squares.is_empty() {
        return;
    }
    for (entity, piece, grown) in &pieces {
        if !squares.contains(&piece.pos.0.xz()) {
            continue;
        }
        // Grass that is still being worked out begins again, as it knows only the old state.
        commands.entity(entity).remove::<Sprouting>();
        if let Some(grown) = grown {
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
    world: (Res<Homeland>, Res<Look>),
    mut commands: Commands,
) {
    let (homeland, look) = world;
    let realm = &homeland.0;
    for (entity, piece) in pieces.iter().filter(|(_, piece)| distance(piece, &me) < REACH) {
        let at = piece.pos.0.xz();
        // Drawn ground reaches a little over the edge, so the next metre belongs here too.
        let first = at * METRES - 1;
        let is_near = |spot: &IVec2| {
            let inside = *spot - first;
            inside.min_element() >= 0 && inside.max_element() < METRES + 2
        };
        let plots = realm.field.plots().map(|(pos, _)| pos);
        let taken = realm.taken.wild().map(|(spot, _)| spot);
        let detail = if distance(piece, &me) < FINE { Detail::Near } else { Detail::Far };
        let fine = detail == Detail::Near;
        let plan = Plan {
            piece: piece.clone(),
            tilled: plots.filter(|pos| is_near(&IVec2::new(pos.x, pos.z))).collect(),
            taken: taken.filter(is_near).collect(),
            strata: realm.land.strata(),
            seed: realm.land.seed().stream(70),
            scatter: Scatter::new(realm.land.seed()),
            covered: covered(realm, piece),
            laid: realm.laid.wilds().filter(|wild| is_near(&wild.spot)).collect(),
            style: Style::of(*look, detail),
        };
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

/// Whole metres along each side of a chunk.
const METRES: i32 = 16;

/// How grass is drawn, in one look and at one distance.
#[derive(Clone, Copy, Debug)]
struct Style {
    look: Look,
    fine: bool,
    /// Blades on each square metre.
    density: f32,
    /// The narrowest and widest blade, in metres.
    width: [f32; 2],
    /// How much lighter or darker than the others a blade can be.
    light: [f32; 2],
    /// The light at the foot, the waist and the tip of a blade.
    shades: [f32; 3],
}

impl Style {
    fn of(look: Look, detail: Detail) -> Self {
        let fine = detail == Detail::Near;
        let near = look.choose(
            ([0.0045, 0.009], 210.0, [0.34, 0.80, 1.25]),
            ([0.013, 0.021], 130.0, [0.62, 0.95, 1.45]),
        );
        let far = look.choose(
            ([0.012, 0.020], 88.0, [0.34, 0.80, 1.15]),
            ([0.019, 0.030], 72.0, [0.62, 0.95, 1.40]),
        );
        let (width, density, shades) = if fine { near } else { far };
        Self { look, fine, density, width, light: look.choose([0.8, 1.4], [0.95, 1.2]), shades }
    }
}

/// The heights at which something with a closed floor stands, by square metre.
fn covered(realm: &Realm, piece: &Piece) -> HashMap<IVec2, Vec<f32>> {
    let column = piece.pos.0.xz();
    let mut covered: HashMap<IVec2, Vec<f32>> = HashMap::new();
    for (place, built) in realm.builds.iter() {
        let foot = place.foot();
        let is_near = (foot.xz() / CHUNK_METRES - column.as_vec2() - 0.5).abs().max_element() < 0.6;
        if is_near && matches!(built.piece, siltir_building::Piece::Plain(..)) {
            covered.entry(IVec2::new(place.x, place.z)).or_default().push(foot.y);
        }
    }
    covered
}

/// Everything needed to grow the grass of one piece of ground in the background.
struct Plan {
    piece: Piece,
    tilled: HashSet<PlotPos>,
    taken: HashSet<IVec2>,
    /// The squares with a floor on the ground, where no grass shows.
    covered: HashMap<IVec2, Vec<f32>>,
    /// What players put down.
    laid: Vec<Wild>,
    strata: Arc<Strata>,
    scatter: Scatter,
    seed: u64,
    style: Style,
}

/// One place where grass grows.
#[derive(Clone, Copy)]
struct Root {
    at: Vec3,
    normal: Vec3,
    colour: Vec3,
    /// How tall things grow here, from 0 to 1.
    lush: f32,
}

/// How something small got to its place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Grown,
    Laid,
}

/// Three corners of the ground.
#[derive(Clone, Copy)]
struct Patch {
    corners: [Vec3; 3],
    normal: Vec3,
    /// Whether anything grows here by itself: turf that is not too steep.
    is_turf: bool,
    is_gentle: bool,
}

impl Patch {
    fn area(&self) -> f32 {
        let [a, b, c] = self.corners;
        (b - a).cross(c - a).length() * 0.5
    }

    /// The height at a place, if the patch lies there.
    fn height_at(&self, place: Vec2) -> Option<f32> {
        let [a, b, c] = self.corners;
        let across =
            |from: Vec3, to: Vec3, at: Vec2| (to.xz() - from.xz()).perp_dot(at - from.xz());
        let whole = across(a, b, c.xz());
        if whole.abs() < 1e-7 {
            return None;
        }
        let shares = [across(b, c, place), across(c, a, place), across(a, b, place)];
        let shares = shares.map(|share| share / whole);
        let inside = shares.iter().all(|share| *share >= -1e-4);
        inside.then(|| shares[0] * a.y + shares[1] * b.y + shares[2] * c.y)
    }
}

impl Plan {
    fn grow(&self) -> Option<Mesh> {
        let pos = self.piece.pos.0;
        let start = u64::from(pos.x.cast_unsigned()) ^ (u64::from(pos.z.cast_unsigned()) << 32);
        let mut dice = Dice::new(self.seed ^ mix(start ^ u64::from(pos.y.cast_unsigned() << 8)));
        let mut shape = Shape::default();
        let mut owed = 0.0;
        let mut wilds = self.wilds();
        for patch in self.patches() {
            self.place_wilds(&mut shape, &mut wilds, &patch);
            if patch.is_turf {
                owed += patch.area() * self.style.density;
                self.sow(&mut shape, &patch, (&mut dice, &mut owed));
            }
        }
        (!shape.is_empty()).then(|| shape.mesh())
    }

    /// Scatters the blades that are `owed` over a patch, and leaves the part of one that is over.
    fn sow(&self, shape: &mut Shape, patch: &Patch, (dice, owed): (&mut Dice, &mut f32)) {
        let [a, b, c] = patch.corners;
        while *owed >= 1.0 {
            *owed -= 1.0;
            let (mut u, mut v) = (dice.roll(), dice.roll());
            if u + v > 1.0 {
                (u, v) = (1.0 - u, 1.0 - v);
            }
            let at = a + (b - a) * u + (c - a) * v;
            let place = self.piece.pos.corner() + at;
            if !self.tilled.contains(&PlotPos::at(place)) && !self.is_covered(place) {
                self.blade(shape, dice, self.root(at, patch.normal));
            }
        }
    }

    /// The ground, except what hangs over.
    fn patches(&self) -> impl Iterator<Item = Patch> + '_ {
        let surface = &self.piece.surface;
        surface.indices.as_chunks::<3>().0.iter().filter_map(|triangle| {
            let corners = triangle.map(|index| index as usize);
            let normal = corners.iter().map(|corner| surface.normals[*corner]).sum::<Vec3>();
            let normal = normal.normalize_or(Vec3::Y);
            let is_turf = corners.iter().all(|corner| surface.grounds[*corner] == Ground::Turf);
            let corners = corners.map(|corner| surface.positions[corner]);
            let is_gentle = normal.y >= 0.68;
            let is_turf = is_turf && is_gentle;
            (normal.y > 0.05).then_some(Patch { corners, normal, is_turf, is_gentle })
        })
    }

    /// The small things on this square, by the square metre they are on: what grew there and nobody
    /// took, and over that what players put down.
    fn wilds(&self) -> HashMap<IVec2, (Wild, Origin)> {
        const WIDE: i32 = METRES + 2;
        let first = self.piece.pos.0.xz() * METRES - 1;
        (0..WIDE * WIDE)
            .map(|index| first + IVec2::new(index % WIDE, index / WIDE))
            .filter(|spot| !self.taken.contains(spot))
            .filter(|spot| !self.tilled.contains(&PlotPos { x: spot.x, z: spot.y }))
            .filter(|spot| !self.covered.contains_key(spot))
            .filter_map(|spot| {
                Some((spot, (self.scatter.wild(&self.strata, spot)?, Origin::Grown)))
            })
            .chain(self.laid.iter().map(|wild| (wild.spot, (*wild, Origin::Laid))))
            .collect()
    }

    /// Draws whatever stands on a patch of ground, and strikes it off the list.
    fn place_wilds(
        &self,
        shape: &mut Shape,
        wilds: &mut HashMap<IVec2, (Wild, Origin)>,
        patch: &Patch,
    ) {
        let corner = self.piece.pos.corner();
        let flat = patch.corners.map(|at| (at + corner).xz());
        let low = flat[0].min(flat[1]).min(flat[2]).floor().as_ivec2();
        let high = flat[0].max(flat[1]).max(flat[2]).floor().as_ivec2();
        let spots = (low.y..=high.y).flat_map(|z| (low.x..=high.x).map(move |x| IVec2::new(x, z)));
        for spot in spots {
            let Some((wild, origin)) = wilds.get(&spot) else { continue };
            let at = wild.at - corner;
            let Some(height) = patch.height_at(at.xz()) else { continue };
            let fits = (height - at.y).abs() < 0.45;
            let grows = patch.is_gentle && (patch.is_turf || !wild.kind.needs_turf());
            if fits && (grows || *origin == Origin::Laid) {
                let foot = at.with_y(height);
                let green = self.root(foot, patch.normal).colour;
                let Style { look, fine, .. } = self.style;
                draw(shape, wild, Sketch { look, foot, green, fine });
                wilds.remove(&spot);
            }
        }
    }

    /// Whether a piece stands on the ground here.
    fn is_covered(&self, place: Vec3) -> bool {
        let floors = self.covered.get(&place.xz().floor().as_ivec2());
        floors.is_some_and(|floors| floors.iter().any(|floor| (floor - place.y).abs() < 0.55))
    }

    fn root(&self, at: Vec3, normal: Vec3) -> Root {
        let place = (self.piece.pos.corner() + at).xz();
        let moisture = self.piece.climate.at(at.xz() / CHUNK_METRES);
        let clumps = plane(self.seed, place / 1.7) * 0.5 + plane(self.seed ^ 5, place / 9.0) * 0.6;
        let lush = (0.55 + clumps * 0.6).clamp(0.12, 1.0) * (0.6 + moisture * 0.4);
        let dry = ramp(plane(self.seed ^ 9, place / 14.0), 0.0, 0.7) * 0.35;
        let colour = grass_colour(self.style.look, (moisture - dry).max(0.0));
        Root { at, normal, colour, lush }
    }

    fn blade(&self, shape: &mut Shape, dice: &mut Dice, root: Root) {
        let Style { look, fine, width, light, shades, .. } = self.style;
        let height = (0.09 + 0.17 * root.lush) * dice.between(0.6, 1.3);
        let turn = Vec2::from_angle(dice.turn());
        let side = Vec3::new(turn.x, 0.0, turn.y) * dice.between(width[0], width[1]);
        let lean = Vec3::new(dice.around(0.55), 0.0, dice.around(0.55)) * height;
        let round = Vec3::new(turn.y, 0.0, -turn.x) * look.choose(0.3, 0.12);
        let normal = (root.normal + round).normalize();
        let red = look.choose([0.85, 1.25], [0.92, 1.12]);
        let blue = look.choose([0.8, 1.1], [1.0, 1.0]);
        let tint = Vec3::new(dice.between(red[0], red[1]), 1.0, dice.between(blue[0], blue[1]));
        let colour = root.colour * tint * dice.between(light[0], light[1]);
        let mut corner = |aside: f32, up: f32, shade: f32| {
            // Blades bend over more and more towards the tip.
            let at = root.at + side * aside + lean * up * up + Vec3::Y * (height * up - 0.03);
            let uv = Vec2::new(up * height, up);
            shape.corner(Corner { at, normal, uv, colour: colour * shade })
        };
        let foot = [corner(-1.0, 0.0, shades[0]), corner(1.0, 0.0, shades[0])];
        let tip = corner(0.0, 1.0, shades[2]);
        if fine {
            let waist = [corner(-0.88, 0.53, shades[1]), corner(0.88, 0.53, shades[1])];
            shape.quad([foot[0], foot[1], waist[1], waist[0]]);
            shape.triangle([waist[0], waist[1], tip]);
        } else {
            shape.triangle([foot[0], foot[1], tip]);
        }
    }
}
