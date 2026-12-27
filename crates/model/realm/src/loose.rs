/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 23:39:57.597820
+ Revised: 	2026/12/28 00:20:44.310401
*/

//! Things that lie loose: thrown away, let out of a hopper, on their way somewhere.
//!
//! They move in even steps of their own, whatever the speed of the screen, so that a build that
//! works once works always. Nothing here is by chance.

use crate::belongings::Belongings;
use crate::deed::{News, Outcome, Realm};
use crate::finds::Find;
use crate::goods::Good;
use crate::standing::{Standing, square_of};
use glam::{IVec2, IVec3, Vec2, Vec3};
use siltir_player::Solid;
use siltir_world::WATER_LEVEL;
use siltir_world::scatter::Thing;
use std::collections::{BTreeMap, HashMap};

/// Seconds in one step.
pub const STEP: f32 = 0.05;
/// How far from a player things still move and hoppers still work, in metres.
pub const AWAKE: f32 = 96.0;
/// How close a player has to come to pick things up, in metres.
const REACH: f32 = 1.3;
/// Half the size of a loose thing, in metres.
pub const RADIUS: f32 = 0.12;
/// Seconds before a player can pick up what a player threw.
const FRESH: f32 = 1.5;
/// The most piles there can be in one world. After that the oldest one goes.
const MOST: usize = 1000;
/// Steps between two looks for alike things that lie together.
const JOINS_EVERY: u32 = 10;

const GRAVITY: f32 = 14.0;
const FASTEST: f32 = 12.0;
/// How well things hold on to what they lie on. Slopes steeper than this, about 19 degrees, make
/// them roll.
const GRIP: f32 = 0.35;
/// How much of the speed is lost to the air in a second, and to the water.
const AIR: f32 = 0.6;
const WATER: f32 = 2.5;
/// Slower than this, in metres a second, something counts as lying still.
const STILL: f32 = 0.06;
/// Steps without moving before something is left in peace.
const PEACE: u8 = 8;

/// Some of one kind of thing, lying or moving together.
#[derive(Clone, Debug)]
pub struct Pile {
    pub good: Good,
    /// What it is. Only ever one kind, and seeds stay the ones they were.
    inside: Belongings,
    /// The middle of it, now and a step ago.
    pub at: Vec3,
    pub before: Vec3,
    speed: Vec3,
    /// Seconds until a player can pick it up.
    fresh: f32,
    /// Steps it has not moved.
    still: u8,
    /// The trees and rocks around it, and the square they were looked up for.
    around: Option<(IVec2, Vec<Thing>)>,
}

impl Pile {
    /// How much there is of it. Earth is counted in units.
    #[must_use]
    pub fn amount(&self) -> u32 {
        self.inside.amount(self.good)
    }

    /// What it is made of.
    #[must_use]
    pub const fn inside(&self) -> &Belongings {
        &self.inside
    }

    /// Whether it lies where it is until something changes.
    #[must_use]
    pub const fn rests(&self) -> bool {
        self.still >= PEACE
    }

    fn step(&mut self, solid: &Standing, current: Vec2) {
        self.before = self.at;
        self.fresh = (self.fresh - STEP).max(0.0);
        let wet = solid.is_water(self.at - Vec3::Y * RADIUS);
        // Short moves, so that nothing passes through a thin wall.
        let parts = (self.speed.length() * STEP / (RADIUS * 0.7)).ceil().clamp(1.0, 8.0);
        let seconds = STEP / parts;
        let mut done = 0.0;
        while done < parts {
            if wet && self.good.floats() {
                self.drift(current, seconds);
            } else if wet {
                self.fall((GRAVITY * 0.35, WATER), seconds);
            } else {
                self.fall((GRAVITY, AIR), seconds);
            }
            self.at += self.speed * seconds;
            self.settle(solid, seconds);
            done += 1.0;
        }
        let moved = self.at.distance_squared(self.before) > (STILL * STEP).powi(2);
        self.still = if moved { 0 } else { self.still.saturating_add(1) };
    }

    fn fall(&mut self, (pull, loss): (f32, f32), seconds: f32) {
        self.speed.y -= pull * seconds;
        self.speed *= 1.0 - loss * seconds;
        self.speed = self.speed.clamp_length_max(FASTEST);
    }

