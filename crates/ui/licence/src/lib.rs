/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:20.375211
+ Revised: 	2026/12/28 18:00:31.549539
*/

//! The licence on the player's side. [`Licensing`] asks the server on threads of its own and says in
//! [`Seen`] where the licence stands; [`lock`] keeps the game on [`Stage::Locked`] while it doesn't
//! hold; [`card`] is the screen that asks for a key; and [`left`] shows what is left of the trial. Without a [`Licensing`] nothing is locked,
//! which is how tests and the picture tool run.
//!
//! [`Stage::Locked`]: siltir_ui_shared::Stage::Locked

mod card;
mod left;
mod licensing;
mod lock;
mod section;

pub mod words;

pub use card::{KeyField, KeyPage};
pub use licensing::{Ask, Checks, Licensing, Seen, Trial};
pub use lock::KeyWanted;
pub use section::lay_out as lay_out_section;

use bevy::prelude::*;

/// The lock, the screen that asks for a key and, with a [`Licensing`], what is behind both.
pub struct LicencePlugin;

impl Plugin for LicencePlugin {
    fn build(&self, app: &mut App) {
        licensing::build(app);
        lock::build(app);
        card::build(app);
        left::build(app);
    }
}
