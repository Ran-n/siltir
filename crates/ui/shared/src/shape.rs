/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.989034
+ Revised: 	2026/12/28 19:51:12.522628
*/

//! Builds meshes in code from tubes, balls and flat pieces.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{AttributeQuantization, Indices, PrimitiveTopology};
use bevy::prelude::*;

/// A colour from its web number, ready for a mesh.
#[must_use]
pub fn paint(web: u32) -> Vec3 {
    let [_, red, green, blue] = web.to_be_bytes();
    let linear = Color::srgb_u8(red, green, blue).to_linear();
    Vec3::new(linear.red, linear.green, linear.blue)
}

/// One corner of a shape.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub colour: Vec3,
}

/// What a part is made of. The numbers are known to `worked.wesl`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Stuff {
    #[default]
    Plain = 0,
    Cloth = 1,
    Straw = 2,
    Leather = 3,
    Skin = 4,
    Hair = 5,
    Wood = 6,
    Metal = 7,
    Bark = 8,
    Leafy = 9,
    Wool = 10,
    Stone = 11,
}

/// A mesh being built.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
    stuffs: Vec<u8>,
    /// Where each corner is in the pattern of its stuff, if that is not where it is on the thing.
    grains: Vec<Option<Vec3>>,
    /// What the next corners are made of.
    pub stuff: Stuff,
}

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];

/// Edges are worn, and so a little paler.
const WORN: f32 = 1.12;

/// A tube between two points, with a radius at each.
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub from: Vec3,
    pub to: Vec3,
    pub thick: f32,
    pub thin: f32,
}

impl Shape {
    /// An empty shape whose corners will be made of `stuff`.
    #[must_use]
    pub fn of(stuff: Stuff) -> Self {
        Self { stuff, ..Self::default() }
    }

    /// Adds a corner and returns its number.
    pub fn corner(&mut self, corner: Corner) -> u32 {
        self.positions.push(corner.at.to_array());
        self.normals.push(corner.normal.to_array());
        self.stuffs.push(self.stuff as u8);
        self.grains.push(None);
        self.uvs.push(corner.uv.to_array());
        self.colours.push(corner.colour.extend(1.0).to_array());
        u32::try_from(self.positions.len() - 1).unwrap_or(u32::MAX)
    }

    /// Joins three corners, given counter-clockwise.
    pub fn triangle(&mut self, corners: [u32; 3]) {
        self.indices.extend(corners);
    }

    /// Joins four corners, given counter-clockwise.
    pub fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    /// Adds a flat piece with four corners, given in order around it, that faces away from `inside`.
    pub fn facet(&mut self, ring: [Vec3; 4], inside: Vec3, colour: Vec3) {
        let [a, b, c, d] = ring;
        let normal = (c - a).cross(d - b).normalize_or(Vec3::Y);
        let outward = normal.dot((a + b + c + d) / 4.0 - inside) >= 0.0;
        let normal = if outward { normal } else { -normal };
        let ring = if outward { ring } else { [d, c, b, a] };
        let ring = ring.map(|at| self.corner(Corner { at, normal, uv: Vec2::ZERO, colour }));
        self.quad(ring);
    }

    /// Adds a box with its edges cut off, given by its middle and half its size.
    pub fn brick(&mut self, space: (Vec3, Vec3), bevel: f32, colour: Vec3) {
        for index in 0..3 {
            self.brick_side(space, (index, -1.0), (bevel, colour));
            self.brick_side(space, (index, 1.0), (bevel, colour));
        }
        let (middle, half) = space;
        let inner = half - Vec3::splat(bevel);
        for corner in 0_u8..8 {
            let sign = |bit: u8| if (corner >> bit) & 1 == 1 { 1.0 } else { -1.0 };
            let signs = Vec3::new(sign(0), sign(1), sign(2));
            let [x, y, z] = AXES.map(|axis| middle + (inner + axis * bevel) * signs);
            self.facet([x, y, z, z], middle, colour * WORN);
        }
    }

    /// One side of a box, across an axis, and the two edges that lead from it to the next axis.
    fn brick_side(
        &mut self,
        (middle, half): (Vec3, Vec3),
        (index, side): (usize, f32),
        (bevel, colour): (f32, Vec3),
    ) {
        let inner = half - Vec3::splat(bevel);
        let [out, one, two] = [0, 1, 2].map(|step| AXES[(index + step) % 3]);
        let reach = |axis: Vec3, size: Vec3| axis * size.dot(axis);
        let face = middle + reach(out, half) * side;
        let (across, along) = (reach(one, inner), reach(two, inner));
        let ring = [-across - along, across - along, across + along, along - across];
        self.facet(ring.map(|at| face + at), middle, colour);
        for other in [-1.0, 1.0] {
            let near = face + across * other;
            let far = middle + reach(out, inner) * side + reach(one, half) * other;
            let ring = [near - along, near + along, far + along, far - along];
            self.facet(ring, middle, colour * WORN);
        }
    }

