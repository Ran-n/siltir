/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:44:13.743127
+ Revised: 	2026/12/27 22:49:19.686942
*/

//! The bag behind E: everything a player has, to choose what goes on the belt.

use crate::button::{button, count_in_corner, whole_screen};
use crate::icons::Icons;
use crate::theme::{Letters, Role, Style, sheet};
use crate::words::{Says, good_name, tool_name};
use bevy::input::common_conditions::input_just_pressed;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_building::Piece;
use siltir_language::{Language, Text as Words};
use siltir_realm::{Belongings, Good, Tool};
use siltir_ui_shared::{Hand, Me, Speech, Stage, place_pressed};
use siltir_world::SPADE;

/// The width of one thing in the bag, and the space between two.
const CELL: f32 = 62.0;
const GAP: f32 = 6.0;
/// Nine things side by side, as on the belt.
const WIDTH: f32 = CELL * 9.0 + GAP * 8.0;

#[derive(Component)]
struct Bag;

/// Where the things lie.
#[derive(Component)]
struct Things;

/// The line that names what is pointed at.
#[derive(Component)]
struct Pointed;

/// One thing in the bag.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Thing {
    Tool(Tool),
    Good(Good),
}

impl Thing {
    /// Puts it in the chosen place of the belt, if it can be held.
    fn hold(self, hand: &mut Hand) {
        match self {
            Self::Tool(tool) => hand.belt.put(tool),
            // Earth is not held itself: the spade puts it down.
            Self::Good(Good::Earth(ground)) => {
                hand.ground = ground;
                hand.belt.take(Tool::Spade);
            }
            Self::Good(good) => {
                if let Some(tool) = good.tool() {
                    hand.belt.put(tool);
                }
            }
        }
    }

    fn can_be_held(self) -> bool {
        match self {
            Self::Tool(_) => true,
            Self::Good(good) => good.tool().is_some(),
        }
    }

    fn name(self, speech: Speech) -> String {
        match self {
            Self::Tool(tool) => tool_name(speech, tool),
            Self::Good(good) => good_name(speech, good),
        }
    }
}

pub fn build(app: &mut App) {
    app.add_systems(Startup, lay_out);
    app.add_systems(Update, open_or_close.run_if(input_just_pressed(KeyCode::KeyE)));
    app.add_systems(Update, show);
    let open = in_state(Stage::Packing).and_then(resource_exists::<Me>);
    app.add_systems(Update, (fill, place_with_key, name_pointed).chain().run_if(open));
}

fn lay_out(mut commands: Commands, letters: Res<Letters>) {
    // The belt at the bottom stays in sight, because that is where things go.
    let layer = Node { padding: UiRect::bottom(px(170)), ..whole_screen() };
    let bag = commands.spawn((Bag, layer, Visibility::Hidden, GlobalZIndex(2))).id();
    let node = Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(22)),
        row_gap: px(12),
        ..default()
    };
    let panel = commands.spawn((sheet(node), ChildOf(bag))).id();
    commands.spawn((Says(Words::Bag), letters.style(Style::Title, Role::Ink), ChildOf(panel)));
    let rows = Node {
        width: px(WIDTH),
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(GAP),
        row_gap: px(GAP),
        ..default()
    };
    commands.spawn((Things, rows, ChildOf(panel)));
    let line = letters.style(Style::Strong, Role::Ink);
    commands.spawn((Pointed, Text::default(), line, ChildOf(panel)));
    let small = letters.style(Style::Small, Role::Faint);
    let narrow = Node { max_width: px(WIDTH), ..default() };
    commands.spawn((Says(Words::HelpBag), small, narrow, ChildOf(panel)));
}

fn open_or_close(stage: Res<State<Stage>>, mut next: ResMut<NextState<Stage>>) {
    match stage.get() {
        Stage::Playing => next.set(Stage::Packing),
        Stage::Packing => next.set(Stage::Playing),
        Stage::Title | Stage::Growing | Stage::Paused => {}
    }
}

fn show(stage: Res<State<Stage>>, mut bag: Single<&mut Visibility, With<Bag>>) {
    let open = *stage.get() == Stage::Packing;
    bag.set_if_neq(if open { Visibility::Inherited } else { Visibility::Hidden });
}

