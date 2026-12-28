/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:13.838170
+ Revised: 	2026/12/28 04:18:33.329891
*/

//! What lies under the ground: soil, stone, ore and caves.

use crate::cell::{CELL, CHUNK, Cell, ChunkPos, FULL, Ground, cube, index_in_chunk};
use crate::landform::{Landform, Landforms, WATER_LEVEL};
use crate::noise::{plane, ramp, space};
use crate::seed::WorldSeed;
use glam::{IVec3, Mat3, Vec2, Vec3};

const SOIL_DEPTH: f32 = 2.6;
const TURF_DEPTH: f32 = 0.7;
const SNOW_HEIGHT: f32 = 62.0;
/// Land steeper than this (metres up per metre along) is bare rock.
const ROCK_STEEPNESS: f32 = 1.15;
/// Heights between which caves widen from nothing to their full size, so that no river finds them
/// and none ends in a sheer wall beside the water.
const DRY: [f32; 2] = [WATER_LEVEL + 1.5, WATER_LEVEL + 5.0];
/// Turns the noise that caves are cut from. Its own grid runs along the axes of the world, and
/// caves would follow it with ruler-straight walls.
const TURN: Mat3 = Mat3::from_cols_array(&[
    2.0 / 3.0,
    -1.0 / 3.0,
    2.0 / 3.0, //
    2.0 / 3.0,
    2.0 / 3.0,
    -1.0 / 3.0, //
    -1.0 / 3.0,
    2.0 / 3.0,
    2.0 / 3.0, //
]);

/// A vertical line through the land, worked out once and used for every cell on it.
#[derive(Clone, Copy, Debug)]
pub struct Column {
    pub form: Landform,
    /// Metres up per metre along.
    pub steepness: f32,
    /// How close caves may come to the surface: 1 where they may open to the sky.
    mouth: f32,
}

/// The untouched ground of one seed.
#[derive(Clone, Debug)]
pub struct Strata {
    pub landforms: Landforms,
    tunnels: [u64; 2],
    mouths: u64,
    veins: [u64; 3],
    clay: u64,
}

impl Strata {
    /// The ground that grows from `seed`.
    #[must_use]
    pub fn new(seed: WorldSeed) -> Self {
        Self {
            landforms: Landforms::new(seed),
            tunnels: [seed.stream(20), seed.stream(21)],
            mouths: seed.stream(22),
            veins: [seed.stream(23), seed.stream(24), seed.stream(25)],
            clay: seed.stream(26),
        }
    }

    /// The column through a place, given as `(x, z)`.
    #[must_use]
    pub fn column(&self, place: Vec2) -> Column {
        let form = self.landforms.at(place);
        let east = self.landforms.at(place + Vec2::new(CELL, 0.0)).height;
        let south = self.landforms.at(place + Vec2::new(0.0, CELL)).height;
        self.with_slope(place, form, Vec2::new(east - form.height, south - form.height) / CELL)
    }

    fn with_slope(&self, place: Vec2, form: Landform, slope: Vec2) -> Column {
        let mouth = ramp(plane(self.mouths, place / 45.0), 0.25, 0.5);
        Column { form, steepness: slope.length(), mouth }
    }

    /// The cell with its middle at `point`, on its own column.
    #[must_use]
    pub fn cell(&self, column: &Column, point: Vec3) -> Cell {
        let depth = column.form.height - point.y;
        let level = depth / (1.0 + column.steepness * column.steepness).sqrt();
        let mut fill = (level / CELL + 0.5).clamp(0.0, 1.0);
        if fill > 0.0 {
            fill = fill.min(self.outside_caves(column, point, depth));
        }
        Cell { fill: to_fill(fill), ground: self.ground(column, point, depth) }
    }

