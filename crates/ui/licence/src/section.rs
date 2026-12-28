/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:20.671022
+ Revised: 	2026/12/28 18:00:31.641296
*/

//! The licence on the page about the game, which holds what other programs have in their settings.

use crate::left::key_door;
use crate::licensing::{Ask, Seen, Trial};
use crate::words;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_language::Text as Words;
use siltir_ui_screen::button::{Usable, worded};
use siltir_ui_screen::theme::{Letters, Role, Style};
use siltir_ui_screen::words::Says;
use siltir_ui_shared::Speech;

/// What the button that asks the server says: a trial that could not begin is tried again.
pub fn check_words(seen: &Seen) -> Words {
    let waits = matches!(seen.trial, Some(Trial::Starting | Trial::NotStarted));
    if waits { Words::LicenceTryAgain } else { Words::LicenceCheck }
}

/// Lays out where the licence stands, if there is anything to say of it.
pub fn lay_out(
    commands: &mut Commands,
    parent: Entity,
    (letters, speech): (&Letters, Speech),
    seen: &Seen,
) {
    let left = if let Some(Trial::Left(minutes)) = seen.trial { Some(minutes) } else { None };
    if seen.standing.is_none() && seen.said.is_none() && left.is_none() {
        return;
    }
    let node = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(16),
        ..default()
    };
    let row = commands.spawn((node, ChildOf(parent))).id();
    let node = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        flex_grow: 1.0,
        flex_basis: px(0),
        ..default()
    };
    let part = commands.spawn((node, ChildOf(row))).id();
    commands.spawn((Says(Words::Licence), letters.style(Style::Strong, Role::Ink), ChildOf(part)));
    let mut write = |(style, role): (Style, Role), text: String| {
        commands.spawn((Text::new(text), letters.style(style, role), ChildOf(part)));
    };
    if let Some(standing) = &seen.standing {
        write((Style::Body, Role::Ink), words::summary(speech, standing));
        let role = if standing.soon { Role::Danger } else { Role::Faint };
        write((Style::Small, role), words::offline(speech, standing));
    }
    if let Some(minutes) = left {
        write((Style::Body, Role::Ink), words::trial_left(speech, minutes));
    }
    if let Some(notice) = &seen.said {
        let role = if notice.is_problem() { Role::Danger } else { Role::Ink };
        write((Style::Small, role), words::notice(speech, notice));
    }
    if left.is_some() {
        key_door(commands, row, letters);
    } else if seen.can_check {
        check_button(commands, row, letters, seen);
    }
}

fn check_button(commands: &mut Commands, row: Entity, letters: &Letters, seen: &Seen) {
    let one = worded(commands, row, letters, (Role::Raised, check_words(seen)));
    commands.entity(one).insert(Usable { now: !seen.busy, rest: Role::Raised }).observe(
        |_: On<Activate>, mut asked: MessageWriter<Ask>| {
            asked.write(Ask::Check);
        },
    );
}
