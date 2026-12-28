/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 02:18:22.722081
+ Revised: 	2026/12/28 11:19:19.366577
*/

//! The strip at the foot of the menus: a newer version on offer, its download, or what went wrong.
//! It is never shown while the world goes on, and a copy without a licence can
//! still be updated.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_language::Text as Words;
use siltir_ui_screen::button::worded;
use siltir_ui_screen::room::FootTaken;
use siltir_ui_screen::theme::{Letters, Role, Style, sheet};
use siltir_ui_shared::Stage;

use crate::plugin::{Press, Showing};
use crate::view::{Action, Banner};

/// How far the strip is from the edge of the screen.
const EDGE: f32 = 18.0;

#[derive(Component)]
struct Strip(Banner);

/// The sheet of the strip.
#[derive(Component)]
struct Sheet;

#[derive(Component)]
struct Sentence;

pub fn build(app: &mut App) {
    app.add_systems(Update, (renew, tell, show, take_the_foot).chain());
}

/// What a button of the updater says.
pub const fn label(action: Action) -> Words {
    match action {
        Action::CheckNow => Words::CheckNow,
        Action::SwitchAutomatic => Words::CheckAutomatically,
        Action::StopSkipping => Words::StopSkipping,
        Action::Install => Words::UpdateAndRestart,
        Action::RestartNow => Words::RestartNow,
        Action::Cancel => Words::Cancel,
        Action::Skip => Words::SkipVersion,
        Action::RemoveOldCopy => Words::RemoveOldCopy,
        Action::Hide => Words::Hide,
    }
}

/// One button of the updater. The first of a row is the one most people want.
pub fn press_button(
    commands: &mut Commands,
    row: Entity,
    letters: &Letters,
    (place, action): (usize, Action),
) {
    let wanted = matches!(action, Action::Install | Action::RestartNow | Action::RemoveOldCopy);
    let role = if place == 0 && wanted { Role::Accent } else { Role::Raised };
    let one = worded(commands, row, letters, (role, label(action)));
    commands.entity(one).observe(move |_: On<Activate>, mut presses: MessageWriter<Press>| {
        presses.write(Press(action));
    });
}

/// Lays the strip out again when it is about something else. A download's progress only changes
/// its sentence, so that a button never goes away under the pointer.
fn renew(
    mut commands: Commands,
    showing: Res<Showing>,
    letters: Res<Letters>,
    strips: Query<(Entity, &Strip)>,
) {
    let banner = showing.0.banner;
    if strips.iter().any(|(_, strip)| strip.0 == banner) {
        return;
    }
    strips.iter().for_each(|(strip, _)| commands.entity(strip).despawn());
    if banner == Banner::Hidden {
        return;
    }
    let foot = Node {
        position_type: PositionType::Absolute,
        bottom: px(EDGE),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let layer = (Strip(banner), foot, Pickable::IGNORE, GlobalZIndex(7), Visibility::Hidden);
    let foot = commands.spawn(layer).id();
    let node = Node {
        max_width: percent(80),
        padding: UiRect::axes(px(18), px(12)),
        column_gap: px(12),
        row_gap: px(10),
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let rim = Outline::new(px(2), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.35));
    let row = commands.spawn((Sheet, sheet(node), rim, ChildOf(foot))).id();
    let words = letters.style(Style::Strong, Role::Ink);
    commands.spawn((Sentence, Text::default(), words, ChildOf(row)));
    for wanted in banner.actions().iter().copied().enumerate() {
        press_button(&mut commands, row, &letters, wanted);
    }
}

fn tell(showing: Res<Showing>, mut sentences: Query<&mut Text, With<Sentence>>) {
    for mut sentence in &mut sentences {
        if sentence.0 != showing.0.banner_text {
            sentence.0.clone_from(&showing.0.banner_text);
        }
    }
}

/// The menus move up as far as the strip reaches.
fn take_the_foot(sheets: Query<&ComputedNode, With<Sheet>>, mut taken: ResMut<FootTaken>) {
    let heights = sheets.iter().map(|node| node.size().y * node.inverse_scale_factor());
    let height = heights.fold(0.0, f32::max);
    taken.set_if_neq(FootTaken(if height > 0.0 { height + EDGE } else { 0.0 }));
}

fn show(stage: Res<State<Stage>>, mut strips: Query<&mut Visibility, With<Strip>>) {
    let in_a_menu = matches!(stage.get(), Stage::Title | Stage::Paused | Stage::Locked);
    let sight = if in_a_menu { Visibility::Inherited } else { Visibility::Hidden };
    strips.iter_mut().for_each(|mut strip| {
        strip.set_if_neq(sight);
    });
}
