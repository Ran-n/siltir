/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:17.487194
+ Revised: 	2026/12/27 19:49:17.487194
*/

//! Coarse land for the distance, and sheets of water.

use crate::palette::tone;
use crate::tile::Tile;
use bevy::prelude::*;
use siltir_ui_shared::shape::{Corner, Shape};
use siltir_ui_shared::{Look, paint};
use siltir_world::scatter::Scatter;
use siltir_world::strata::Strata;
use siltir_world::{Landforms, WATER_LEVEL};

/// Quads along each side of a coarse square.
const QUADS: u16 = 32;
/// Land this little above the water still gets water under it, so that no gap shows at the bank.
const BANK: f32 = 0.7;

/// What far land is made from.
#[derive(Clone, Copy, Debug)]
pub struct Sources<'a> {
    pub strata: &'a Strata,
    pub scatter: &'a Scatter,
    pub look: Look,
}

/// The coarse ground of a square, from its north-west corner. Its edges hang down a little, which
/// hides the seam to finer or coarser land.
#[must_use]
pub fn drape(sources: Sources, tile: Tile) -> Mesh {
    let grid = Grid::of(tile, QUADS);
    let mut shape = Shape::default();
    for row in 0..=QUADS + 2 {
        for column in 0..=QUADS + 2 {
            shape.corner(grid.ground(sources, (column, row), tile.level));
        }
    }
    grid.join(&mut shape, QUADS + 2, |_| true);
    shape.mesh()
}

/// The water of a square, if there is any.
#[must_use]
pub fn water(landforms: &Landforms, tile: Tile) -> Option<Mesh> {
    let quads = if tile.level == 0 { 8 } else { QUADS };
    let grid = Grid::of(tile, quads);
    let mut shape = Shape::default();
    let mut depths = Vec::new();
    for row in 0..=quads {
        for column in 0..=quads {
            let at = grid.place(column, row);
            let depth = WATER_LEVEL - landforms.at(grid.corner + at).height;
            depths.push(depth);
            shape.corner(Corner {
                at: Vec3::new(at.x, WATER_LEVEL, at.y),
                normal: Vec3::Y,
                uv: Vec2::new(depth, 0.0),
                colour: Vec3::ONE,
            });
        }
    }
    grid.join(&mut shape, quads, |corners| {
        corners.iter().any(|corner| depths[*corner as usize] > -BANK)
    });
    (!shape.is_empty()).then(|| shape.mesh())
}

struct Grid {
    corner: Vec2,
    step: f32,
}

impl Grid {
    fn of(tile: Tile, quads: u16) -> Self {
        Self { corner: tile.corner(), step: tile.size() / f32::from(quads) }
    }

    fn place(&self, column: u16, row: u16) -> Vec2 {
        Vec2::new(f32::from(column), f32::from(row)) * self.step
    }

    /// A corner of the ground. The outermost ring is the hanging edge.
    fn ground(&self, sources: Sources, (column, row): (u16, u16), level: u8) -> Corner {
        let inside = |line: u16| line.clamp(1, QUADS + 1) - 1;
        let hangs = column == 0 || row == 0 || column == QUADS + 2 || row == QUADS + 2;
        let at = self.place(inside(column), inside(row));
        let place = self.corner + at;
        let height = |away: Vec2| sources.strata.landforms.at(place + away).height;
        let reach = self.step * 0.5;
        let slope = Vec2::new(
            height(Vec2::X * reach) - height(Vec2::NEG_X * reach),
            height(Vec2::Y * reach) - height(Vec2::NEG_Y * reach),
        ) / (2.0 * reach);
        let mut spot = sources.strata.column(place);
        // Fine cliffs average out over a coarse square, so the slope there counts for more.
        spot.steepness = slope.length() * (1.0 + 0.12 * f32::from(level));
        let tone = tone(sources.look, sources.strata.top(&spot), spot.form.moisture);
        let wood = if level > 1 { sources.scatter.grove(place) * tone.grass * 0.55 } else { 0.0 };
        let drop = if hangs { self.step * 0.4 + 1.5 } else { 0.06 };
        Corner {
            at: Vec3::new(at.x, spot.form.height - drop, at.y),
            normal: Vec3::new(-slope.x, 1.0, -slope.y).normalize(),
            uv: Vec2::new(tone.grass, tone.rock),
            colour: tone.colour.lerp(paint(sources.look.choose(0x0033_4A2C, 0x0040_7A44)), wood),
        }
    }

    fn join(&self, shape: &mut Shape, quads: u16, wanted: impl Fn([u32; 4]) -> bool) {
        debug_assert!(self.step > 0.0, "a square has a size");
        let line = u32::from(quads) + 1;
        // The last corner of a row begins no square.
        let firsts = (0..line * u32::from(quads)).filter(|first| (first + 1) % line != 0);
        for first in firsts {
            let corners = [first, first + line, first + line + 1, first + 1];
            if wanted(corners) {
                shape.quad(corners);
            }
        }
    }
}