    /// Goes with the water, with its upper half dry.
    fn drift(&mut self, current: Vec2, seconds: f32) {
        let up = ((WATER_LEVEL + 0.02 - self.at.y) * 5.0).clamp(-1.5, 1.5);
        let wanted = Vec3::new(current.x, up, current.y);
        self.speed += (wanted - self.speed) * (WATER * 1.6 * seconds).min(1.0);
    }

    /// Comes out of whatever it touches, and rubs against it.
    fn settle(&mut self, solid: &Standing, seconds: f32) {
        for _ in 0..3 {
            let Some(touch) = solid.touch(self.at, RADIUS) else { return };
            self.at += touch.out * touch.depth;
            let into = self.speed.dot(touch.out);
            if into >= 0.0 {
                continue;
            }
            // It bounces a little when it comes down hard.
            let bounce = if into < -2.0 { 1.25 } else { 1.0 };
            let along = self.speed - touch.out * into;
            let rub = GRIP * GRAVITY * touch.out.y.max(0.0) * seconds;
            let slower = (along.length() - rub).max(0.0);
            self.speed = along.normalize_or_zero() * slower + touch.out * into * (1.0 - bounce);
        }
    }
}

impl Good {
    /// Whether it swims on water. Whatever grew does, and whatever came out of the ground sinks.
    #[must_use]
    pub const fn floats(self) -> bool {
        !matches!(self, Self::Earth(_) | Self::Find(Find::Pebble))
    }
}

/// Everything loose in one world, by a number that no two ever share.
#[derive(Clone, Debug, Default)]
pub struct Loose {
    piles: BTreeMap<u64, Pile>,
    next: u64,
    /// Seconds that have passed and were not stepped yet.
    owed: f32,
    /// Steps since the world was opened.
    steps: u32,
}

impl Loose {
    /// Every pile.
    pub fn iter(&self) -> impl Iterator<Item = (u64, &Pile)> {
        self.piles.iter().map(|(number, pile)| (*number, pile))
    }

    /// How much of the next step has passed already, from 0 to 1, to show things in between.
    #[must_use]
    pub fn part_of_step(&self) -> f32 {
        (self.owed / STEP).clamp(0.0, 1.0)
    }

    /// Puts something into the world. It has to be of one kind, and nothing happens without any.
    pub fn restore(&mut self, inside: Belongings, at: Vec3) {
        self.put(inside, (at, Vec3::ZERO), 0.0);
    }

    pub(crate) fn put(&mut self, inside: Belongings, (at, speed): (Vec3, Vec3), fresh: f32) {
        let Some((good, _)) = inside.goods().next() else { return };
        let pile = Pile { good, inside, at, before: at, speed, fresh, still: 0, around: None };
        self.piles.insert(self.next, pile);
        self.next += 1;
        if self.piles.len() > MOST {
            self.piles.pop_first();
        }
    }

    /// Lets everything close to a point move again.
    pub(crate) fn stir(&mut self, about: Vec3) {
        for pile in self.piles.values_mut().filter(|pile| pile.at.distance(about) < 4.0) {
            pile.still = 0;
            pile.around = None;
        }
    }

    /// Whether a player with their feet at a point could pick something up.
    #[must_use]
    pub fn is_in_reach(&self, feet: Vec3) -> bool {
        self.piles.values().any(|pile| pile.is_in_reach(feet))
    }

    /// Hands every pile that `takes` names over to something, as far as there is room for it.
    pub(crate) fn hand_over(
        &mut self,
        to: &mut Belongings,
        room: Option<u32>,
        takes: impl Fn(&Pile) -> bool,
    ) -> Option<(Good, u32)> {
        let mut last = None;
        for pile in self.piles.values_mut().filter(|pile| takes(pile)) {
            let went = pile.inside.hand_over(to, (pile.good, u32::MAX), room);
            last = (went > 0).then_some((pile.good, went)).or(last);
        }
        if last.is_some() {
            self.piles.retain(|_, pile| pile.amount() > 0);
        }
        last
    }

