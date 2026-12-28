/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.923882
+ Revised: 	2026/12/28 11:19:18.785324
*/

//! Buttons, and the layers they lie on.

use crate::theme::{Fill, Letters, Role, Style, Theme, Written};
use crate::words::Says;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::{Activate, Button};
use siltir_language::Text as Words;
use siltir_ui_shared::AboutOpen;

/// What a button is coloured with when nobody points at it.
#[derive(Component, Clone, Copy)]
pub struct Rest(pub Role);

/// Whether a button that says something can be pressed now. It is faint while it can't.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usable {
    pub now: bool,
    /// What it is coloured with while it can.
    pub rest: Role,
}

pub fn build(app: &mut App) {
    app.add_systems(Update, (show_usable, colour_buttons).chain());
}

/// A layer over the whole screen with its content in the middle.
#[must_use]
pub fn whole_screen() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

/// A button without anything on it.
pub fn button(commands: &mut Commands, parent: Entity, rest: Role) -> Entity {
    let node = Node {
        min_height: px(48),
        padding: UiRect::axes(px(16), px(9)),
        column_gap: px(12),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(9)),
        ..default()
    };
    let look = (Rest(rest), Fill(rest), BackgroundColor(Color::NONE));
    commands.spawn((Button, Hovered::default(), node, look, ChildOf(parent))).id()
}

/// A number in the lower right corner of a picture, on a ground of its own so that it can be read
/// over any picture. The answer is the text.
pub fn count_in_corner(commands: &mut Commands, parent: Entity, letters: &Letters) -> Entity {
    let corner = Node {
        position_type: PositionType::Absolute,
        right: px(1),
        bottom: px(1),
        padding: UiRect::axes(px(3), Val::ZERO),
        border_radius: BorderRadius::all(px(5)),
        ..default()
    };
    let ground = (Fill(Role::Raised), BackgroundColor(Color::NONE), Pickable::IGNORE);
    let corner = commands.spawn((corner, ground, ChildOf(parent))).id();
    let ink = letters.style(Style::Strong, Role::Ink);
    commands.spawn((Text::default(), ink, Pickable::IGNORE, ChildOf(corner))).id()
}

/// The colour of the words on a button.
const fn ink_on(rest: Role) -> Role {
    if matches!(rest, Role::Accent) { Role::AccentInk } else { Role::Ink }
}

/// A button that says something.
pub fn worded(
    commands: &mut Commands,
    parent: Entity,
    letters: &Letters,
    (rest, words): (Role, Words),
) -> Entity {
    let one = button(commands, parent, rest);
    commands.spawn((Says(words), letters.style(Style::Strong, ink_on(rest)), ChildOf(one)));
    one
}

/// The button that opens the page about the game.
pub fn about_door(commands: &mut Commands, parent: Entity, letters: &Letters) -> Entity {
    let one = worded(commands, parent, letters, (Role::Raised, Words::About));
    commands.entity(one).observe(|_: On<Activate>, mut open: ResMut<AboutOpen>| {
        open.0 = true;
    });
    one
}

type Turned<'w, 's> =
    Query<'w, 's, (Entity, &'static Usable, &'static mut Rest, &'static Children), Changed<Usable>>;

fn show_usable(mut buttons: Turned, mut words: Query<&mut Written>, mut commands: Commands) {
    for (one, usable, mut rest, children) in &mut buttons {
        let ink = if usable.now {
            rest.0 = usable.rest;
            commands.entity(one).remove::<InteractionDisabled>();
            ink_on(usable.rest)
        } else {
            rest.0 = Role::Raised;
            commands.entity(one).insert(InteractionDisabled);
            Role::Faint
        };
        for child in children {
            if let Ok(mut written) = words.get_mut(*child) {
                written.0 = ink;
            }
        }
    }
}

type Touched = Or<(Changed<Hovered>, Changed<Rest>)>;

fn colour_buttons(
    theme: Res<Theme>,
    mut buttons: Query<(&Rest, &Hovered, &mut Fill, &mut BackgroundColor), Touched>,
) {
    for (rest, hovered, mut fill, mut colour) in &mut buttons {
        fill.0 = rest.0;
        let plain = theme.role(rest.0);
        let pointed = plain.mix(&theme.ink, 0.16);
        colour.0 = if hovered.get() { pointed } else { plain };
    }
}
