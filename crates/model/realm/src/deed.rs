/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.389751
+ Revised: 	2026/12/28 02:18:29.258027
*/

//! Deeds: digging, filling, levelling, tilling, sowing, watering, harvesting and gathering.

use crate::belongings::Belongings;
use crate::chests::Chests;
use crate::clock::Clock;
use crate::finds::Find;
use crate::goods::Good;
use crate::laid::Laid;
use crate::loose::Loose;
use crate::taken::Taken;
use crate::wilds::columns_at;
use glam::{IVec2, Vec2, Vec3};
use siltir_building::{Builds, Piece, Place};
use siltir_farming::{Crop, Field, Plot, PlotPos, Seed, Weather};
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
    /// Picks up the small thing on a square metre.
    Gather(IVec2),
    /// Strikes the tree or rock of a square.
    Strike(IVec2, Edge),
    /// Puts something found back on the ground.
    Lay(Vec3, Find),
    /// Builds a piece, turned some quarters to the left.
    Build(Place, Piece, u8),
    /// Takes down the piece that has its foot in a place.
    TakeDown(Place),
    /// Opens or closes the door that has its foot in a place.
    Swing(Place),
    /// Puts up to an amount of something into the chest that has its foot in a place.
    Store(Place, Good, u32),
    /// Takes up to an amount of something out of it.
    Withdraw(Place, Good, u32),
    /// Throws up to an amount of something from a point, with a speed.
    Throw(Good, u32, (Vec3, Vec3)),
    /// Picks up everything loose around someone's feet.
    Collect(Vec3),
}

impl Deed {
    /// The point around which it may take the ground from under something.
    fn stirs(self) -> Option<Vec3> {
        match self {
            Self::Dig(aim) | Self::Fill(aim, _) | Self::Level(aim, _) => Some(aim),
            Self::Build(place, ..) | Self::TakeDown(place) | Self::Swing(place) => {
                Some(place.foot())
            }
            _ => None,
        }
    }
}