    /// Joins what is alike and lies on the same metre, or swims there.
    fn join(&mut self) {
        let mut first: HashMap<(IVec3, Good), u64> = HashMap::new();
        let mut joined = Vec::new();
        for (number, pile) in self.piles.iter().filter(|(_, pile)| pile.is_calm()) {
            let place = (pile.at.floor().as_ivec3(), pile.good);
            let into = *first.entry(place).or_insert(*number);
            if into != *number {
                joined.push((*number, into));
            }
        }
        for (number, into) in joined {
            let Some(mut pile) = self.piles.remove(&number) else { continue };
            if let Some(into) = self.piles.get_mut(&into) {
                pile.inside.hand_over_all(&mut into.inside);
                into.fresh = into.fresh.max(pile.fresh);
            }
        }
    }
}

impl Pile {
    /// Whether it lies or swims, and is not falling or rolling.
    fn is_calm(&self) -> bool {
        self.still > 0 || self.speed.y.abs() < 0.05 && self.at.y < WATER_LEVEL + 0.1
    }

    fn is_in_reach(&self, feet: Vec3) -> bool {
        let away = self.at - feet;
        self.fresh <= 0.0
            && Vec2::new(away.x, away.z).length() < REACH
            && (-0.8..2.0).contains(&away.y)
    }
}

impl Realm {
    /// Lets loose things move and hoppers work, but only near the players, who are at `near`.
    pub fn work(&mut self, seconds: f32, near: &[Vec3]) {
        self.loose.owed += seconds;
        while self.loose.owed >= STEP {
            self.loose.owed -= STEP;
            self.loose.steps = self.loose.steps.wrapping_add(1);
            self.move_loose(near);
            self.run_hoppers(near);
            if self.loose.steps.is_multiple_of(JOINS_EVERY) {
                self.loose.join();
            }
        }
    }

    /// Steps since the world was opened.
    pub(crate) const fn steps(&self) -> u32 {
        self.loose.steps
    }

    fn move_loose(&mut self, near: &[Vec3]) {
        // The piles are taken out meanwhile, because they bump into the rest of the world.
        let mut piles = std::mem::take(&mut self.loose.piles);
        for pile in piles.values_mut() {
            if pile.rests() || !is_awake(pile.at, near) {
                pile.before = pile.at;
                pile.fresh = (pile.fresh - STEP).max(0.0);
                continue;
            }
            let square = square_of(pile.at);
            let known = pile.around.take().filter(|(there, _)| *there == square);
            let (_, things) = known.unwrap_or_else(|| (square, self.things_around(pile.at)));
            let solid = Standing::around(pile.at, self, &things);
            pile.step(&solid, self.current(pile));
            pile.around = Some((square, things));
        }
        self.loose.piles = piles;
    }

    /// How the water around a pile runs.
    fn current(&self, pile: &Pile) -> Vec2 {
        if pile.at.y > WATER_LEVEL + 1.0 {
            return Vec2::ZERO;
        }
        self.land.strata().landforms.current(Vec2::new(pile.at.x, pile.at.z))
    }

    /// Throws some of something from a point.
    pub(crate) fn throw(
        &mut self,
        goods: (Good, u32),
        path: (Vec3, Vec3),
        own: &mut Belongings,
    ) -> Outcome {
        let mut thrown = Belongings::default();
        if own.hand_over(&mut thrown, goods, None) > 0 {
            self.loose.put(thrown, path, FRESH);
        }
        Outcome::default()
    }

    /// Picks up everything loose around someone's feet.
    pub(crate) fn collect(&mut self, feet: Vec3, own: &mut Belongings) -> Outcome {
        let last = self.loose.hand_over(own, None, |pile| pile.is_in_reach(feet));
        let news = last.and_then(|(good, amount)| {
            let amount = amount / good.one();
            (amount > 0).then_some(News::Collected { good, amount })
        });
        Outcome { news, ..Outcome::default() }
    }
}

/// Whether some player is close enough for things to happen at a point.
pub(crate) fn is_awake(point: Vec3, near: &[Vec3]) -> bool {
    near.iter().any(|player| player.distance_squared(point) < AWAKE * AWAKE)
}
