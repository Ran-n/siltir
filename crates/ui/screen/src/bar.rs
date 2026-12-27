//! The row of tools at the bottom, with the bag above it.

use crate::icons::Icons;
use crate::theme::{Fill, Letters, Role, Style, sheet};
use crate::words::{ground_name, tool_help, tool_name};
use bevy::prelude::*;
use siltir_realm::Belongings;
use siltir_ui_shared::{Hand, Me, Speech, Stage, Tool, paint};
use siltir_world::{Bag, Ground, SPADE};

#[derive(Component)]
struct Bar;

#[derive(Component)]
struct Slot(Tool);

#[derive(Component)]
struct Count(Tool);

#[derive(Component)]
struct ToolName;

#[derive(Component)]
struct ToolHelp;

/// The row that shows what is in the bag.
#[derive(Component)]
struct BagRow;

pub fn build(app: &mut App) {
    app.add_systems(Startup, lay_out);
    app.add_systems(
        Update,
        (show_choice, show_counts, show_bag, show_bar).run_if(resource_exists::<Me>),
    );
}

fn lay_out(mut commands: Commands, letters: Res<Letters>, icons: Res<Icons>) {
    let column = Node {
        position_type: PositionType::Absolute,
        bottom: px(18),
        width: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(8),
        ..default()
    };
    let bar = commands.spawn((Bar, column, Pickable::IGNORE)).id();
    let row = Node { column_gap: px(6), ..default() };
    commands.spawn((BagRow, row.clone(), ChildOf(bar)));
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
    let slots = commands
        .spawn((sheet(Node { padding: UiRect::all(px(6)), ..row }), ChildOf(bar)))
        .id();
    for (number, tool) in Tool::ALL.into_iter().enumerate() {
        let node = Node {
            width: px(58),
            height: px(58),
            padding: UiRect::all(px(7)),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(9)),
            ..default()
        };
        let look = (Fill(Role::Raised), BackgroundColor(Color::NONE), BorderColor::all(Color::NONE));
        let slot = commands.spawn((Slot(tool), node, look, ChildOf(slots))).id();
        let picture = ImageNode::new(icons.tools.get(&tool).cloned().unwrap_or_default());
        let full = Node { width: percent(100), height: percent(100), ..default() };
        commands.spawn((picture, full, ChildOf(slot)));
        let corner = Node { position_type: PositionType::Absolute, left: px(4), top: px(0), ..default() };
        let key = letters.style(Style::Small, Role::Faint);
        commands.spawn((Text::new((number + 1).to_string()), key, corner, ChildOf(slot)));
        if matches!(tool, Tool::Seeds(_)) {
            let corner =
                Node { position_type: PositionType::Absolute, right: px(4), bottom: px(-1), ..default() };
            let count = letters.style(Style::Strong, Role::Ink);
            commands.spawn((Count(tool), Text::default(), count, corner, ChildOf(slot)));
        }
    }
}

fn show_bar(stage: Res<State<Stage>>, mut bar: Single<&mut Visibility, With<Bar>>) {
    let shown = *stage.get() == Stage::Playing;
    bar.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
}

type Line<'w, 's, This, Other> =
    Single<'w, 's, &'static mut Text, (With<This>, Without<Other>)>;

fn show_choice(
    chosen: (Res<Hand>, Res<Speech>, Res<crate::theme::Theme>),
    mut slots: Query<(&Slot, &mut BorderColor)>,
    mut name: Line<ToolName, ToolHelp>,
    mut help: Line<ToolHelp, ToolName>,
) {
    let (hand, speech, theme) = chosen;
    if !(hand.is_changed() || speech.is_changed() || theme.is_changed()) {
        return;
    }
    for (slot, mut border) in &mut slots {
        let chosen = slot.0 == hand.tool;
        border.set_all(if chosen { theme.accent } else { Color::NONE });
    }
    name.0 = tool_name(*speech, hand.tool);
    speech.say(tool_help(hand.tool)).clone_into(&mut help.0);
}

fn show_counts(me: Res<Me>, mut counts: Query<(&Count, &mut Text)>) {
    for (count, mut text) in &mut counts {
        if let Tool::Seeds(crop) = count.0 {
            let number = me.belongings.pouch.count(crop).to_string();
            text.set_if_neq(Text(number));
        }
    }
}

fn units(belongings: &Belongings) -> Vec<(Ground, u32)> {
    belongings.bag.iter().collect()
}

/// Whole earths and tenths, as a person would write them in the language in use.
fn amount(units: u32, comma: char) -> String {
    let tenths = units * 10 / SPADE;
    if tenths % 10 == 0 {
        (tenths / 10).to_string()
    } else {
        format!("{}{comma}{}", tenths / 10, tenths % 10)
    }
}

fn show_bag(
    me: Res<Me>,
    chosen: (Res<Hand>, Res<Speech>, Res<Letters>),
    row: Single<Entity, With<BagRow>>,
    mut last: Local<Option<(Bag, Hand)>>,
    mut commands: Commands,
) {
    let (hand, speech, letters) = chosen;
    let now = (me.belongings.bag.clone(), *hand);
    if last.as_ref() == Some(&now) && !speech.is_changed() {
        return;
    }
    *last = Some(now);
    commands.entity(*row).despawn_related::<Children>();
    let comma = if speech.0 == siltir_language::Language::English { '.' } else { ',' };
    for (ground, units) in units(&me.belongings) {
        let chosen = hand.tool == Tool::Spade && hand.ground.once_dug() == ground;
        let node = Node {
            padding: UiRect::axes(px(11), px(5)),
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        };
        let role = if chosen { Role::Accent } else { Role::Paper };
        let ink = if chosen { Role::AccentInk } else { Role::Ink };
        let chip = commands.spawn((sheet(node), ChildOf(*row))).insert(Fill(role)).id();
        let swatch = Node {
            width: px(16),
            height: px(16),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        let colour = siltir_colour(ground);
        commands.spawn((swatch, BackgroundColor(colour), ChildOf(chip)));
        let words = format!("{} {}", speech.say(ground_name(ground)), amount(units, comma));
        commands.spawn((Text::new(words), letters.style(Style::Body, ink), ChildOf(chip)));
    }
}

fn siltir_colour(ground: Ground) -> Color {
    let web = match ground {
        Ground::Turf | Ground::Soil => 0x008A_5C38,
        Ground::Sand => 0x00DC_C694,
        Ground::Clay => 0x00B8_704C,
        Ground::Stone => 0x00A0_9A90,
        Ground::Snow => 0x00F4_F8FC,
        Ground::Copper => 0x00D0_7C48,
        Ground::Iron => 0x00A0_6050,
        Ground::Crystal => 0x0080_D4E8,
    };
    let linear = paint(web);
    Color::linear_rgb(linear.x, linear.y, linear.z)
}

#[cfg(test)]
mod tests {
    use super::amount;
    use siltir_world::SPADE;

    #[test]
    fn amounts_show_tenths_only_when_there_are_any() {
        assert_eq!(amount(SPADE * 3, '.'), "3");
        assert_eq!(amount(SPADE * 3 / 2, ','), "1,5");
        assert_eq!(amount(SPADE - 1, '.'), "0.9");
    }
}
