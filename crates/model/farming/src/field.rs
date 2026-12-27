/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:07.004655
+ Revised: 	2026/12/27 19:49:07.004655
*/

//! Tilled plots, and the harvest they give.

use crate::crop::{Crop, Plant, Weather};
use crate::seeds::Seed;
use glam::{IVec2, Vec3};
use serde::{Deserialize, Serialize};
use siltir_heredity::Chance;
use std::collections::BTreeMap;

/// The place of a plot, counted in metres east and south.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlotPos {
    pub x: i32,
    pub z: i32,
}

impl PlotPos {
    /// The plot under a point.
    #[must_use]
    pub fn at(point: Vec3) -> Self {
        let floor = point.floor().as_ivec3();
        Self { x: floor.x, z: floor.z }
    }

    /// The middle of the plot, at a given height.
    #[must_use]
    pub fn centre(self, height: f32) -> Vec3 {
        let middle = IVec2::new(self.x, self.z).as_vec2() + 0.5;
        Vec3::new(middle.x, height, middle.y)
    }

    fn beside(self) -> [Self; 4] {
        [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(x, z)| Self { x: self.x + x, z: self.z + z })
    }
}

/// One tilled square metre.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plot {
    /// The height of its soil.
    pub height: f32,
    /// Seconds until it dries out.
    pub moisture: f32,
    pub plant: Option<Plant>,
}

/// What a harvested plant gave.
#[derive(Clone, Debug, PartialEq)]
pub struct Harvest {
    pub crop: Crop,
    pub amount: u32,
    pub seeds: Vec<Seed>,
    /// Whether the seeds have a second parent, from the plot beside it.
    pub crossed: bool,
}

/// Seconds that one watering lasts.
pub const WATERING: f32 = 300.0;

/// Every tilled plot of a world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Field {
    plots: BTreeMap<PlotPos, Plot>,
}

impl Field {
    /// The plot at a place, if it is tilled.
    #[must_use]
    pub fn plot(&self, pos: PlotPos) -> Option<&Plot> {
        self.plots.get(&pos)
    }

    /// Every plot.
    pub fn plots(&self) -> impl Iterator<Item = (PlotPos, &Plot)> {
        self.plots.iter().map(|(pos, plot)| (*pos, plot))
    }

    /// Puts back a saved plot.
    pub fn restore(&mut self, pos: PlotPos, plot: Plot) {
        self.plots.insert(pos, plot);
    }

    /// Turns the ground at a place into a plot. Returns whether it was not one already.
    pub fn till(&mut self, pos: PlotPos, height: f32) -> bool {
        if self.plots.contains_key(&pos) {
            return false;
        }
        self.plots.insert(pos, Plot { height, moisture: 0.0, plant: None });
        true
    }

    /// Sows a seed. Gives it back when there is no empty plot at the place.
    ///
    /// # Errors
    /// The seed itself, untouched.
    pub fn sow(&mut self, pos: PlotPos, seed: Seed) -> Result<(), Seed> {
        match self.plots.get_mut(&pos) {
            Some(plot) if plot.plant.is_none() => {
                plot.plant = Some(Plant::sown(seed.crop, seed.heritage));
                Ok(())
            }
            _ => Err(seed),
        }
    }

    /// Waters a plot. Returns whether there was one.
    pub fn water(&mut self, pos: PlotPos) -> bool {
        self.plots.get_mut(&pos).map(|plot| plot.moisture = WATERING).is_some()
    }

    /// Lets time pass over every plot, in the weather there is on each.
    pub fn grow(&mut self, seconds: f32, weather: impl Fn(PlotPos, &Plot) -> Weather) {
        for (pos, plot) in &mut self.plots {
            let weather = weather(*pos, plot);
            let near_water = plot.moisture > 0.0 || weather.near_water;
            plot.moisture = (plot.moisture - seconds).max(0.0);
            if let Some(plant) = &mut plot.plant {
                plant.grow(seconds, Weather { near_water, ..weather });
            }
        }
    }

    /// Harvests the ripe plant at a place, with seeds that may be crossed with a ripe neighbour.
    pub fn harvest(&mut self, pos: PlotPos, chance: &mut Chance) -> Option<Harvest> {
        let plant = self.plots.get(&pos)?.plant.filter(Plant::is_ripe)?;
        let partners = self.partners(pos, plant.crop);
        let mut seeds = Vec::new();
        for _ in 0..2 + chance.below(2) {
            let pick = usize::try_from(chance.below(partners.len() as u64)).unwrap_or(0);
            let partner = partners.get(pick).unwrap_or(&plant);
            let heritage = plant.heritage.child(&partner.heritage, chance);
            seeds.push(Seed { crop: plant.crop, heritage });
        }
        if let Some(plot) = self.plots.get_mut(&pos) {
            plot.plant = None;
        }
        let crossed = !partners.is_empty();
        Some(Harvest { crop: plant.crop, amount: plant.yields(), seeds, crossed })
    }

    fn partners(&self, pos: PlotPos, crop: Crop) -> Vec<Plant> {
        pos.beside()
            .iter()
            .filter_map(|beside| self.plots.get(beside)?.plant)
            .filter(|plant| plant.crop == crop && plant.is_ripe())
            .collect()
    }

    /// Removes the plots whose ground was dug away or buried. Returns what stood on them.
    pub fn keep_where(&mut self, still_there: impl Fn(PlotPos, &Plot) -> bool) -> Vec<Plant> {
        let gone: Vec<PlotPos> = self
            .plots
            .iter()
            .filter(|(pos, plot)| !still_there(**pos, plot))
            .map(|(pos, _)| *pos)
            .collect();
        gone.iter().filter_map(|pos| self.plots.remove(pos)?.plant).collect()
    }
}