    /// Every cell of a chunk, in the order of [`index_in_chunk`].
    #[must_use]
    pub fn chunk(&self, pos: ChunkPos) -> Vec<Cell> {
        let columns = self.columns(pos);
        let first = pos.first_cell();
        let mut cells = vec![Cell::default(); index_in_chunk(IVec3::splat(CHUNK - 1)) + 1];
        for local in cube(0..CHUNK) {
            let point = ((first + local).as_vec3() + 0.5) * CELL;
            let column = &columns[index_in_chunk(IVec3::new(local.x, local.z, 0))];
            cells[index_in_chunk(local)] = self.cell(column, point);
        }
        cells
    }

    fn columns(&self, pos: ChunkPos) -> Vec<Column> {
        const LINE: i32 = CHUNK + 1;
        let first = pos.first_cell();
        let place = |x: i32, z: i32| {
            Vec2::new((first.x + x).metres() + CELL / 2.0, (first.z + z).metres() + CELL / 2.0)
        };
        // Neighbours share their heights, so each is worked out once and not three times.
        let forms: Vec<Landform> =
            (0..LINE * LINE).map(|at| self.landforms.at(place(at % LINE, at / LINE))).collect();
        let form = |x: i32, z: i32| forms[usize::try_from(z * LINE + x).unwrap_or(0)];
        (0..CHUNK)
            .flat_map(|z| (0..CHUNK).map(move |x| (x, z)))
            .map(|(x, z)| {
                let here = form(x, z);
                let (east, south) = (form(x + 1, z).height, form(x, z + 1).height);
                let slope = Vec2::new(east - here.height, south - here.height) / CELL;
                self.with_slope(place(x, z), here, slope)
            })
            .collect()
    }

    /// How full a cell stays once the caves are cut out of it.
    fn outside_caves(&self, column: &Column, point: Vec3, depth: f32) -> f32 {
        let dry = ramp(column.form.height, DRY[0], DRY[1]);
        let room = ramp(depth, 2.0, 9.0).max(column.mouth) * dry;
        if room <= 0.0 {
            return 1.0;
        }
        let stretched = TURN * (point * Vec3::new(1.0, 1.7, 1.0)) / 30.0;
        let a = space(self.tunnels[0], stretched);
        let b = space(self.tunnels[1], stretched);
        let width = 0.125 * room;
        let metres = ((a * a + b * b).sqrt() - width) * 16.0;
        (metres / CELL + 0.5).clamp(0.0, 1.0)
    }

    /// What lies in sight at the top of a column.
    #[must_use]
    pub fn top(&self, column: &Column) -> Ground {
        self.ground(column, Vec3::ZERO, 0.0)
    }

    fn ground(&self, column: &Column, point: Vec3, depth: f32) -> Ground {
        let height = column.form.height;
        if height < WATER_LEVEL + 0.8 && depth < SOIL_DEPTH {
            return Ground::Sand;
        }
        if height > SNOW_HEIGHT && column.steepness < 1.6 && depth < 1.2 {
            return Ground::Snow;
        }
        let rocky = column.steepness > ROCK_STEEPNESS || height > SNOW_HEIGHT;
        if rocky || depth > SOIL_DEPTH {
            return self.deep_ground(point, depth);
        }
        if depth < TURF_DEPTH { Ground::Turf } else { Ground::Soil }
    }

    fn deep_ground(&self, point: Vec3, depth: f32) -> Ground {
        if depth < 1.0 {
            return Ground::Stone;
        }
        let vein = |index: usize, size: f32| space(self.veins[index], point / size);
        if depth > 14.0 && vein(2, 5.0) > 0.66 {
            Ground::Crystal
        } else if depth > 7.0 && vein(1, 6.0) > 0.62 {
            Ground::Iron
        } else if vein(0, 6.0) > 0.6 {
            Ground::Copper
        } else if depth < 7.0 && space(self.clay, point / 11.0) > 0.42 {
            Ground::Clay
        } else {
            Ground::Stone
        }
    }
}

trait Metres {
    fn metres(self) -> f32;
}

impl Metres for i32 {
    #[expect(clippy::cast_precision_loss, reason = "exact up to 16 million cells from the start")]
    fn metres(self) -> f32 {
        self as f32 * CELL
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "always 0 to 255")]
fn to_fill(part: f32) -> u8 {
    (part * f32::from(FULL)).round() as u8
}
