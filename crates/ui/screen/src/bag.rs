/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:44:13.743127
+ Revised: 	2026/12/28 11:19:18.719451
*/

//! The bag behind E: everything a player has, to choose what goes on the belt.

use crate::button::whole_screen;
use crate::heap::{Answer, Clicked, Easel, Heap, Thing, lay_out as lay_out_heap};
use crate::theme::Letters;
use bevy::input::common_conditions::input_just_pressed;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use siltir_building::Piece;
use siltir_language::Text as Words;
use siltir_realm::{Belongings, Good, Tool};
use siltir_ui_shared::{Hand, Me, OpenChest, Speech, Stage, place_pressed};

/// Everything that is open over the world: the bag, and over it the chest.
#[derive(Component)]
pub struct Lid;

pub fn build(app: &mut App) {
    app.add_systems(Startup, lay_out);
    app.add_systems(Update, open_or_close.run_if(input_just_pressed(KeyCode::KeyE)));
    app.add_systems(Update, show);
    let open = in_state(Stage::Packing).and_then(resource_exists::<Me>);
    app.add_systems(Update, (fill, place_with_key, place_with_click).chain().run_if(open));
}

fn lay_out(mut commands: Commands, letters: Res<Letters>) {
    // The belt at the bottom stays in sight, because that is where things go.
    let layer = Node {
        flex_direction: FlexDirection::ColumnReverse,
        padding: UiRect::bottom(px(170)),
        row_gap: px(10),
        ..whole_screen()
    };
    let lid = commands.spawn((Lid, layer, Visibility::Hidden, GlobalZIndex(2))).id();
    lay_out_heap(&mut commands, lid, &letters, (Heap::Bag, Words::Bag, Words::HelpBag));
}

fn open_or_close(stage: Res<State<Stage>>, mut next: ResMut<NextState<Stage>>) {
    match stage.get() {
        Stage::Playing => next.set(Stage::Packing),
        Stage::Packing => next.set(Stage::Playing),
        Stage::Title | Stage::Growing | Stage::Paused | Stage::Locked => {}
    }
}

fn show(stage: Res<State<Stage>>, mut lid: Single<&mut Visibility, With<Lid>>) {
    let open = *stage.get() == Stage::Packing;
    lid.set_if_neq(if open { Visibility::Inherited } else { Visibility::Hidden });
}

fn fill(
    shown: (Res<Me>, Res<OpenChest>, Res<Speech>),
    heaps: Query<(Entity, &Heap)>,
    mut last: Local<Option<(Belongings, bool)>>,
    mut easel: Easel,
) {
    let (me, chest, speech) = shown;
    let Some((place, heap)) = heaps.iter().find(|(_, heap)| **heap == Heap::Bag) else { return };
    let now = (me.belongings.clone(), chest.0.is_some());
    if last.as_ref() == Some(&now) && !speech.is_changed() {
        return;
    }
    let beside_chest = now.1;
    *last = Some(now);
    easel.clear(place);
    if beside_chest {
        // Only what can be stored matters beside a chest, and all of it can.
        easel.lay_goods((place, *heap), &me.belongings, |_| Answer::Yes);
        return;
    }
    for tool in Tool::OWNED {
        easel.lay((place, *heap), (Thing::Tool(tool), Answer::Yes), None);
    }
    for piece in Piece::every() {
        let count = me.belongings.possible(piece).to_string();
        let thing = Thing::Tool(Tool::Piece(piece));
        easel.lay((place, *heap), (thing, Answer::Yes), Some(count));
    }
    let answer = |good: Good| if good.tool().is_some() { Answer::Yes } else { Answer::No };
    easel.lay_goods((place, *heap), &me.belongings, answer);
}

/// Puts a thing in the chosen place of the belt, if it can be held.
fn hold(thing: Thing, hand: &mut Hand) {
    match thing {
        Thing::Tool(tool) => hand.belt.put(tool),
        // Earth is not held itself: the spade puts it down.
        Thing::Good(Good::Earth(ground)) => {
            hand.ground = ground;
            hand.belt.take(Tool::Spade);
        }
        Thing::Good(good) => {
            if let Some(tool) = good.tool() {
                hand.belt.put(tool);
            }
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
        hold(*thing, &mut hand);
    }
}

fn place_with_click(
    mut clicked: MessageReader<Clicked>,
    chest: Res<OpenChest>,
    mut hand: ResMut<Hand>,
) {
    for click in clicked.read().filter(|_| chest.0.is_none()) {
        hold(click.thing, &mut hand);
    }
}
