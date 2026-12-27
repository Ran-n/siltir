/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:52:09.281875
+ Revised: 	2026/12/28 00:20:43.352456
*/

//! An open chest, over the bag. A click moves things from one to the other.

use crate::bag::Lid;
use crate::heap::{
    Answer, Clicked, Easel, Heading, Heap, Hint, Thing, Title, lay_out as lay_out_heap,
};
use crate::theme::Letters;
use crate::words::{Says, piece_name};
use bevy::prelude::*;
use siltir_language::Text as Words;
use siltir_realm::chests::room_of;
use siltir_realm::{Belongings, Deed};
use siltir_ui_shared::{Do, Homeland, Me, OpenChest, Speech, Stage};

#[derive(Component)]
struct Panel;

pub fn build(app: &mut App) {
    app.add_systems(PostStartup, lay_out);
    app.add_systems(Update, show);
    let open = in_state(Stage::Packing).and_then(resource_exists::<Me>);
    app.add_systems(Update, (move_clicked, fill, tell_room).run_if(open));
}

fn lay_out(mut commands: Commands, letters: Res<Letters>, lid: Single<Entity, With<Lid>>) {
    let words = (Heap::Chest, Words::Chest, Words::HelpChest);
    let panel = lay_out_heap(&mut commands, *lid, &letters, words);
    commands.entity(panel).insert(Panel);
}

fn show(
    chest: Res<OpenChest>,
    mut panel: Single<&mut Node, With<Panel>>,
    mut hints: Query<(&Hint, &mut Node), Without<Panel>>,
) {
    let shown = |is_shown: bool| if is_shown { Display::Flex } else { Display::None };
    let is_open = chest.0.is_some();
    if panel.display != shown(is_open) {
        panel.display = shown(is_open);
    }
    // One hint is enough for both, and that of the bag alone would be wrong beside a chest.
    for (_, mut node) in hints.iter_mut().filter(|(hint, _)| hint.0 == Heap::Bag) {
        if node.display != shown(!is_open) {
            node.display = shown(!is_open);
        }
    }
}

fn move_clicked(
    mut clicked: MessageReader<Clicked>,
    chest: Res<OpenChest>,
    keys: Res<ButtonInput<KeyCode>>,
    mut asked: MessageWriter<Do>,
) {
    let single = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for Clicked { thing, heap } in clicked.read() {
        let (Some(place), Thing::Good(good)) = (chest.0, *thing) else { continue };
        let amount = if single { good.one() } else { u32::MAX };
        asked.write(Do(match heap {
            Heap::Bag => Deed::Store(place, good, amount),
            Heap::Chest => Deed::Withdraw(place, good, amount),
        }));
    }
}

/// What is in the open chest. An empty one is not listed anywhere, so it looks like none.
fn inside(homeland: &Homeland, chest: OpenChest) -> Belongings {
    chest.0.and_then(|place| homeland.0.chests.inside(place)).cloned().unwrap_or_default()
}

fn fill(
    shown: (Res<Homeland>, Res<OpenChest>, Res<Speech>),
    heaps: Query<(Entity, &Heap)>,
    mut last: Local<Option<Belongings>>,
    mut easel: Easel,
) {
    let (homeland, chest, speech) = shown;
    let Some((place, heap)) = heaps.iter().find(|(_, heap)| **heap == Heap::Chest) else { return };
    let now = inside(&homeland, *chest);
    if last.as_ref() == Some(&now) && !speech.is_changed() {
        return;
    }
    easel.clear(place);
    easel.lay_goods((place, *heap), &now, |_| Answer::Yes);
    *last = Some(now);
}

fn tell_room(
    shown: (Res<Homeland>, Res<OpenChest>, Res<Speech>),
    mut titles: Query<(&Title, &mut Text)>,
    mut names: Query<(&Heading, &mut Says)>,
) {
    let (homeland, chest, speech) = shown;
    let built = chest.0.and_then(|place| homeland.0.builds.holding(place));
    let Some((piece, room)) =
        built.and_then(|(_, built)| Some((built.piece, room_of(built.piece)?)))
    else {
        return;
    };
    for (_, mut says) in names.iter_mut().filter(|(name, _)| name.0 == Heap::Chest) {
        says.set_if_neq(Says(piece_name(piece)));
    }
    let size = inside(&homeland, *chest).size().to_string();
    for (_, mut text) in titles.iter_mut().filter(|(title, _)| title.0 == Heap::Chest) {
        let said = speech.say_with(Words::FullBy, &[&size, &room.to_string()]);
        text.set_if_neq(Text(said));
    }
}
