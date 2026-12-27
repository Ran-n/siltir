/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.494729
+ Revised: 	2026/12/28 00:20:43.970131
*/

//! What the player holds.

use bevy::prelude::*;
pub use siltir_realm::Tool;
use siltir_realm::{Belongings, Belt, Good};
use siltir_world::Ground;

/// What is on the belt, and the kind of ground the spade puts down.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hand {
    pub belt: Belt,
    pub ground: Ground,
}

impl Hand {
    /// What is in the hand.
    #[must_use]
    pub const fn tool(&self) -> Tool {
        self.belt.tool()
    }

    /// What a tool uses up, if it uses up anything.
    #[must_use]
    pub const fn uses(&self, tool: Tool) -> Option<Good> {
        match tool {
            Tool::Spade => Some(Good::Earth(self.ground.once_dug())),
            Tool::Seeds(crop) => Some(Good::Seeds(crop)),
            Tool::Find(find) => Some(Good::Find(find)),
            // A piece can use up more than one kind of thing.
            Tool::Piece(_) | Tool::Rake | Tool::Hoe | Tool::WateringCan | Tool::Axe => None,
        }
    }

    /// How many times a tool can still be used, if it uses up anything.
    #[must_use]
    pub fn left(&self, tool: Tool, own: &Belongings) -> Option<u32> {
        match tool {
            Tool::Piece(piece) => Some(own.possible(piece)),
            _ => self.uses(tool).map(|good| own.whole(good)),
        }
    }
}

/// How much of something the throwing key asks to throw: one, or all of it with Ctrl.
#[must_use]
pub fn thrown_amount(keys: &ButtonInput<KeyCode>, good: Good) -> Option<u32> {
    let all = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let amount = if all { u32::MAX } else { good.one() };
    keys.just_pressed(KeyCode::KeyQ).then_some(amount)
}

/// The place on the belt whose key was just pressed, from 0.
#[must_use]
pub fn place_pressed(keys: &ButtonInput<KeyCode>) -> Option<usize> {
    const NUMBERS: [KeyCode; siltir_realm::belt::PLACES] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    NUMBERS.iter().position(|key| keys.just_pressed(*key))
}
