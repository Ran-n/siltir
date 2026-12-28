/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:40:44.456678
+ Revised: 	2026/12/28 19:51:11.509425
*/

//! The slider for the field of view.

use crate::theme::{Fill, Letters, Role, Style};
use crate::words::Says;
use bevy::prelude::*;
use bevy::ui_widgets::{
    Slider, SliderOrientation, SliderPrecision, SliderRange, SliderStep, SliderThumb, SliderValue,
    TrackClick, ValueChange,
};
use siltir_language::Text as Words;
use siltir_ui_shared::FieldOfView;

/// The width of the knob.
const KNOB: f32 = 22.0;

#[derive(Component)]
struct Knob;

/// The part of the rail before the knob.
#[derive(Component)]
struct Passed;

#[derive(Component)]
struct Degrees;

pub fn build(app: &mut App) {
    app.add_systems(Update, show);
}

/// Lays out the slider under its name and its value.
pub fn lay_out(commands: &mut Commands, parent: Entity, letters: &Letters) {
    let node = Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() };
    let all = commands.spawn((node, ChildOf(parent))).id();
    let apart = Node { justify_content: JustifyContent::SpaceBetween, ..default() };
    let head = commands.spawn((apart, ChildOf(all))).id();
    let small = letters.style(Style::Small, Role::Faint);
    commands.spawn((Says(Words::FieldOfView), small, ChildOf(head)));
    let small = letters.style(Style::Small, Role::Ink);
    commands.spawn((Degrees, Text::default(), small, ChildOf(head)));

    let range = [FieldOfView::NARROWEST, FieldOfView::WIDEST].map(|end| f32::from(end.degrees()));
    let slider = (
        Slider { track_click: TrackClick::Snap, orientation: SliderOrientation::Horizontal },
        SliderRange::new(range[0], range[1]),
        (SliderStep(5.0), SliderPrecision(0)),
        Node { height: px(30), align_items: AlignItems::Center, ..default() },
        ChildOf(all),
    );
    let slider = commands.spawn(slider).observe(take_over).id();
    rail(commands, slider);
}

/// The line the knob runs on, and the knob.
fn rail(commands: &mut Commands, slider: Entity) {
    let line = Node {
        position_type: PositionType::Absolute,
        height: px(8),
        width: percent(100),
        border_radius: BorderRadius::MAX,
        ..default()
    };
    let paint = |role| (Fill(role), BackgroundColor(Color::NONE));
    commands.spawn((line.clone(), paint(Role::Raised), ChildOf(slider)));
    commands.spawn((Passed, line, paint(Role::Accent), ChildOf(slider)));
    // The knob stays on the rail at both ends, so its way is shorter than the rail by its own width.
    let way = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(KNOB),
        height: px(KNOB),
        ..default()
    };
    let way = commands.spawn((way, Pickable::IGNORE, ChildOf(slider))).id();
    let knob = Node {
        position_type: PositionType::Absolute,
        width: px(KNOB),
        height: px(KNOB),
        border_radius: BorderRadius::MAX,
        ..default()
    };
    commands.spawn((Knob, SliderThumb, knob, paint(Role::Ink), ChildOf(way)));
}

fn take_over(moved: On<ValueChange<f32>>, mut field: ResMut<FieldOfView>) {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "30 to 110")]
    field.set_if_neq(FieldOfView::of_degrees(moved.value.round() as u8));
}

type Rail<'w, 's> = Single<'w, 's, (Entity, &'static SliderRange, Ref<'static, Slider>)>;
type Part<'w, 's, This, Other> = Single<'w, 's, &'static mut Node, (With<This>, Without<Other>)>;

fn show(
    (field, slider): (Res<FieldOfView>, Rail),
    (mut knob, mut passed): (Part<Knob, Passed>, Part<Passed, Knob>),
    mut words: Single<&mut Text, With<Degrees>>,
    mut commands: Commands,
) {
    let (slider, range, is_new) = (slider.0, slider.1, slider.2.is_added());
    if !field.is_changed() && !is_new {
        return;
    }
    let value = f32::from(field.degrees());
    commands.entity(slider).insert(SliderValue(value));
    let share = percent(range.thumb_position(value) * 100.0);
    (knob.left, passed.width) = (share, share);
    words.0 = format!("{}°", field.degrees());
}
