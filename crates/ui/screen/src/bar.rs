/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.829980
+ Revised: 	2026/12/27 21:36:43.530779
*/

//! The row of tools at the bottom, with the bag above it.

use crate::icons::{Icons, web};
use crate::theme::{Fill, Letters, Role, Style, sheet};
use crate::words::{crop_name, find_name, ground_name, tool_help, tool_name};
use bevy::input::common_conditions::input_just_pressed;
use bevy::prelude::*;
use siltir_farming::Crop;
use siltir_language::{Language, Text as Words};
use siltir_realm::{Belongings, Find};
use siltir_ui_shared::{Hand, Me, Speech, Stage, Tool};
use siltir_world::{Ground, SPADE};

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
    app.add_systems(Update, show_bar);
    app.add_systems(
        Update,
        open_bag.run_if(in_state(Stage::Playing).and_then(input_just_pressed(KeyCode::KeyE))),
    );
    app.add_systems(Update, (show_choice, show_counts, show_bag).run_if(resource_exists::<Me>));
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
    let bag = Node {
        max_width: percent(80),
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        row_gap: px(6),
        ..row.clone()
    };
    commands.spawn((BagRow, bag, ChildOf(bar)));
    lay_out_help(&mut commands, bar, &letters);
    let slots =
        commands.spawn((sheet(Node { padding: UiRect::all(px(6)), ..row }), ChildOf(bar))).id();
    for (number, tool) in Tool::ALL.into_iter().enumerate() {
        lay_out_slot(&mut commands, slots, (&letters, &icons), (number, tool));
    }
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

fn lay_out_slot(
    commands: &mut Commands,
    slots: Entity,
    (letters, icons): (&Letters, &Icons),
    (number, tool): (usize, Tool),
) {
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
    let corner =
        Node { position_type: PositionType::Absolute, left: px(4), top: px(0), ..default() };
    let key = letters.style(Style::Small, Role::Faint);
    commands.spawn((Text::new((number + 1).to_string()), key, corner, ChildOf(slot)));
    if matches!(tool, Tool::Seeds(_)) {
        let corner = Node {
            position_type: PositionType::Absolute,
            right: px(4),
            bottom: px(-1),
            ..default()
        };
        let count = letters.style(Style::Strong, Role::Ink);
        commands.spawn((Count(tool), Text::default(), count, corner, ChildOf(slot)));
    }
}

/// Shows or hides what is in the bag.
fn open_bag(mut row: Single<&mut Node, With<BagRow>>) {
    row.display = if row.display == Display::None { Display::Flex } else { Display::None };
}

fn show_bar(stage: Res<State<Stage>>, mut bar: Single<&mut Visibility, With<Bar>>) {
    let shown = *stage.get() == Stage::Playing;
    bar.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
}

type Line<'w, 's, This, Other> = Single<'w, 's, &'static mut Text, (With<This>, Without<Other>)>;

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

/// Whole earths and tenths, as a person would write them in the language in use.
fn amount(units: u32, comma: char) -> String {
    let tenths = units * 10 / SPADE;
    if tenths.is_multiple_of(10) {
        (tenths / 10).to_string()
    } else {
        format!("{}{comma}{}", tenths / 10, tenths % 10)
    }
}

/// One thing in the bag, as it is shown.
struct Chip {
    colour: Color,
    words: String,
    chosen: bool,
}

/// Everything carried: earth first, then the harvest, then what was found.
fn chips(own: &Belongings, hand: Hand, speech: Speech) -> Vec<Chip> {
    let comma = if speech.0 == Language::English { '.' } else { ',' };
    let earths = own.bag.iter().map(|(ground, units)| Chip {
        colour: ground_colour(ground),
        words: format!("{} {}", speech.say(ground_name(ground)), amount(units, comma)),
        chosen: hand.tool == Tool::Spade && hand.ground.once_dug() == ground,
    });
    let chip = |colour: u32, name: Words, amount: u32| {
        let words = format!("{} {amount}", speech.say(name));
        Chip { colour: web(colour), words, chosen: false }
    };
    let crops = own.crops.iter().map(|(crop, count)| {
        let colour = match crop {
            Crop::Wheat => 0x00E8_BC50,
            Crop::Cabbage => 0x008C_C070,
            Crop::Pumpkin => 0x00F0_9030,
            Crop::Duskbell => 0x006C_5CD8,
        };
        chip(colour, crop_name(*crop), *count)
    });
    let finds =
        own.finds.iter().map(|(find, count)| chip(find_colour(*find), find_name(*find), *count));
    earths.chain(crops).chain(finds).collect()
}

const fn find_colour(find: Find) -> u32 {
    match find {
        Find::Wood => 0x00A0_7040,
        Find::Stick => 0x007C_5C40,
        Find::Pebble => 0x00A0_9A90,
        Find::Grass => 0x0078_A848,
        Find::Mushroom => 0x00C0_7048,
        Find::Daisy => 0x00FF_FFF8,
        Find::Buttercup => 0x00F8_D030,
        Find::Poppy => 0x00E0_3C2C,
        Find::Violet => 0x008C_64E0,
        Find::Mallow => 0x00F0_8CC0,
    }
}

fn show_bag(
    shown: (Res<Me>, Res<Hand>, Res<Speech>, Res<Letters>),
    row: Single<Entity, With<BagRow>>,
    mut last: Local<Option<(Belongings, Hand)>>,
    mut commands: Commands,
) {
    let (me, hand, speech, letters) = shown;
    let same = last.as_ref().is_some_and(|(own, held)| *own == me.belongings && *held == *hand);
    if same && !speech.is_changed() {
        return;
    }
    *last = Some((me.belongings.clone(), *hand));
    commands.entity(*row).despawn_related::<Children>();
    for Chip { colour, words, chosen } in chips(&me.belongings, *hand, *speech) {
        let node = Node {
            padding: UiRect::axes(px(11), px(5)),
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        };
        let (role, ink) =
            if chosen { (Role::Accent, Role::AccentInk) } else { (Role::Paper, Role::Ink) };
        let chip = commands.spawn((sheet(node), ChildOf(*row))).insert(Fill(role)).id();
        let swatch =
            Node { width: px(16), height: px(16), border_radius: BorderRadius::MAX, ..default() };
        commands.spawn((swatch, BackgroundColor(colour), ChildOf(chip)));
        commands.spawn((Text::new(words), letters.style(Style::Body, ink), ChildOf(chip)));
    }
}

fn ground_colour(ground: Ground) -> Color {
    web(match ground {
        Ground::Turf | Ground::Soil => 0x008A_5C38,
        Ground::Sand => 0x00DC_C694,
        Ground::Clay => 0x00B8_704C,
        Ground::Stone => 0x00A0_9A90,
        Ground::Snow => 0x00F4_F8FC,
        Ground::Copper => 0x00D0_7C48,
        Ground::Iron => 0x00A0_6050,
        Ground::Crystal => 0x0080_D4E8,
    })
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
