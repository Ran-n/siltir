/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.420814
+ Revised: 	2026/12/27 19:49:23.420814
*/

//! Draws small pictures in code: leaves, icons and flags.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// A picture with room for see-through parts. Places on it run from 0 to 1, from the top left.
#[derive(Clone, Debug)]
pub struct Canvas {
    width: u16,
    height: u16,
    dots: Vec<Vec4>,
}

impl Canvas {
    /// An empty picture, measured in dots.
    #[must_use]
    pub fn new(width: u16, height: u16) -> Self {
        Self { width, height, dots: vec![Vec4::ZERO; usize::from(width) * usize::from(height)] }
    }

    /// Paints wherever `distance` is below zero, with a soft edge one dot wide. Distances are in
    /// widths of the picture.
    pub fn fill(&mut self, colour: Color, distance: impl Fn(Vec2) -> f32) {
        let ink = colour.to_srgba();
        let ink = Vec4::new(ink.red, ink.green, ink.blue, ink.alpha);
        let scale = f32::from(self.width);
        let wide = self.width;
        let places = (0..self.height).flat_map(|row| (0..wide).map(move |column| (column, row)));
        for ((column, row), dot) in places.zip(&mut self.dots) {
            let at = Vec2::new(f32::from(column) + 0.5, f32::from(row) + 0.5) / scale;
            let cover = (0.5 - distance(at) * scale).clamp(0.0, 1.0) * ink.w;
            if cover > 0.0 {
                *dot = over(*dot, ink.truncate(), cover);
            }
        }
    }

    /// Paints a thick line with round ends.
    pub fn line(&mut self, colour: Color, ends: [Vec2; 2], thick: f32) {
        self.fill(colour, |at| from_line(at, ends) - thick / 2.0);
    }

    /// Paints an ellipse, turned by some radians.
    pub fn ellipse(&mut self, colour: Color, (middle, radii): (Vec2, Vec2), turn: f32) {
        self.fill(colour, |at| {
            let inside = Vec2::from_angle(-turn).rotate(at - middle) / radii;
            (inside.length() - 1.0) * radii.min_element()
        });
    }

    /// Paints a shape with straight sides and no dents, given clockwise.
    pub fn polygon(&mut self, colour: Color, corners: &[Vec2]) {
        self.fill(colour, |at| {
            let next = corners.iter().cycle().skip(1);
            corners
                .iter()
                .zip(next)
                .map(|(a, b)| -(*b - *a).normalize_or_zero().perp_dot(at - *a))
                .fold(f32::MIN, f32::max)
        });
    }

    /// The picture as it is, for the screen.
    #[must_use]
    pub fn picture(&self) -> Image {
        self.image(1, self.bytes())
    }

    /// The picture for use on far things too: with smaller copies of itself that keep as much of
    /// it filled as the large one, so that trees do not thin out with distance.
    #[must_use]
    pub fn foliage(mut self) -> Image {
        self.bleed();
        let cover = self.cover(1.0);
        let (mut bytes, mut levels, mut small) = (self.bytes(), 1, self);
        while small.width > 1 && small.height > 1 {
            small = small.halved();
            let boost = (0..24).map(|step| 1.0 + f32::from(step as u8) * 0.12);
            let boost = boost.into_iter().find(|boost| small.cover(*boost) >= cover).unwrap_or(3.8);
            let mut copy = small.clone();
            copy.dots.iter_mut().for_each(|dot| dot.w = (dot.w * boost).min(1.0));
            bytes.extend(copy.bytes());
            levels += 1;
        }
        let base = u32::from(small.width) << (levels - 1);
        let mut image = small.image(levels, bytes);
        image.texture_descriptor.size =
            Extent3d { width: base, height: base, depth_or_array_layers: 1 };
        image
    }

    fn cover(&self, boost: f32) -> f32 {
        let filled = self.dots.iter().filter(|dot| dot.w * boost > 0.5).count();
        filled as f32 / self.dots.len() as f32
    }

    /// Gives empty dots the average colour, so that no dark rim shows where they are blended.
    fn bleed(&mut self) {
        let (sum, weight) = self.dots.iter().fold((Vec3::ZERO, 0.0), |(sum, weight), dot| {
            (sum + dot.truncate() * dot.w, weight + dot.w)
        });
        let average = sum / weight.max(1.0);
        for dot in self.dots.iter_mut().filter(|dot| dot.w < 0.01) {
            *dot = average.extend(0.0);
        }
    }

    fn halved(&self) -> Self {
        let mut half = Self::new(self.width / 2, self.height / 2);
        let wide = usize::from(self.width);
        for (index, dot) in half.dots.iter_mut().enumerate() {
            let (column, row) = (index % (wide / 2) * 2, index / (wide / 2) * 2);
            let first = row * wide + column;
            *dot = [first, first + 1, first + wide, first + wide + 1]
                .iter()
                .map(|index| self.dots[*index])
                .sum::<Vec4>()
                / 4.0;
        }
        half
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "kept to 0-255")]
    fn bytes(&self) -> Vec<u8> {
        let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
        self.dots.iter().flat_map(|dot| dot.to_array().map(byte)).collect()
    }

    fn image(&self, levels: u32, bytes: Vec<u8>) -> Image {
        let size = Extent3d {
            width: u32::from(self.width),
            height: u32::from(self.height),
            depth_or_array_layers: 1,
        };
        let mut image = Image::new_uninit(
            size,
            TextureDimension::D2,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.data = Some(bytes);
        image.texture_descriptor.mip_level_count = levels;
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::ClampToEdge,
            address_mode_v: ImageAddressMode::ClampToEdge,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            ..ImageSamplerDescriptor::default()
        });
        image
    }
}

/// How far a point is from a line between two others.
#[must_use]
pub fn from_line(at: Vec2, [from, to]: [Vec2; 2]) -> f32 {
    let way = to - from;
    let along = ((at - from).dot(way) / way.length_squared().max(1e-9)).clamp(0.0, 1.0);
    at.distance(from + way * along)
}

fn over(below: Vec4, ink: Vec3, cover: f32) -> Vec4 {
    let alpha = cover + below.w * (1.0 - cover);
    let colour = (ink * cover + below.truncate() * below.w * (1.0 - cover)) / alpha.max(1e-6);
    colour.extend(alpha)
}