/// The means to draw what is in the bag.
#[derive(bevy::ecs::system::SystemParam)]
struct Easel<'w, 's> {
    commands: Commands<'w, 's>,
    letters: Res<'w, Letters>,
    icons: Res<'w, Icons>,
}

fn fill(
    shown: (Res<Me>, Res<Speech>),
    things: Single<Entity, With<Things>>,
    mut last: Local<Option<Belongings>>,
    mut easel: Easel,
) {
    let (me, speech) = shown;
    if last.as_ref() == Some(&me.belongings) && !speech.is_changed() {
        return;
    }
    *last = Some(me.belongings.clone());
    easel.commands.entity(*things).despawn_related::<Children>();
    let comma = if speech.0 == Language::English { '.' } else { ',' };
    for tool in Tool::OWNED {
        easel.lay(*things, Thing::Tool(tool), None);
    }
    for piece in Piece::every() {
        let count = me.belongings.possible(piece).to_string();
        easel.lay(*things, Thing::Tool(Tool::Piece(piece)), Some(count));
    }
    for (good, amount) in me.belongings.goods() {
        let count =
            if matches!(good, Good::Earth(_)) { earths(amount, comma) } else { amount.to_string() };
        easel.lay(*things, Thing::Good(good), Some(count));
    }
}

impl Easel<'_, '_> {
    fn lay(&mut self, things: Entity, thing: Thing, count: Option<String>) {
        let node = Node {
            width: px(CELL),
            height: px(CELL),
            padding: UiRect::all(px(8)),
            border_radius: BorderRadius::all(px(9)),
            ..default()
        };
        let cell = if thing.can_be_held() {
            let cell = button(&mut self.commands, things, Role::Raised);
            self.commands
                .entity(cell)
                .observe(move |_: On<Activate>, mut hand: ResMut<Hand>| thing.hold(&mut hand));
            cell
        } else {
            self.commands.spawn((Hovered::default(), ChildOf(things))).id()
        };
        self.commands.entity(cell).insert((thing, node));
        let picture = match thing {
            Thing::Tool(tool) => self.icons.tool(tool),
            Thing::Good(good) => self.icons.good(good),
        };
        let whole = Node { width: percent(100), height: percent(100), ..default() };
        self.commands.spawn((ImageNode::new(picture), whole, ChildOf(cell)));
        if let Some(count) = count {
            let text = count_in_corner(&mut self.commands, cell, &self.letters);
            self.commands.entity(text).insert(Text::new(count));
        }
    }
}

/// A number key puts the thing under the pointer in that place.
fn place_with_key(
    keys: Res<ButtonInput<KeyCode>>,
    things: Query<(&Thing, &Hovered)>,
    mut hand: ResMut<Hand>,
) {
    let pointed = things.iter().find(|(_, hovered)| hovered.get());
    if let (Some(place), Some((thing, _))) = (place_pressed(&keys), pointed) {
        hand.belt.choose(place);
        thing.hold(&mut hand);
    }
}

fn name_pointed(
    things: Query<(&Thing, &Hovered)>,
    speech: Res<Speech>,
    mut line: Single<&mut Text, With<Pointed>>,
) {
    let pointed = things.iter().find(|(_, hovered)| hovered.get());
    // A blank keeps the line as high as it is with words.
    let name = pointed.map_or_else(|| " ".to_owned(), |(thing, _)| thing.name(*speech));
    line.set_if_neq(Text(name));
}

/// Whole earths and tenths, as a person would write them in the language in use.
fn earths(units: u32, comma: char) -> String {
    let tenths = units * 10 / SPADE;
    if tenths.is_multiple_of(10) {
        (tenths / 10).to_string()
    } else {
        format!("{}{comma}{}", tenths / 10, tenths % 10)
    }
}

#[cfg(test)]
mod tests {
    use super::earths;
    use siltir_world::SPADE;

    #[test]
    fn earths_show_tenths_only_when_there_are_any() {
        assert_eq!(earths(SPADE * 3, '.'), "3");
        assert_eq!(earths(SPADE * 3 / 2, ','), "1,5");
        assert_eq!(earths(SPADE - 1, '.'), "0.9");
    }
}
