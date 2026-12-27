//! Deeds: digging, filling, levelling, tilling, sowing, watering and harvesting.

use crate::belongings::Belongings;
use crate::clock::Clock;
use glam::{Vec2, Vec3};
use siltir_farming::{Crop, Field, Plot, PlotPos, Weather};
use siltir_heredity::Chance;
use siltir_world::{ChunkPos, Ground, Land, WATER_LEVEL, Warmth, WorldSeed};
use std::collections::HashSet;

/// How far a river keeps the soil beside it moist, in metres.
const SEEPS: f32 = 4.0;
/// How far the ground may sink or rise before a plot on it is lost, in metres.
const SETTLING: f32 = 0.35;

/// Something a player does to the world, at the point they aim at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    Dig(Vec3),
    Fill(Vec3, Ground),
    /// Brings the ground closer to a height.
    Level(Vec3, f32),
    Till(Vec3),
    Sow(Vec3, Crop),
    Water(Vec3),
    Harvest(Vec3),
}

/// What there is to tell the player about a deed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Dug,
    Filled,
    Levelled,
    Tilled,
    Sown(Crop),
    Watered,
    Harvested { crop: Crop, amount: u32, crossed: bool },
    /// There is not a whole earth of that kind in the bag.
    NoEarth,
    NoSeeds(Crop),
    /// The ground is too steep, too hard or too sandy for a field.
    PoorSoil,
    NotTilled,
    NotRipe,
}

/// What a deed did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// What to tell, if there is anything.
    pub news: Option<News>,
    /// The pieces of land to draw again.
    pub redraw: HashSet<ChunkPos>,
    /// Whether the fields look different.
    pub field_changed: bool,
}

impl Outcome {
    fn tell(news: News) -> Self {
        Self { news: Some(news), ..Self::default() }
    }

    fn field(news: News) -> Self {
        Self { field_changed: true, ..Self::tell(news) }
    }
}

/// One world, with everything in it.
#[derive(Clone, Debug)]
pub struct Realm {
    pub land: Land,
    pub field: Field,
    pub clock: Clock,
    pub chance: Chance,
}

impl Realm {
    /// A new world.
    #[must_use]
    pub fn new(seed: WorldSeed) -> Self {
        Self {
            land: Land::new(seed),
            field: Field::default(),
            clock: Clock::default(),
            chance: Chance::new(seed.stream(90)),
        }
    }

    /// Lets time pass for the day and the fields.
    pub fn pass(&mut self, seconds: f32) {
        self.clock.pass(seconds);
        self.tend(seconds);
    }

    /// Lets the fields alone grow. It looks at every plot, so once a second is often enough.
    pub fn tend(&mut self, seconds: f32) {
        let (strata, warmth) = (self.land.strata(), Warmth::new(self.land.seed()));
        let hour = self.clock.part_of_day();
        self.field.grow(seconds, |pos, plot| {
            let middle = pos.centre(plot.height);
            let place = Vec2::new(middle.x, middle.z);
            let near_water = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                .iter()
                .any(|way| strata.landforms.at(place + *way * SEEPS).height < WATER_LEVEL);
            Weather { degrees: warmth.at(&strata, middle, hour), near_water }
        });
    }

    /// Does a deed, taking from and giving to the player's belongings.
    pub fn perform(&mut self, deed: Deed, own: &mut Belongings) -> Outcome {
        match deed {
            Deed::Dig(aim) => {
                let redraw = self.land.dig(aim, &mut own.bag);
                self.after_groundwork(redraw, News::Dug)
            }
            Deed::Fill(aim, ground) => self.fill(aim, ground, own),
            Deed::Level(aim, height) => {
                let redraw = self.land.level(aim, height, &mut own.bag);
                self.after_groundwork(redraw, News::Levelled)
            }
            Deed::Till(aim) => self.till(aim),
            Deed::Sow(aim, crop) => self.sow(aim, crop, own),
            Deed::Water(aim) if self.field.water(PlotPos::at(aim)) => Outcome::field(News::Watered),
            Deed::Water(_) => Outcome::tell(News::NotTilled),
            Deed::Harvest(aim) => self.harvest(aim, own),
        }
    }

