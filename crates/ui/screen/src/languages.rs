/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.463505
+ Revised: 	2026/12/28 19:51:10.759577
*/

//! The flag that opens the list of languages.

use crate::button::button;
use crate::icons::Icons;
use crate::theme::{Fill, Letters, Role, Style, sheet};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_language::Language;
use siltir_ui_shared::{ListOpen, Speech};

const FLAG: Vec2 = Vec2::new(36.0, 24.0);

/// The list that opens under a flag.
#[derive(Component)]
pub struct LanguageList;

/// The button that opens a list.
#[derive(Component)]
struct Opener;

/// Shows the flag of the language in use.
#[derive(Component)]
struct FlagInUse;

/// Shows the name of the language in use.
#[derive(Component)]
struct NameInUse;

/// The mark beside the language in use.
#[derive(Component)]
struct Tick(Language);

/// How much room there is for the button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shows {
    /// Only the flag, for a corner of the screen. The list hangs under it.
    Flag,
    /// The flag and the language's own name.
    FlagAndName,
}

pub fn build(app: &mut App) {
    app.add_systems(Update, show_language);
    // After everything that Escape does elsewhere, so that one press closes only the list.
    app.add_systems(
        PostUpdate,
        (close_with_escape.run_if(|open: Res<ListOpen>| open.0), note).chain(),
    );
    app.add_observer(close_when_pressed_beside);
}

fn flag(commands: &mut Commands, parent: Entity, picture: Handle<Image>) -> Entity {
    let node = Node { width: px(FLAG.x), height: px(FLAG.y), ..default() };
    let rim = Outline::new(px(1), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.35));
    commands.spawn((ImageNode::new(picture), node, rim, ChildOf(parent))).id()
}

/// Lays out the flag button and its list, which stays closed until it is asked for.
pub fn lay_out(
    commands: &mut Commands,
    parent: Entity,
    (letters, icons): (&Letters, &Icons),
    shows: Shows,
) {
    let open = button(commands, parent, Role::Raised);
    commands.entity(open).insert(Opener);
    let picture = flag(commands, open, Handle::default());
    commands.entity(picture).insert(FlagInUse);
    if shows == Shows::FlagAndName {
        let words = letters.style(Style::Strong, Role::Ink);
        commands.spawn((NameInUse, Text::default(), words, ChildOf(open)));
    }
    let node = Node {
        display: Display::None,
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        padding: UiRect::all(px(8)),
        ..default()
    };
    let list = commands.spawn((LanguageList, sheet(node), ChildOf(parent))).id();
    commands.entity(open).observe(move |_: On<Activate>, mut nodes: Query<&mut Node>| {
        if let Ok(mut list) = nodes.get_mut(list) {
            list.display =
                if list.display == Display::None { Display::Flex } else { Display::None };
        }
    });
    for language in Language::ALL {
        one(commands, list, (letters, icons), language);
    }
}

fn one(
    commands: &mut Commands,
    list: Entity,
    (letters, icons): (&Letters, &Icons),
    language: Language,
) {
    let one = button(commands, list, Role::Raised);
    flag(commands, one, icons.flags.get(&language).cloned().unwrap_or_default());
    let words = letters.style(Style::Body, Role::Ink);
    commands.spawn((Text::new(language.own_name()), words, ChildOf(one)));
    let mark = Node { width: px(9), height: px(9), border_radius: BorderRadius::MAX, ..default() };
    let mark = (Tick(language), mark, Fill(Role::Accent), BackgroundColor(Color::NONE));
    commands.spawn((mark, ChildOf(one)));
    commands.entity(one).observe(
        move |_: On<Activate>, mut speech: ResMut<Speech>, mut nodes: Query<&mut Node>| {
            // Also when it is shown already: whoever presses it wants to keep it.
            *speech = Speech(language);
            if let Ok(mut list) = nodes.get_mut(list) {
                list.display = Display::None;
            }
        },
    );
}

fn close_with_escape(keys: Res<ButtonInput<KeyCode>>, lists: Lists) {
    if keys.just_pressed(KeyCode::Escape) {
        close(lists);
    }
}

fn note(lists: Query<&Node, With<LanguageList>>, mut open: ResMut<ListOpen>) {
    open.set_if_neq(ListOpen(lists.iter().any(|list| list.display != Display::None)));
}

/// A press anywhere but on the list or its flag closes it.
fn close_when_pressed_beside(
    press: On<PointerPress>,
    parents: Query<&ChildOf>,
    parts: Query<(), Part>,
    lists: Lists,
) {
    let on = press.original_event_target();
    let is_part = |one: Entity| parts.contains(one);
    if !is_part(on) && !parents.iter_ancestors(on).any(is_part) {
        close(lists);
    }
}

/// A list, or the flag that opens it.
type Part = Or<(With<LanguageList>, With<Opener>)>;
type Lists<'w, 's> = Query<'w, 's, &'static mut Node, With<LanguageList>>;

/// Closes every open list.
pub fn close(mut lists: Lists) {
    for mut list in lists.iter_mut().filter(|list| list.display != Display::None) {
        list.display = Display::None;
    }
}

type Fresh = Or<(Added<FlagInUse>, Added<Tick>)>;
/// The names and the ticks of the language in use.
type Marks<'w, 's> = (
    Query<'w, 's, &'static mut Text, With<NameInUse>>,
    Query<'w, 's, (&'static Tick, &'static mut Visibility)>,
);

fn show_language(
    shown: (Res<Speech>, Res<Icons>),
    fresh: Query<(), Fresh>,
    mut pictures: Query<&mut ImageNode, With<FlagInUse>>,
    mut marks: Marks,
) {
    let (speech, icons) = shown;
    if !speech.is_changed() && fresh.is_empty() {
        return;
    }
    for mut picture in &mut pictures {
        picture.image = icons.flags.get(&speech.0).cloned().unwrap_or_default();
    }
    for mut name in &mut marks.0 {
        speech.0.own_name().clone_into(&mut name.0);
    }
    for (tick, mut sight) in &mut marks.1 {
        *sight = if tick.0 == speech.0 { Visibility::Inherited } else { Visibility::Hidden };
    }
}
