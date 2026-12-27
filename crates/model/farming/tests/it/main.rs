/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:07.378798
+ Revised: 	2026/12/27 19:49:07.378798
*/

//! Tests of fields, growth and crossing.

use siltir_farming::{Crop, Feeling, Field, Plant, Plot, PlotPos, Seed, SeedPouch, Weather};
use siltir_heredity::{Chance, Heritage, Trait};

const HERE: PlotPos = PlotPos { x: 0, z: 0 };
const BESIDE: PlotPos = PlotPos { x: 1, z: 0 };

fn dry(_: PlotPos, _: &Plot) -> Weather {
    Weather { degrees: 18.0, near_water: false }
}

fn moist(_: PlotPos, _: &Plot) -> Weather {
    Weather { degrees: 18.0, near_water: true }
}

fn seed(crop: Crop, start: u64) -> Seed {
    Seed { crop, heritage: Heritage::wild(&mut Chance::new(start)) }
}

fn sown(crops: &[(PlotPos, Seed)]) -> Field {
    let mut field = Field::default();
    for (pos, seed) in crops {
        assert!(field.till(*pos, 2.0));
        assert_eq!(field.sow(*pos, *seed), Ok(()));
    }
    field
}

#[test]
fn a_seed_needs_an_empty_tilled_plot() {
    let mut field = Field::default();
    let wheat = seed(Crop::Wheat, 1);
    assert_eq!(field.sow(HERE, wheat), Err(wheat));
    assert!(field.till(HERE, 2.0));
    assert!(!field.till(HERE, 5.0), "a plot is tilled once");
    assert_eq!(field.sow(HERE, wheat), Ok(()));
    assert_eq!(field.sow(HERE, wheat), Err(wheat));
}

#[test]
fn watered_plants_ripen_sooner_than_dry_ones() {
    let wheat = seed(Crop::Wheat, 3);
    let mut field = sown(&[(HERE, wheat), (BESIDE, wheat)]);
    assert!(field.water(HERE));
    field.grow(200.0, dry);
    let growth = |pos| field.plot(pos).and_then(|plot| plot.plant).map(|plant| plant.growth);
    assert!(growth(HERE) > growth(BESIDE));
}

#[test]
fn a_river_beside_the_field_waters_it() {
    let wheat = seed(Crop::Wheat, 3);
    let mut field = sown(&[(HERE, wheat), (BESIDE, wheat)]);
    field.grow(200.0, |pos, plot| if pos == BESIDE { moist(pos, plot) } else { dry(pos, plot) });
    let growth = |pos| field.plot(pos).and_then(|plot| plot.plant).map(|plant| plant.growth);
    assert!(growth(BESIDE) > growth(HERE));
}

#[test]
fn only_ripe_plants_are_harvested_and_the_plot_stays() {
    let mut field = sown(&[(HERE, seed(Crop::Pumpkin, 5))]);
    let mut chance = Chance::new(1);
    assert_eq!(field.harvest(HERE, &mut chance), None);
    field.grow(5000.0, moist);
    let harvest = field.harvest(HERE, &mut chance).expect("it is ripe");
    assert!(harvest.amount >= 1 && !harvest.crossed);
    assert!((2..=3).contains(&harvest.seeds.len()));
    assert!(field.plot(HERE).is_some_and(|plot| plot.plant.is_none()));
}

#[test]
fn ripe_neighbours_of_one_kind_cross_and_others_do_not() {
    let mut chance = Chance::new(9);
    for (other, crosses) in [(Crop::Wheat, true), (Crop::Cabbage, false)] {
        let mut field = sown(&[(HERE, seed(Crop::Wheat, 1)), (BESIDE, seed(other, 2))]);
        field.grow(5000.0, moist);
        let harvest = field.harvest(HERE, &mut chance).expect("it is ripe");
        assert_eq!(harvest.crossed, crosses);
    }
}

#[test]
fn plots_go_when_their_ground_goes() {
    let mut field = sown(&[(HERE, seed(Crop::Wheat, 1)), (BESIDE, seed(Crop::Wheat, 2))]);
    let lost = field.keep_where(|pos, _| pos != HERE);
    assert_eq!(lost.len(), 1);
    assert!(field.plot(HERE).is_none() && field.plot(BESIDE).is_some());
}

#[test]
fn the_pouch_hands_out_its_most_promising_seed_first() {
    let mut pouch = SeedPouch::default();
    (0..20).for_each(|start| pouch.add(seed(Crop::Wheat, start)));
    pouch.add(seed(Crop::Cabbage, 1));
    let promise = |seed: &Seed| {
        [Trait::Bounty, Trait::Vigour, Trait::Hardiness]
            .iter()
            .map(|which| u32::from(seed.heritage.shows(*which)))
            .sum::<u32>()
    };
    let order: Vec<u32> =
        std::iter::from_fn(|| pouch.take_best(Crop::Wheat)).map(|seed| promise(&seed)).collect();
    assert_eq!(order.len(), 20);
    assert!(order.is_sorted_by(|a, b| a >= b));
    assert_eq!(pouch.count(Crop::Cabbage), 1);
}

#[test]
fn cold_and_heat_slow_plants_down_and_hardy_ones_less() {
    let wild = Plant::sown(Crop::Wheat, Heritage::wild(&mut Chance::new(3)));
    let grown = |plant: Plant, degrees: f32| {
        let mut plant = plant;
        plant.grow(60.0, Weather { near_water: true, degrees });
        plant.growth
    };
    assert!(grown(wild, 18.0) > grown(wild, 0.5));
    assert!(grown(wild, 18.0) > grown(wild, 38.0));
    assert!(grown(wild, -30.0) <= 0.0, "it stops in hard frost");
    assert_eq!(wild.feels(18.0), Feeling::Fine);
    assert_eq!(wild.feels(-30.0), Feeling::TooCold);
    assert_eq!(wild.feels(60.0), Feeling::TooHot);

    let mut chance = Chance::new(8);
    let mut hardy = wild;
    for _ in 0..60 {
        let child = hardy.heritage.child(&hardy.heritage, &mut chance);
        if child.shows(Trait::Hardiness) > hardy.heritage.shows(Trait::Hardiness) {
            hardy.heritage = child;
        }
    }
    let share = |plant: Plant| grown(plant, 1.0) / grown(plant, 18.0);
    assert!(share(hardy) > share(wild));
}
