/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.829980
+ Revised: 	2026/12/27 22:19:57.684889
*/

//! The belt at the bottom: nine things to hold, and what the one in the hand does.

use crate::button::count_in_corner;
use crate::icons::Icons;
use crate::theme::{Fill, Letters, Role, Style, Theme, sheet};
use crate::words::{good_name, tool_help, tool_name};
use bevy::prelude::*;
use siltir_realm::Good;
use siltir_realm::belt::PLACES;
use siltir_ui_shared::{Hand, Me, Speech, Stage, Tool};

#[derive(Component)]
struct Bar;

/// One of the nine places, counted from 0.
#[derive(Component)]
struct Slot(usize);

/// The picture of what is in a place.
#[derive(Component)]
struct Picture(usize);

/// How many of it are left.
#[derive(Component)]
struct Count(usize);

#[derive(Component)]
struct ToolName;

#[derive(Component)]
struct ToolHelp;

pub fn build(app: &mut App) {
    app.add_systems(Startup, lay_out);
    app.add_systems(Update, show_bar);
    app.add_systems(
        Update,
        (show_choice, show_pictures, show_counts).run_if(resource_exists::<Me>),
    );
}

fn lay_out(mut commands: Commands, letters: Res<Letters>) {
    let column = Node {
        position_type: PositionType::Absolute,
        bottom: px(18),
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(8),
        ..default()
    };
    let bar = commands.spawn((Bar, column, Pickable::IGNORE, GlobalZIndex(3))).id();
    lay_out_help(&mut commands, bar, &letters);
    let row = Node { column_gap: px(6), padding: UiRect::all(px(6)), ..default() };
    let slots = commands.spawn((sheet(row), ChildOf(bar))).id();
    (0..PLACES).for_each(|place| lay_out_slot(&mut commands, slots, &letters, place));
}

/// The name of the tool in hand and what it does.
fn lay_out_help(commands: &mut Commands, bar: Entity, letters: &Letters) {
    let help = Node {
        padding: UiRect::axes(px(16), px(7)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    };
    let help = commands.spawn((sheet(help), ChildOf(bar))).id();
    let name = letters.style(Style::Strong, Role::Ink);
    commands.spawn((ToolName, Text::default(), name, ChildOf(help)));
    let line = letters.style(Style::Small, Role::Faint);
    commands.spawn((ToolHelp, Text::default(), line, ChildOf(help)));
}

fn lay_out_slot(commands: &mut Commands, slots: Entity, letters: &Letters, place: usize) {
    let node = Node {
        width: px(58),
        height: px(58),
        padding: UiRect::all(px(7)),
        border: UiRect::all(px(3)),
        border_radius: BorderRadius::all(px(9)),
        ..default()
    };
    let look = (Fill(Role::Raised), BackgroundColor(Color::NONE), BorderColor::all(Color::NONE));
    let slot = commands.spawn((Slot(place), node, look, ChildOf(slots))).id();
    let full = Node { width: percent(100), height: percent(100), ..default() };
    commands.spawn((Picture(place), ImageNode::default(), full, ChildOf(slot)));
    let corner =
        Node { position_type: PositionType::Absolute, left: px(4), top: px(0), ..default() };
    let key = letters.style(Style::Small, Role::Faint);
    commands.spawn((Text::new((place + 1).to_string()), key, corner, ChildOf(slot)));
    let count = count_in_corner(commands, slot, letters);
    commands.entity(count).insert(Count(place));
}

fn show_bar(stage: Res<State<Stage>>, mut bar: Single<&mut Visibility, With<Bar>>) {
    let shown = stage.get().goes_on();
    bar.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
}

type Line<'w, 's, This, Other> = Single<'w, 's, &'static mut Text, (With<This>, Without<Other>)>;

fn show_choice(
    chosen: (Res<Hand>, Res<Speech>, Res<Theme>),
    mut slots: Query<(&Slot, &mut BorderColor)>,
    mut name: Line<ToolName, ToolHelp>,
    mut help: Line<ToolHelp, ToolName>,
) {
    let (hand, speech, theme) = chosen;
    if !(hand.is_changed() || speech.is_changed() || theme.is_changed()) {
        return;
    }
    for (slot, mut border) in &mut slots {
        let chosen = slot.0 == hand.belt.chosen();
        border.set_all(if chosen { theme.accent } else { Color::NONE });
    }
    let tool = hand.tool();
    name.0 = tool_name(*speech, tool);
    if let (Tool::Spade, Some(earth @ Good::Earth(_))) = (tool, hand.uses(tool)) {
        name.0 = format!("{}: {}", name.0, good_name(*speech, earth).to_lowercase());
    }
    speech.say(tool_help(tool)).clone_into(&mut help.0);
}

fn show_pictures(
    hand: Res<Hand>,
    icons: Res<Icons>,
    mut pictures: Query<(&Picture, &mut ImageNode)>,
) {
    for (picture, mut image) in &mut pictures {
        let wanted = icons.tool(hand.belt.places()[picture.0]);
        if image.image != wanted {
            image.image = wanted;
        }
    }
}

fn show_counts(
    me: Res<Me>,
    hand: Res<Hand>,
    mut counts: Query<(&Count, &mut Text, &ChildOf)>,
    mut grounds: Query<&mut Visibility>,
) {
    for (count, mut text, ground) in &mut counts {
        let left = hand.left(hand.belt.places()[count.0], &me.belongings);
        if let Ok(mut sight) = grounds.get_mut(ground.parent()) {
            let counted = left.is_some();
            sight.set_if_neq(if counted { Visibility::Inherited } else { Visibility::Hidden });
        }
        text.set_if_neq(Text(left.map(|left| left.to_string()).unwrap_or_default()));
    }
}