    /// How warm it is at a point right now, in degrees Celsius.
    #[must_use]
    pub fn degrees(&self, point: Vec3) -> f32 {
        let warmth = Warmth::new(self.land.seed());
        warmth.at(&self.land.strata(), point, self.clock.part_of_day())
    }

    fn fill(&mut self, aim: Vec3, ground: Ground, own: &mut Belongings) -> Outcome {
        if own.bag.earths(ground) == 0 {
            return Outcome::tell(News::NoEarth);
        }
        let redraw = self.land.fill(aim, ground, &mut own.bag);
        self.after_groundwork(redraw, News::Filled)
    }

    fn after_groundwork(&mut self, redraw: HashSet<ChunkPos>, news: News) -> Outcome {
        if redraw.is_empty() {
            return Outcome::default();
        }
        let land = &self.land;
        let before = self.field.plots().count();
        self.field.keep_where(|pos, plot| is_still_there(land, &redraw, pos, plot));
        let field_changed = self.field.plots().count() != before;
        Outcome { news: Some(news), redraw, field_changed }
    }

    fn till(&mut self, aim: Vec3) -> Outcome {
        let pos = PlotPos::at(aim);
        let Some(height) = self.soil_height(pos, aim.y) else {
            return Outcome::tell(News::PoorSoil);
        };
        if self.field.till(pos, height) { Outcome::field(News::Tilled) } else { Outcome::default() }
    }

    /// The height of a plot, if its ground is fertile, dry and gentle enough.
    fn soil_height(&self, pos: PlotPos, near: f32) -> Option<f32> {
        let middle = pos.centre(near + 1.2);
        let height = self.land.floor_below(middle, 3.0)?;
        let corner = |x: f32, z: f32| self.land.floor_below(middle + Vec3::new(x, 0.0, z), 3.0);
        let gentle = [(-0.45, -0.45), (0.45, -0.45), (-0.45, 0.45), (0.45, 0.45)]
            .iter()
            .all(|(x, z)| corner(*x, *z).is_some_and(|there| (there - height).abs() < 0.4));
        let below = Vec3::new(middle.x, height - 0.25, middle.z);
        let fertile = self.land.cell(siltir_world::CellPos::at(below)).ground.is_fertile();
        (gentle && fertile && height > WATER_LEVEL + 0.1).then_some(height)
    }

    fn sow(&mut self, aim: Vec3, crop: Crop, own: &mut Belongings) -> Outcome {
        let pos = PlotPos::at(aim);
        match self.field.plot(pos) {
            None => return Outcome::tell(News::NotTilled),
            Some(plot) if plot.plant.is_some() => return Outcome::default(),
            Some(_) => {}
        }
        let Some(seed) = own.pouch.take_best(crop) else {
            return Outcome::tell(News::NoSeeds(crop));
        };
        match self.field.sow(pos, seed) {
            Ok(()) => Outcome::field(News::Sown(crop)),
            Err(seed) => {
                own.pouch.add(seed);
                Outcome::default()
            }
        }
    }

    fn harvest(&mut self, aim: Vec3, own: &mut Belongings) -> Outcome {
        let pos = PlotPos::at(aim);
        let growing = self.field.plot(pos).is_some_and(|plot| plot.plant.is_some());
        let Some(harvest) = self.field.harvest(pos, &mut self.chance) else {
            return if growing { Outcome::tell(News::NotRipe) } else { Outcome::default() };
        };
        harvest.seeds.into_iter().for_each(|seed| own.pouch.add(seed));
        *own.crops.entry(harvest.crop).or_default() += harvest.amount;
        let (crop, amount, crossed) = (harvest.crop, harvest.amount, harvest.crossed);
        Outcome::field(News::Harvested { crop, amount, crossed })
    }
}

/// Whether the ground under a plot is about where it was when it was tilled.
fn is_still_there(land: &Land, redrawn: &HashSet<ChunkPos>, pos: PlotPos, plot: &Plot) -> bool {
    let middle = pos.centre(plot.height);
    if !redrawn.contains(&ChunkPos::at(middle)) {
        return true;
    }
    let above = Vec3::Y * (SETTLING + 0.05);
    land.floor_below(middle + above, 2.0 * SETTLING)
        .is_some_and(|height| (height - plot.height).abs() < SETTLING)
        && land.density(middle + above) < 0.5
}
