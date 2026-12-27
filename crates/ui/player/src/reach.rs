/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 23:39:57.702717
+ Revised: 	2026/12/28 00:20:44.711942
*/

//! Throws things away, and picks up what lies loose at the feet.

use crate::Step;
use bevy::prelude::*;
use siltir_realm::Deed;
use siltir_ui_shared::{Do, Hand, Homeland, Me, Stage, thrown_amount, world_goes_on};

pub fn build(app: &mut App) {
    let throw = throw.run_if(in_state(Stage::Playing));
    app.add_systems(Update, (throw, collect.run_if(world_goes_on)).chain().in_set(Step::Work));
}

fn throw(
    keys: Res<ButtonInput<KeyCode>>,
    hand: Res<Hand>,
    me: Res<Me>,
    mut asked: MessageWriter<Do>,
) {
    let held = hand.uses(hand.tool());
    if let Some((good, amount)) = held.and_then(|good| Some((good, thrown_amount(&keys, good)?))) {
        asked.write(Do(Deed::Throw(good, amount, me.throwing())));
    }
}

fn collect(homeland: Res<Homeland>, me: Res<Me>, mut asked: MessageWriter<Do>) {
    if homeland.0.loose.is_in_reach(me.body.feet) {
        asked.write(Do(Deed::Collect(me.body.feet)));
    }
}
