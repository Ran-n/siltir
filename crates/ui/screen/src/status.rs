//! The day and hour, the mark in the middle, and what is known of the plant in sight.

use crate::theme::{Letters, Role, Style, sheet};
use crate::words::crop_name;
use bevy::prelude::*;
use siltir_farming::{Feeling, Plot, PlotPos};
use siltir_language::Text as Words;
use siltir_ui_shared::{Aim, Homeland, Me, Speech, Stage, world_is_open};

#[derive(Component)]
struct Hour;

#[derive(Component)]
struct Cross;

#[derive(Component)]
struct PlantSheet;

#[derive(Component)]
struct PlantWords;

/// The blue over everything while the eyes are under water.
#[derive(Component)]
struct Underwater;

pub fn build(app: &mut App) {
    app.add_systems(Startup, lay_out);
    let ready = world_is_open;
    app.add_systems(Update, (tell_hour, tell_plant, sink).run_if(ready));
}

fn lay_out(mut commands: Commands, letters: Res<Letters>) {
    let blue = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let colour = BackgroundColor(Color::srgba(0.03, 0.22, 0.30, 0.55));
    commands.spawn((Underwater, blue.clone(), colour, Visibility::Hidden, Pickable::IGNORE, ZIndex(-1)));

    let corner = Node {
        position_type: PositionType::Absolute,
        left: px(18),
        top: px(18),
        padding: UiRect::axes(px(16), px(8)),
        ..default()
    };
    let hour = commands.spawn(sheet(corner)).id();
    commands.spawn((Hour, Text::default(), letters.style(Style::Strong, Role::Ink), ChildOf(hour)));

    let middle = Node { align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..blue };
    let cross = commands.spawn((Cross, middle.clone(), Pickable::IGNORE)).id();
    let dot = Node { width: px(6), height: px(6), border_radius: BorderRadius::MAX, ..default() };
    let rim = Outline::new(px(1.5), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.45));
    commands.spawn((dot, BackgroundColor(Color::WHITE), rim, ChildOf(cross)));

    let above = commands.spawn((middle, Pickable::IGNORE)).id();
    let node = Node { padding: UiRect::axes(px(14), px(7)), margin: UiRect::top(px(110)), ..default() };
    let plant = commands.spawn((PlantSheet, sheet(node), Visibility::Hidden, ChildOf(above))).id();
    let line = (Text::default(), TextLayout::justify(Justify::Center));
    commands.spawn((PlantWords, line, letters.style(Style::Body, Role::Ink), ChildOf(plant)));
}

fn tell_hour(
    around: (Res<Homeland>, Res<Me>),
    speech: Res<Speech>,
    stage: Res<State<Stage>>,
    mut hour: Single<&mut Text, With<Hour>>,
    mut cross: Single<&mut Visibility, With<Cross>>,
) {
    let (homeland, me) = around;
    let clock = homeland.0.clock;
    let (hours, minutes) = clock.hour_and_minute();
    let time = format!("{hours}:{:02}", minutes / 10 * 10);
    // Adding zero turns the -0 that rounding can give into a plain 0.
    let degrees = homeland.0.degrees(me.body.feet).round() + 0.0;
    let values = [clock.day().to_string(), time, degrees.to_string().replace('-', "\u{2212}")];
    let words = speech.say_with(Words::Day, &values.each_ref().map(String::as_str));
    hour.set_if_neq(Text(words));
    let playing = *stage.get() == Stage::Playing;
    cross.set_if_neq(if playing { Visibility::Inherited } else { Visibility::Hidden });
}

fn tell_plant(
    seen: (Res<Aim>, Res<Homeland>, Res<State<Stage>>),
    speech: Res<Speech>,
    mut sheet: Single<&mut Visibility, With<PlantSheet>>,
    mut words: Single<&mut Text, With<PlantWords>>,
) {
    let (aim, homeland, stage) = seen;
    let aimed = aim.0.filter(|_| *stage.get() == Stage::Playing);
    let said = aimed.and_then(|aimed| {
        let plot = homeland.0.field.plot(PlotPos::at(aimed.point))?;
        describe(*speech, plot, homeland.0.degrees(aimed.point))
    });
    sheet.set_if_neq(if said.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    if let Some(said) = said {
        words.set_if_neq(Text(said));
    }
}

/// What there is to know about a plot: its plant, and whether it needs anything.
fn describe(speech: Speech, plot: &Plot, degrees: f32) -> Option<String> {
    let dry = (plot.moisture <= 0.0).then(|| speech.say(Words::Dry));
    let Some(plant) = &plot.plant else { return dry.map(str::to_owned) };
    let name = speech.say(crop_name(plant.crop));
    if plant.is_ripe() {
        let ripe = speech.say_with(Words::Ripe, &[name]);
        return Some(format!("{ripe}\n{}", speech.say(Words::PressToHarvest)));
    }
    let part = format!("{:.0}", (plant.growth * 100.0).floor());
    let grows = speech.say_with(Words::RipeIn, &[name, &part]);
    let strain = match plant.feels(degrees) {
        Feeling::TooCold => Some(speech.say(Words::TooCold)),
        Feeling::TooHot => Some(speech.say(Words::TooHot)),
        Feeling::Fine => None,
    };
    Some([Some(grows.as_str()), dry, strain].into_iter().flatten().collect::<Vec<_>>().join("\n"))
}

fn sink(
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    homeland: Res<Homeland>,
    mut blue: Single<&mut Visibility, With<Underwater>>,
) {
    let under = cameras.iter().any(|eye| homeland.0.land.is_water(eye.translation()));
    blue.set_if_neq(if under { Visibility::Inherited } else { Visibility::Hidden });
}
