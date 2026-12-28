/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:18:49.511800
+ Revised: 	2026/12/28 18:52:13.837681
*/

//! What is left of the trial: beside the menus, never over a world that goes on, and once in words when
//! it is about to end.

use crate::licensing::{Seen, Trial};
use crate::lock::KeyWanted;
use crate::words;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_language::Text as Words;
use siltir_licence::LAST_MINUTES;
use siltir_ui_screen::Announce;
use siltir_ui_screen::button::worded;
use siltir_ui_screen::theme::{Letters, Role, Style, sheet};
use siltir_ui_shared::{AboutOpen, Speech, Stage};

/// How far it is from the edges of the screen.
const EDGE: f32 = 18.0;
/// In a world the hour is in the corner, and this comes below it.
const BELOW_THE_HOUR: f32 = 76.0;

#[derive(Component)]
struct Corner;

#[derive(Component)]
struct Sentence;

pub fn build(app: &mut App) {
    app.add_systems(Update, (show, warn));
}

/// The button that opens the licence screen while the trial still runs.
pub fn key_door(commands: &mut Commands, parent: Entity, letters: &Letters) {
    let one = worded(commands, parent, letters, (Role::Raised, Words::LicenceEnterKey));
    commands.entity(one).observe(
        |_: On<Activate>, mut wanted: ResMut<KeyWanted>, mut about: ResMut<AboutOpen>| {
            wanted.0 = true;
            about.0 = false;
        },
    );
}

type Corners<'w, 's> = Query<'w, 's, (Entity, &'static mut Node), With<Corner>>;

fn show(
    (seen, stage): (Res<Seen>, Res<State<Stage>>),
    (letters, speech): (Res<Letters>, Res<Speech>),
    (mut corners, mut sentences): (Corners, Query<&mut Text, With<Sentence>>),
    mut commands: Commands,
) {
    let top = match stage.get() {
        Stage::Title => Some(EDGE),
        Stage::Paused => Some(BELOW_THE_HOUR),
        _ => None,
    };
    let (Some(Trial::Left(minutes)), Some(top)) = (seen.trial, top) else {
        corners.iter().for_each(|(corner, _)| commands.entity(corner).despawn());
        return;
    };
    let text = words::trial_left(*speech, minutes);
    if corners.is_empty() {
        lay_out(&mut commands, &letters, (text, top));
        return;
    }
    // Only the words change while it stays, so that the button never goes away under the pointer.
    for (_, mut node) in &mut corners {
        if node.top != px(top) {
            node.top = px(top);
        }
    }
    for mut sentence in &mut sentences {
        if sentence.0 != text {
            sentence.0.clone_from(&text);
        }
    }
}

fn lay_out(commands: &mut Commands, letters: &Letters, (text, top): (String, f32)) {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(EDGE),
        top: px(top),
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        padding: UiRect::axes(px(16), px(12)),
        ..default()
    };
    // Over the menus, and under the page about the game.
    let corner = commands.spawn((Corner, sheet(node), GlobalZIndex(5))).id();
    let words = letters.style(Style::Strong, Role::Ink);
    commands.spawn((Sentence, Text::new(text), words, ChildOf(corner)));
    key_door(commands, corner, letters);
}

/// Says once that the trial is about to end, also in a game opened that late.
fn warn(
    seen: Res<Seen>,
    speech: Res<Speech>,
    mut announce: MessageWriter<Announce>,
    mut warned: Local<bool>,
) {
    let last = match seen.trial {
        Some(Trial::Left(minutes)) if minutes <= LAST_MINUTES => Some(minutes),
        _ => None,
    };
    if let Some(minutes) = last.filter(|_| !*warned) {
        announce.write(Announce(words::trial_warning(*speech, minutes)));
    }
    *warned = last.is_some();
}
