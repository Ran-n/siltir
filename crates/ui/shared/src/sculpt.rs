/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.892816
+ Revised: 	2026/12/27 19:49:23.892816
*/

//! Sculpts smooth bodies out of soft lumps that melt into each other, like clay.

use crate::shape::{Corner, Shape, Stuff};
use bevy::prelude::*;
use siltir_world::noise::space;

/// One lump of clay: a thick line with round ends.
#[derive(Clone, Copy, Debug)]
pub struct Lump {
    pub from: Vec3,
    pub to: Vec3,
    pub thick: f32,
    pub thin: f32,
    /// How much it is stretched along each axis.
    pub stretch: Vec3,
    /// How far it melts into its neighbours, in metres.
    pub melt: f32,
    pub colour: Vec3,
    pub stuff: Stuff,
}

impl Lump {
    /// A ball.
    #[must_use]
    pub const fn ball(at: Vec3, radius: f32, look: (Vec3, Stuff)) -> Self {
        Self::limb([at, at], [radius, radius], look)
    }

    /// A thick line between two points, with a radius at each.
    #[must_use]
    pub const fn limb(ends: [Vec3; 2], radii: [f32; 2], (colour, stuff): (Vec3, Stuff)) -> Self {
        let ([from, to], [thick, thin]) = (ends, radii);
        Self { from, to, thick, thin, stretch: Vec3::ONE, melt: 0.03, colour, stuff }
    }

    /// The same, stretched along each axis.
    #[must_use]
    pub const fn stretched(self, x: f32, y: f32, z: f32) -> Self {
        Self { stretch: Vec3::new(x, y, z), ..self }
    }

    /// The same, melting further or less far into its neighbours.
    #[must_use]
    pub const fn melting(self, melt: f32) -> Self {
        Self { melt, ..self }
    }

    fn distance(&self, at: Vec3) -> f32 {
        let way = self.to - self.from;
        let along = (at - self.from).dot(way) / way.length_squared().max(1e-9);
        let along = along.clamp(0.0, 1.0);
        let away = (at - self.from - way * along) / self.stretch;
        let radius = self.thick + (self.thin - self.thick) * along;
        (away.length() - radius) * self.stretch.min_element()
    }

    fn reach(&self) -> Vec3 {
        self.stretch * self.thick.max(self.thin) + 0.02
    }
}

/// A body made of lumps.
#[derive(Clone, Debug, Default)]
pub struct Sculpture {
    pub lumps: Vec<Lump>,
    /// How deep the folds in cloth are, in metres.
    pub folds: f32,
}

impl Sculpture {
    /// The distance from a point to the surface, negative inside.
    fn distance(&self, at: Vec3) -> f32 {
        let mut all = f32::MAX;
        for lump in &self.lumps {
            let one = lump.distance(at);
            let melt = lump.melt.max(1e-4);
            let near = (melt - (all - one).abs()).max(0.0) / melt;
            all = all.min(one) - near * near * melt * 0.25;
        }
        all
    }

    /// Where a line from outside first meets the surface. `way` is a step of one millimetre or so.
    #[must_use]
    pub fn touch(&self, from: Vec3, way: Vec3) -> Vec3 {
        let line = (0_u16..600).map(|step| from + way * f32::from(step));
        line.clone().find(|at| self.distance(*at) <= 0.0).unwrap_or(from)
    }

    /// The place nearest to a point that is `above` metres over the surface.
    #[must_use]
    pub fn on(&self, near: Vec3, above: f32) -> Vec3 {
        // Lumps that melt together bend distances a little, so it takes a few steps.
        (0..6).fold(near, |at, _| at - self.outward(at) * (self.folded(at) - above))
    }

    fn folded(&self, at: Vec3) -> f32 {
        let plain = self.distance(at);
        if self.folds <= 0.0 || plain.abs() > 0.03 || self.nearest(at).stuff != Stuff::Cloth {
            return plain;
        }
        let creases = 1.0 - space(5, at * Vec3::new(8.0, 17.0, 8.0) + at.zxy() * 6.0).abs() * 2.0;
        plain - creases * self.folds
    }

    fn nearest(&self, at: Vec3) -> &Lump {
        let mut best = (&self.lumps[0], f32::MAX);
        for lump in &self.lumps {
            let distance = lump.distance(at);
            if distance < best.1 {
                best = (lump, distance);
            }
        }
        best.0
    }

    /// The colour at a point: lumps of one stuff run into each other like wet paint, as far as the
    /// one that melts less.
    fn blended(&self, at: Vec3, nearest: &Lump) -> Vec3 {
        let closest = nearest.distance(at);
        let alike = self.lumps.iter().filter(|lump| lump.stuff == nearest.stuff);
        let (mut sum, mut whole) = (Vec3::ZERO, 0.0);
        for lump in alike {
            let share = (-(lump.distance(at) - closest) * 5.0
                / lump.melt.min(nearest.melt).max(1e-3))
            .exp();
            sum += lump.colour * share;
            whole += share;
        }
        sum / whole
    }

