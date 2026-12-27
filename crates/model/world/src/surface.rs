//! Turns cells into the smooth surface that is drawn (the "surface nets" method): one point in
//! every small cube the surface passes through, joined to its neighbours.

use crate::cell::{CELL, CHUNK, Cell, FULL, Ground};
use glam::{IVec3, Vec3};

/// Cells along each side of a [`Block`]: a chunk and the layer around it that shapes its edge.
pub const BLOCK: i32 = CHUNK + 3;

/// The cells of one chunk plus one layer before it and two after it, on every axis.
#[derive(Clone, Debug)]
pub struct Block {
    cells: Vec<Cell>,
}

impl Block {
    /// Reads the cells through `cell`, which gets places from -1 up to `CHUNK + 1`.
    #[must_use]
    pub fn read(cell: impl Fn(IVec3) -> Cell) -> Self {
        let mut cells = Vec::with_capacity(block_index(IVec3::splat(BLOCK - 1)) + 1);
        for z in 0..BLOCK {
            for y in 0..BLOCK {
                cells.extend((0..BLOCK).map(|x| cell(IVec3::new(x, y, z) - 1)));
            }
        }
        Self { cells }
    }

    /// Whether every cell is on the same side of the surface, which leaves nothing to draw.
    #[must_use]
    pub fn is_uniform(&self) -> bool {
        let first = self.cells.first().is_some_and(|cell| cell.is_solid());
        self.cells.iter().all(|cell| cell.is_solid() == first)
    }

    fn at(&self, place: IVec3) -> Cell {
        self.cells[block_index(place)]
    }
}

#[expect(clippy::cast_sign_loss, reason = "places in a block are never negative")]
fn block_index(place: IVec3) -> usize {
    (place.x + (place.y + place.z * BLOCK) * BLOCK) as usize
}

/// The drawn surface of one chunk. Positions are metres from the chunk's lowest corner.
#[derive(Clone, Debug, Default)]
pub struct Surface {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub grounds: Vec<Ground>,
    pub indices: Vec<u32>,
}

/// The surface that runs through a block.
#[must_use]
pub fn draw_surface(block: &Block) -> Surface {
    let mut surface = Surface::default();
    if block.is_uniform() {
        return surface;
    }
    let mut points = vec![u32::MAX; block.cells.len()];
    for z in 0..BLOCK - 1 {
        for y in 0..BLOCK - 1 {
            for x in 0..BLOCK - 1 {
                let place = IVec3::new(x, y, z);
                if let Some(point) = Point::inside(block, place) {
                    points[block_index(place)] = surface.add(point);
                }
            }
        }
    }
    surface.join(block, &points);
    surface
}

struct Point {
    position: Vec3,
    normal: Vec3,
    ground: Ground,
}

impl Point {
    fn inside(block: &Block, place: IVec3) -> Option<Self> {
        let corners: [Cell; 8] = std::array::from_fn(|index| block.at(place + corner(index)));
        let solid = corners.iter().filter(|cell| cell.is_solid()).count();
        if solid == 0 || solid == 8 {
            return None;
        }
        let depth = corners.map(|cell| f32::from(cell.fill) / f32::from(FULL) - 0.5);
        // The first cell of a block lies one before the chunk, and points sit in cell middles.
        let position = (place.as_vec3() - 0.5 + crossing(&depth)) * CELL;
        Some(Self { position, normal: outward(&depth), ground: top_ground(&corners) })
    }
}

fn corner(index: usize) -> IVec3 {
    let bit = |shift: usize| i32::from(index >> shift & 1 == 1);
    IVec3::new(bit(0), bit(1), bit(2))
}

/// The average of the places where the cube's edges meet the surface.
fn crossing(depth: &[f32; 8]) -> Vec3 {
    let (mut sum, mut count) = (Vec3::ZERO, 0.0);
    for from in 0..8 {
        for axis in [1, 2, 4].into_iter().filter(|axis| from & axis == 0) {
            let (a, b) = (depth[from], depth[from | axis]);
            if (a >= 0.0) != (b >= 0.0) {
                let start = corner(from).as_vec3();
                sum += start.lerp(corner(from | axis).as_vec3(), a / (a - b));
                count += 1.0;
            }
        }
    }
    if count > 0.0 { sum / count } else { Vec3::splat(0.5) }
}

fn outward(depth: &[f32; 8]) -> Vec3 {
    let across = |axis: usize| {
        (0..8).map(|at| if at & axis == 0 { depth[at] } else { -depth[at] }).sum::<f32>()
    };
    Vec3::new(across(1), across(2), across(4)).try_normalize().unwrap_or(Vec3::Y)
}

/// The ground of the highest solid corner, because that is the one in sight.
fn top_ground(corners: &[Cell; 8]) -> Ground {
    (0..8)
        .filter(|index| corners[*index].is_solid())
        .max_by_key(|index| (corner(*index).y, corners[*index].fill))
        .map_or(Ground::Soil, |index| corners[index].ground)
}

impl Surface {
    fn add(&mut self, point: Point) -> u32 {
        self.positions.push(point.position);
        self.normals.push(point.normal);
        self.grounds.push(point.ground);
        u32::try_from(self.positions.len() - 1).unwrap_or(u32::MAX)
    }

    /// Lays two triangles across every cell edge that the surface cuts.
    fn join(&mut self, block: &Block, points: &[u32]) {
        for z in 1..=CHUNK {
            for y in 1..=CHUNK {
                for x in 1..=CHUNK {
                    self.join_at(block, points, IVec3::new(x, y, z));
                }
            }
        }
    }

    fn join_at(&mut self, block: &Block, points: &[u32], place: IVec3) {
        let here = block.at(place).is_solid();
        let around = [IVec3::X, IVec3::Y, IVec3::Z];
        for axis in 0..3 {
            if block.at(place + around[axis]).is_solid() == here {
                continue;
            }
            let (side, up) = (around[(axis + 1) % 3], around[(axis + 2) % 3]);
            let ring = [place, place - side, place - side - up, place - up];
            let [a, b, c, d] = ring.map(|at| points[block_index(at)]);
            if here {
                self.indices.extend([a, b, c, a, c, d]);
            } else {
                self.indices.extend([a, c, b, a, d, c]);
            }
        }
    }
}
