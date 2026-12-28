/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:19.778722
+ Revised: 	2026/12/28 11:19:19.778722
*/

//! Where a licence that holds stands.

use crate::notice::local_day;
use clavren_client::Outcome;
use jiff::civil::Date;
use jiff::{SignedDuration, Timestamp};

/// From this long before the days without internet run out, the player is asked to connect.
const SOON: SignedDuration = SignedDuration::from_hours(5 * 24);

/// A licence that holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// Whether it is a licence for trying the game out.
    pub test: bool,
    /// The day it ends. Without one it is permanent.
    pub ends: Option<Date>,
    /// The day until which the game works without internet.
    pub offline_until: Date,
    /// Whether that day is near.
    pub soon: bool,
}

/// Where the licence stands at a moment, if it holds.
#[must_use]
pub fn standing(status: &Outcome, now: Timestamp) -> Option<Standing> {
    let Outcome::Licensed { licence_expires_at, offline_until, test } = status else { return None };
    Some(Standing {
        test: *test,
        ends: licence_expires_at.map(local_day),
        offline_until: local_day(*offline_until),
        soon: offline_until.duration_since(now) < SOON,
    })
}
