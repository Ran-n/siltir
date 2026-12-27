/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:52:09.595072
+ Revised: 	2026/12/28 00:20:43.417491
*/

//! Things laid out in rows to click on, in the bag and in a chest.

use crate::button::{button, count_in_corner};
use crate::icons::Icons;
use crate::theme::{Letters, Role, Style, sheet};
use crate::words::{Says, good_name, tool_name};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_language::{Language, Text as Words};
use siltir_realm::{Belongings, Deed, Good, Tool};
use siltir_ui_shared::{Do, Homeland, Me, OpenChest, Speech, Stage, thrown_amount};
use siltir_world::SPADE;

/// The width of one thing, and the space between two.
const CELL: f32 = 62.0;
const GAP: f32 = 6.0;
/// Nine things side by side, as on the belt.
const WIDTH: f32 = CELL * 9.0 + GAP * 8.0;

/// Where a heap of things is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heap {
    Bag,
    Chest,
}

/// The name of what a heap is in.
#[derive(Component)]
pub struct Heading(pub Heap);

/// The words beside that name.
#[derive(Component)]
pub struct Title(pub Heap);

/// The line that says what to do.
#[derive(Component)]
pub struct Hint(pub Heap);

#[derive(Component)]
struct Pointed(Heap);

/// One thing in a heap.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Tool(Tool),
    Good(Good),
}

/// Someone clicked on a thing.
#[derive(Message, Clone, Copy, Debug)]
pub struct Clicked {
    pub thing: Thing,
    pub heap: Heap,
}

impl Thing {
    fn name(self, speech: Speech) -> String {
        match self {
            Self::Tool(tool) => tool_name(speech, tool),
            Self::Good(good) => good_name(speech, good),
        }
    }
}

pub fn build(app: &mut App) {
    app.add_message::<Clicked>();
    app.add_systems(Update, name_pointed);
    let open = in_state(Stage::Packing).and_then(resource_exists::<Me>);
    app.add_systems(Update, throw_pointed.run_if(open));
}

/// A panel with a title, room for things, and what to do with them.
pub fn lay_out(
    commands: &mut Commands,
    parent: Entity,
    letters: &Letters,
    (heap, title, help): (Heap, Words, Words),
) -> Entity {
    let node = Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(20)),
        row_gap: px(10),
        ..default()
    };
    let panel = commands.spawn((sheet(node), ChildOf(parent))).id();
    let top = Node { justify_content: JustifyContent::SpaceBetween, ..default() };
    let top = commands.spawn((top, ChildOf(panel))).id();
    commands.spawn((
        Heading(heap),
        Says(title),
        letters.style(Style::Title, Role::Ink),
        ChildOf(top),
    ));
    let line = letters.style(Style::Strong, Role::Faint);
    commands.spawn((Title(heap), Text::default(), line, ChildOf(top)));
    let rows = Node {
        width: px(WIDTH),
        min_height: px(CELL),
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(GAP),
        row_gap: px(GAP),
        ..default()
    };
    commands.spawn((heap, rows, ChildOf(panel)));
    let line = letters.style(Style::Strong, Role::Ink);
    commands.spawn((Pointed(heap), Text::default(), line, ChildOf(panel)));
    let narrow = Node { max_width: px(WIDTH), ..default() };
    let small = letters.style(Style::Small, Role::Faint);
    commands.spawn((Hint(heap), Says(help), small, narrow, ChildOf(panel)));
    panel
}

/// The means to draw things.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Easel<'w, 's> {
    pub commands: Commands<'w, 's>,
    letters: Res<'w, Letters>,
    icons: Res<'w, Icons>,
    speech: Res<'w, Speech>,
}

/// How a thing answers to a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

impl Easel<'_, '_> {
    /// Takes everything out of a heap on the screen.
    pub fn clear(&mut self, place: Entity) {
        self.commands.entity(place).despawn_related::<Children>();
    }

    /// Lays out everything that can be carried and stored.
    pub fn lay_goods(
        &mut self,
        place: (Entity, Heap),
        own: &Belongings,
        answer: impl Fn(Good) -> Answer,
    ) {
        let comma = if self.speech.0 == Language::English { '.' } else { ',' };
        for (good, amount) in own.goods() {
            let is_earth = matches!(good, Good::Earth(_));
            let count = if is_earth { earths(amount, comma) } else { amount.to_string() };
            self.lay(place, (Thing::Good(good), answer(good)), Some(count));
        }
    }

    /// Lays out one thing.
    pub fn lay(
        &mut self,
        (place, heap): (Entity, Heap),
        (thing, answer): (Thing, Answer),
        count: Option<String>,
    ) {
        let node = Node {
            width: px(CELL),
            height: px(CELL),
            padding: UiRect::all(px(8)),
            border_radius: BorderRadius::all(px(9)),
            ..default()
        };
        let cell = if answer == Answer::Yes {
            let cell = button(&mut self.commands, place, Role::Raised);
            self.commands.entity(cell).observe(
                move |_: On<Activate>, mut clicked: MessageWriter<Clicked>| {
                    clicked.write(Clicked { thing, heap });
                },
            );
            cell
        } else {
            self.commands.spawn((Hovered::default(), ChildOf(place))).id()
        };
        self.commands.entity(cell).insert((thing, LiesIn(heap), node));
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

/// Marks which heap a thing lies in.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct LiesIn(Heap);

fn name_pointed(
    things: Query<(&Thing, &LiesIn, &Hovered)>,
    speech: Res<Speech>,
    mut lines: Query<(&Pointed, &mut Text)>,
) {
    for (line, mut text) in &mut lines {
        let pointed = things.iter().find(|(_, heap, over)| heap.0 == line.0 && over.get());
        // A blank keeps the line as high as it is with words.
        let name = pointed.map_or_else(|| " ".to_owned(), |(thing, ..)| thing.name(*speech));
        text.set_if_neq(Text(name));
    }
}

/// The throwing key works on whatever is pointed at, in a chest as well.
fn throw_pointed(
    keys: Res<ButtonInput<KeyCode>>,
    things: Query<(&Thing, &LiesIn, &Hovered)>,
    from: (Res<Homeland>, Res<Me>, Res<OpenChest>),
    mut asked: MessageWriter<Do>,
) {
    let (homeland, me, chest) = from;
    let pointed = things.iter().find(|(.., over)| over.get());
    let Some((Thing::Good(good), heap, _)) = pointed else { return };
    let Some(mut amount) = thrown_amount(&keys, *good) else { return };
    if heap.0 == Heap::Chest {
        // Only what comes out of the chest is thrown, and not what is in the bag as well.
        let Some(place) = chest.0 else { return };
        amount = homeland.0.chests.inside(place).map_or(0, |all| all.amount(*good)).min(amount);
        asked.write(Do(Deed::Withdraw(place, *good, amount)));
    }
    asked.write(Do(Deed::Throw(*good, amount, me.throwing())));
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
