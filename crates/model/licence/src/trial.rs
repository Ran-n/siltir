/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:15:28.292442
+ Revised: 	2026/12/28 16:15:28.292442
*/

//! How much of the trial is left. Clavren's client counts it, only while the game is open.

use clavren_client::{Outcome, TRIAL_WARNING};

/// With this many minutes left the player is told that the trial is about to end.
pub const LAST_MINUTES: u64 = TRIAL_WARNING.as_secs() / 60;

/// The minutes left of a trial that is running, rounded up.
#[must_use]
pub fn minutes_left(status: &Outcome) -> Option<u64> {
    let Outcome::Trial { remaining, .. } = status else { return None };
    Some(remaining.as_secs().div_ceil(60).max(1))
}