    /// Makes the pattern of every corner so far depend on where it is now, moved by `aside`, so that
    /// wood keeps its grain when it is turned and no two boards look the same.
    pub fn fix_grain(&mut self, aside: Vec3) {
        for (grain, at) in self.grains.iter_mut().zip(&self.positions) {
            *grain = Some(Vec3::from_array(*at) + aside);
        }
    }

    /// Whether nothing was added yet.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// How many triangles there are.
    #[must_use]
    pub const fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    /// Adds a round tube without ends.
    pub fn limb(&mut self, limb: Limb, sides: u16, colour: Vec3) {
        let along = (limb.to - limb.from).normalize_or(Vec3::Y);
        let side = along.any_orthonormal_vector();
        let other = along.cross(side);
        let ring = |step: u16| {
            let turn = f32::from(step) / f32::from(sides) * std::f32::consts::TAU;
            side * turn.cos() + other * turn.sin()
        };
        let mut last: Option<[u32; 2]> = None;
        for step in 0..=sides {
            let normal = ring(step);
            let mut end = |centre: Vec3, radius: f32| {
                let at = centre + normal * radius;
                self.corner(Corner { at, normal, uv: Vec2::ZERO, colour })
            };
            let edge = [end(limb.from, limb.thick), end(limb.to, limb.thin)];
            if let Some([below, above]) = last {
                self.quad([below, edge[0], edge[1], above]);
            }
            last = Some(edge);
        }
    }

    /// Adds one unbroken tube along some points. `radius` gives its thickness for the part of the
    /// way along, from 0 to 1, and the turn around it.
    pub fn stem(&mut self, points: &[Vec3], look: (u16, Vec3), radius: impl Fn(f32, f32) -> f32) {
        let (sides, colour) = look;
        let last = points.len().saturating_sub(1).max(1);
        let first = u32::try_from(self.positions.len()).unwrap_or(0);
        let start = points.get(1).map_or(Vec3::Y, |next| *next - points[0]).normalize_or(Vec3::Y);
        let mut side = start.any_orthonormal_vector();
        for (index, at) in points.iter().enumerate() {
            let along = points[(index + 1).min(last)] - points[index.saturating_sub(1)];
            let along = along.normalize_or(Vec3::Y);
            // The ring is carried along the tube, so that it never twists.
            side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
            let other = along.cross(side);
            for step in 0..=sides {
                let turn = f32::from(step) / f32::from(sides) * std::f32::consts::TAU;
                let normal = side * turn.cos() + other * turn.sin();
                let reach = radius(index as f32 / last as f32, turn);
                self.corner(Corner { at: *at + normal * reach, normal, uv: Vec2::ZERO, colour });
            }
        }
        let row = u32::from(sides) + 1;
        for ring in 0..u32::try_from(points.len()).unwrap_or(1).saturating_sub(1) {
            for step in 0..u32::from(sides) {
                let here = first + ring * row + step;
                self.quad([here, here + 1, here + row + 1, here + row]);
            }
        }
    }

    /// Adds a ball stretched along each axis. `colour` gets the direction from the middle.
    pub fn ball(
        &mut self,
        (middle, radii): (Vec3, Vec3),
        rings: u16,
        colour: impl Fn(Vec3) -> Vec3,
    ) {
        let around = rings * 2;
        let first = u32::try_from(self.positions.len()).unwrap_or(0);
        for ring in 0..=rings {
            let tilt = f32::from(ring) / f32::from(rings) * std::f32::consts::PI;
            for step in 0..=around {
                let turn = f32::from(step) / f32::from(around) * std::f32::consts::TAU;
                let way = Vec3::new(tilt.sin() * turn.cos(), tilt.cos(), tilt.sin() * turn.sin());
                let normal = (way / radii).normalize();
                let at = middle + way * radii;
                self.corner(Corner { at, normal, uv: Vec2::ZERO, colour: colour(way) });
            }
        }
        let row = u32::from(around) + 1;
        for ring in 0..u32::from(rings) {
            for step in 0..u32::from(around) {
                let here = first + ring * row + step;
                self.quad([here, here + 1, here + row + 1, here + row]);
            }
        }
    }

