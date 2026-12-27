/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.618670
+ Revised: 	2026/12/27 19:49:22.618670
*/

//! The choice between the realistic and the cartoon look.

use crate::button::{Rest, worded};
use crate::theme::{Letters, Role, Style, Written};
use crate::words::Says;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_language::Text as Words;
use siltir_ui_shared::Look;

#[derive(Component)]
struct Choice(Look);

pub fn build(app: &mut App) {
    app.add_systems(Update, show_choice);
}

/// Lays out one button for each look, side by side under their heading.
pub fn lay_out(commands: &mut Commands, parent: Entity, letters: &Letters) {
    let node = Node { flex_direction: FlexDirection::Column, row_gap: px(6), ..default() };
    let all = commands.spawn((node, ChildOf(parent))).id();
    commands.spawn((Says(Words::Look), letters.style(Style::Small, Role::Faint), ChildOf(all)));
    let row = commands.spawn((Node { column_gap: px(8), ..default() }, ChildOf(all))).id();
    for look in Look::ALL {
        let words = look.choose(Words::LookRealistic, Words::LookCartoon);
        let one = worded(commands, row, letters, (Role::Raised, words));
        commands.entity(one).insert(Choice(look)).entry::<Node>().and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = px(0);
        });
        commands.entity(one).observe(move |_: On<Activate>, mut now: ResMut<Look>| {
            now.set_if_neq(look);
        });
    }
}

fn show_choice(
    look: Res<Look>,
    fresh: Query<(), Added<Choice>>,
    mut choices: Query<(&Choice, &mut Rest, &Children)>,
    mut words: Query<&mut Written>,
) {
    if !look.is_changed() && fresh.is_empty() {
        return;
    }
    for (choice, mut rest, children) in &mut choices {
        let chosen = choice.0 == *look;
        let (paper, ink) =
            if chosen { (Role::Accent, Role::AccentInk) } else { (Role::Raised, Role::Ink) };
        rest.0 = paper;
        for child in children {
            if let Ok(mut written) = words.get_mut(*child) {
                written.0 = ink;
            }
        }
    }
}