/// What a blow is struck with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Axe,
    Other,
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
    Harvested {
        crop: Crop,
        amount: u32,
        crossed: bool,
    },
    /// There is not a whole earth of that kind in the bag.
    NoEarth,
    NoSeeds(Crop),
    /// The ground is too steep, too hard or too sandy for a field.
    PoorSoil,
    NotTilled,
    NotRipe,
    Gathered {
        find: Find,
        amount: u32,
    },
    /// A tree or rock was struck and still stands.
    Struck,
    /// A rock broke into whole earths of stone.
    Broken {
        stones: u32,
    },
    /// A tree only falls to an axe.
    NeedsAxe,
    /// Something found was put down.
    Laid,
    /// It only lives on turf.
    NeedsTurf,
    NoneLeft(Find),
    Built,
    TakenDown,
    /// Something is in the way of a piece.
    NoRoom,
    /// Something went into or came out of a chest.
    Stored,
    ChestFull,
    /// Something loose was picked up.
    Collected {
        good: Good,
        amount: u32,
    },
    /// A piece needs this much of something, and there is less.
    Missing {
        good: Good,
        amount: u32,
    },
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
    /// The columns of chunks where something wild is gone.
    pub grown: HashSet<IVec2>,
    /// Where something was built, taken down, opened or closed.
    pub built: Option<Place>,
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
    pub taken: Taken,
    pub laid: Laid,
    pub builds: Builds,
    pub chests: Chests,
    pub loose: Loose,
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
            taken: Taken::default(),
            laid: Laid::default(),
            builds: Builds::default(),
            chests: Chests::default(),
            loose: Loose::default(),
            clock: Clock::default(),
            chance: Chance::new(seed.stream(90)),
        }
    }

    /// Lets time pass for the day, the fields and what grows wild.
    pub fn pass(&mut self, seconds: f32) {
        self.clock.pass(seconds);
        self.tend(seconds);
    }

    /// Lets only plants grow. It looks at every plot, so once a second is often enough. The answer
    /// is the columns of chunks where something wild is back.
    pub fn tend(&mut self, seconds: f32) -> HashSet<IVec2> {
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
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "136 years")]
        let back = self.taken.grow_back(self.clock.seconds() as u32);
        let middle = |spot: IVec2| Vec3::new(spot.x as f32 + 0.5, 0.0, spot.y as f32 + 0.5);
        back.into_iter().flat_map(|spot| columns_at(middle(spot))).collect()
    }

    /// Does a deed, taking from and giving to the player's belongings.
    pub fn perform(&mut self, deed: Deed, own: &mut Belongings) -> Outcome {
        let outcome = self.carry_out(deed, own);
        if let Some(about) = deed.stirs() {
            self.loose.stir(about);
        }
        outcome
    }

    fn carry_out(&mut self, deed: Deed, own: &mut Belongings) -> Outcome {
        match deed {
            Deed::Dig(aim) => {
                self.groundwork(aim, own, |land, own| (land.dig(aim, &mut own.bag), News::Dug))
            }
            Deed::Fill(aim, ground) => self.fill(aim, ground, own),
            Deed::Level(aim, height) => self.groundwork(aim, own, |land, own| {
                (land.level(aim, height, &mut own.bag), News::Levelled)
            }),
            Deed::Till(aim) => self.till(aim, own),
            Deed::Sow(aim, crop) => self.sow(aim, crop, own),
            Deed::Water(aim) if self.field.water(PlotPos::at(aim)) => Outcome::field(News::Watered),
            Deed::Water(_) => Outcome::tell(News::NotTilled),
            Deed::Harvest(aim) => self.harvest(aim, own),
            Deed::Gather(spot) => self.gather(spot, own),
            Deed::Strike(spot, edge) => self.strike(spot, edge, own),
            Deed::Lay(aim, find) => self.lay(aim, find, own),
            Deed::Build(place, piece, turn) => self.build(place, (piece, turn), own),
            Deed::TakeDown(place) => self.take_down(place, own),
            Deed::Swing(place) => self.swing(place),
            Deed::Store(place, good, amount) => self.store(place, (good, amount), own),
            Deed::Withdraw(place, good, amount) => self.withdraw(place, (good, amount), own),
            Deed::Throw(good, amount, path) => self.throw((good, amount), path, own),
            Deed::Collect(feet) => self.collect(feet, own),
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
        self.groundwork(aim, own, |land, own| (land.fill(aim, ground, &mut own.bag), News::Filled))
    }

    /// Changes the ground, and then whatever stood on it.
    fn groundwork(
        &mut self,
        aim: Vec3,
        own: &mut Belongings,
        work: impl FnOnce(&mut Land, &mut Belongings) -> (HashSet<ChunkPos>, News),
    ) -> Outcome {
        let rooted = self.rooted_at(aim);
        let (redraw, news) = work(&mut self.land, own);
        if redraw.is_empty() {
            return Outcome::default();
        }
        let land = &self.land;
        let before = self.field.plots().count();
        // What was sown there comes back as the seed it grew from.
        for lost in self.field.keep_where(|pos, plot| is_still_there(land, &redraw, pos, plot)) {
            own.pouch.add(Seed { crop: lost.crop, heritage: lost.heritage });
        }
        let field_changed = self.field.plots().count() != before;
        let grown = self.save_uprooted(rooted, own);
        Outcome { news: Some(news), redraw, field_changed, grown, built: None }
    }

    fn till(&mut self, aim: Vec3, own: &mut Belongings) -> Outcome {
        let pos = PlotPos::at(aim);
        let Some(height) = self.soil_height(pos, aim.y) else {
            return Outcome::tell(News::PoorSoil);
        };
        // Turning the soil frees whatever grew there, and the farmer keeps it.
        let grown = self.gather(IVec2::new(pos.x, pos.z), own).grown;
        if !self.field.till(pos, height) {
            return Outcome { grown, ..Outcome::default() };
        }
        Outcome { grown, ..Outcome::field(News::Tilled) }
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