    /// Adds the surface to a shape, with a point about every `fineness` metres.
    pub fn carve(&self, shape: &mut Shape, fineness: f32) {
        if self.lumps.is_empty() {
            return;
        }
        let grid = Grid::around(self, fineness);
        let cells = (0..grid.count()).map(|index| grid.cell(index));
        let points: Vec<Option<u32>> = cells
            .map(|cell| Some(cell).filter(|cell| cell.cmplt(grid.size - 1).all()))
            .map(|cell| cell.and_then(|cell| grid.point(cell)).map(|at| self.corner(shape, at)))
            .collect();
        for index in 0..grid.count() {
            let cell = grid.cell(index);
            if cell.cmpgt(IVec3::ZERO).all() && cell.cmplt(grid.size - 1).all() {
                grid.join(shape, &points, cell);
            }
        }
    }

    fn corner(&self, shape: &mut Shape, at: Vec3) -> u32 {
        let look = self.nearest(at);
        shape.stuff = look.stuff;
        let (normal, colour) = (self.outward(at), self.blended(at, look));
        shape.corner(Corner { at, normal, uv: Vec2::ZERO, colour })
    }

    fn outward(&self, at: Vec3) -> Vec3 {
        const STEP: f32 = 0.0025;
        let across = |axis: Vec3| self.folded(at + axis * STEP) - self.folded(at - axis * STEP);
        Vec3::new(across(Vec3::X), across(Vec3::Y), across(Vec3::Z)).normalize_or(Vec3::Y)
    }
}

/// The distances to a sculpture on a fine grid.
struct Grid {
    corner: Vec3,
    step: f32,
    size: IVec3,
    depths: Vec<f32>,
}

impl Grid {
    fn around(body: &Sculpture, step: f32) -> Self {
        let low = |lump: &Lump| lump.from.min(lump.to) - lump.reach();
        let high = |lump: &Lump| lump.from.max(lump.to) + lump.reach();
        let corner = body.lumps.iter().map(low).fold(Vec3::MAX, Vec3::min) - step * 2.0;
        let end = body.lumps.iter().map(high).fold(Vec3::MIN, Vec3::max) + step * 2.0;
        let size = ((end - corner) / step).ceil().as_ivec3() + 1;
        let mut grid = Self { corner, step, size, depths: Vec::new() };
        let depth = |index| body.folded(corner + grid.cell(index).as_vec3() * step);
        let depths = (0..grid.count()).map(depth).collect();
        grid.depths = depths;
        grid
    }

    fn count(&self) -> usize {
        usize::try_from(self.size.element_product()).unwrap_or(0)
    }

    fn cell(&self, index: usize) -> IVec3 {
        let index = i32::try_from(index).unwrap_or(0);
        let row = index / self.size.x;
        IVec3::new(index % self.size.x, row % self.size.y, row / self.size.y)
    }

    fn index(&self, cell: IVec3) -> usize {
        let index = cell.x + (cell.y + cell.z * self.size.y) * self.size.x;
        usize::try_from(index).unwrap_or(0)
    }

    fn depth(&self, cell: IVec3) -> f32 {
        self.depths[self.index(cell)]
    }

    /// The middle of the places where the edges of a cell meet the surface.
    fn point(&self, cell: IVec3) -> Option<Vec3> {
        let corner = |index: i32| IVec3::new(index & 1, index >> 1 & 1, index >> 2);
        let (mut sum, mut count) = (Vec3::ZERO, 0.0);
        let edges = (0..8).flat_map(|from| [1, 2, 4].map(|axis| (from, axis)));
        for (from, axis) in edges.filter(|(from, axis)| from & axis == 0) {
            let (a, b) = (corner(from), corner(from | axis));
            let (near, far) = (self.depth(cell + a), self.depth(cell + b));
            if (near < 0.0) != (far < 0.0) {
                sum += a.as_vec3().lerp(b.as_vec3(), near / (near - far));
                count += 1.0;
            }
        }
        (count > 0.0).then(|| self.corner + (cell.as_vec3() + sum / count) * self.step)
    }

    fn join(&self, shape: &mut Shape, points: &[Option<u32>], cell: IVec3) {
        let ways = [IVec3::X, IVec3::Y, IVec3::Z];
        let inside = self.depth(cell) < 0.0;
        for axis in 0..3 {
            if (self.depth(cell + ways[axis]) < 0.0) == inside {
                continue;
            }
            let (side, up) = (ways[(axis + 1) % 3], ways[(axis + 2) % 3]);
            let ring = [cell, cell - side, cell - side - up, cell - up];
            let [Some(a), Some(b), Some(c), Some(d)] = ring.map(|at| points[self.index(at)]) else {
                continue;
            };
            shape.quad(if inside { [a, b, c, d] } else { [a, d, c, b] });
        }
    }
}