    /// Adds a flat four-cornered card. `right` and `up` reach from its foot's middle.
    pub fn card(&mut self, foot: Vec3, (right, up): (Vec3, Vec3), look: (Vec3, Vec3)) {
        let (normal, colour) = look;
        let mut corner = |side: f32, height: f32| {
            let at = foot + right * side + up * height;
            let uv = Vec2::new(side.mul_add(0.5, 0.5), 1.0 - height);
            self.corner(Corner { at, normal, uv, colour })
        };
        let corners = [corner(-1.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
        self.quad(corners);
    }

    /// Moves every corner.
    pub fn bend(&mut self, change: impl Fn(Vec3) -> Vec3) {
        for position in &mut self.positions {
            *position = change(Vec3::from_array(*position)).to_array();
        }
    }

    /// Gives every corner the same `uv`.
    pub fn pin(&mut self, uv: Vec2) {
        self.uvs.fill(uv.to_array());
    }

    /// Adds another shape, moved to its place.
    pub fn add(&mut self, other: &Self, place: &Transform) {
        let first = u32::try_from(self.positions.len()).unwrap_or(0);
        let turned = |normal: &[f32; 3]| (place.rotation * Vec3::from_array(*normal)).to_array();
        self.positions.extend(
            other
                .positions
                .iter()
                .map(|at| place.transform_point(Vec3::from_array(*at)).to_array()),
        );
        self.normals.extend(other.normals.iter().map(turned));
        self.uvs.extend(&other.uvs);
        self.stuffs.extend(&other.stuffs);
        self.grains.extend(&other.grains);
        self.colours.extend(&other.colours);
        self.indices.extend(other.indices.iter().map(|index| index + first));
    }

    /// The finished mesh with flat facets, for rocks.
    #[must_use]
    pub fn faceted(self) -> Mesh {
        self.mesh().with_duplicated_vertices().with_computed_flat_normals()
    }

    /// The finished mesh for [`crate::Worked`], which needs to know where on the thing each corner
    /// is and what it is made of.
    #[must_use]
    pub fn worked(mut self) -> Mesh {
        let grains = self.grains.iter().zip(&self.positions);
        let grains: Vec<Vec3> =
            grains.map(|(grain, at)| grain.unwrap_or(Vec3::from_array(*at))).collect();
        self.uvs = grains.iter().map(|at| [at.x, at.y]).collect();
        let depths = grains.iter().zip(&self.stuffs);
        let depths: Vec<[f32; 2]> = depths.map(|(at, stuff)| [at.z, f32::from(*stuff)]).collect();
        self.mesh().with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, depths)
    }

    /// Adds a shape turned on a wheel. The profile gives radius and height from the inside out,
    /// `colour` the tone for each part of it from 0 to 1, and `wave` moves each point, given its
    /// turn and radius.
    pub fn turned(
        &mut self,
        profile: &[Vec2],
        colour: impl Fn(f32) -> Vec3,
        wave: impl Fn(f32, f32) -> Vec3,
    ) {
        const STEPS: u16 = 72;
        let first = u32::try_from(self.positions.len()).unwrap_or(0);
        for (index, at) in profile.iter().enumerate() {
            let before = profile[index.saturating_sub(1)];
            let after = profile[(index + 1).min(profile.len() - 1)];
            let out = (after - before).perp().normalize_or(Vec2::Y);
            let part = index as f32 / (profile.len() - 1).max(1) as f32;
            let colour = colour(part);
            for step in 0..=STEPS {
                let turn = f32::from(step) / f32::from(STEPS) * std::f32::consts::TAU;
                let way = Vec3::new(turn.cos(), 0.0, turn.sin());
                let place = way * at.x + Vec3::Y * at.y + wave(turn, at.x);
                let normal = way * out.x + Vec3::Y * out.y;
                self.corner(Corner { at: place, normal, uv: Vec2::ZERO, colour });
            }
        }
        let row = u32::from(STEPS) + 1;
        for ring in 0..u32::try_from(profile.len()).unwrap_or(1) - 1 {
            for step in 0..u32::from(STEPS) {
                let here = first + ring * row + step;
                self.quad([here, here + 1, here + row + 1, here + row]);
            }
        }
    }

    /// Adds a round cord through some points.
    pub fn cord(&mut self, points: &[Vec3], thick: f32, colour: Vec3) {
        for ends in points.windows(2) {
            let limb = Limb { from: ends[0], to: ends[1], thick, thin: thick };
            self.limb(limb, 9, colour);
            self.ball((ends[1], Vec3::splat(thick)), 5, |_| colour);
        }
    }

    /// The finished mesh.
    #[must_use]
    pub fn mesh(self) -> Mesh {
        // Only the graphics card keeps it: a second copy of all the land would take gigabytes.
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
            .with_inserted_indices(Indices::U32(self.indices));
        // Half the size for what fits: millions of corners are on the screen at once.
        mesh.compress_indices();
        if let Err(error) = mesh.quantize_colors(AttributeQuantization::Float16) {
            warn!("the colours of a mesh stay large: {error}");
        }
        mesh
    }
}
