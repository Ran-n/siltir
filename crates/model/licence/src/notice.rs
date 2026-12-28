/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:19.686936
+ Revised: 	2026/12/28 11:19:19.686936
*/

//! What there is to say when the licence doesn't hold, or a request failed.

use clavren_client::{Outcome, Temporary};
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use std::time::Duration;

/// Something to tell the player about the licence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    AskForKey,
    InvalidKey,
    InUseElsewhere,
    Revoked,
    /// The licence ended, on this day when it is known.
    Ended(Option<Date>),
    /// The product can't be used on the server.
    Withdrawn,
    /// Too long without internet, or the clock was set back.
    NeedsCheck,
    Wait {
        minutes: u64,
    },
    /// Activating needs the server.
    Unreachable,
    /// A check got no answer.
    NotConfirmed,
    NotSaved,
}

impl Notice {
    /// Whether something went wrong, rather than something being asked for.
    #[must_use]
    pub const fn is_problem(&self) -> bool {
        !matches!(self, Self::AskForKey | Self::NeedsCheck)
    }

    pub(crate) fn of_failure(failure: &Temporary) -> Self {
        match failure {
            Temporary::RateLimited(wait) => Self::Wait { minutes: whole_minutes(*wait) },
            Temporary::Storage(_) => Self::NotSaved,
            Temporary::Unreachable(_) | Temporary::Server(_) => Self::NotConfirmed,
        }
    }
}

/// What to say about an answer, or nothing when the game may be played.
#[must_use]
pub fn notice_for(outcome: &Outcome) -> Option<Notice> {
    Some(match outcome {
        Outcome::Licensed { .. } => return None,
        // The game neither takes applications nor sells keys, so the last four never come.
        Outcome::NeedsActivation
        | Outcome::ApplicationPending
        | Outcome::ApplicationRejected { .. }
        | Outcome::PurchasePending
        | Outcome::PurchaseEnded => Notice::AskForKey,
        Outcome::InvalidKey => Notice::InvalidKey,
        Outcome::AlreadyActivatedElsewhere => Notice::InUseElsewhere,
        Outcome::Revoked => Notice::Revoked,
        Outcome::Expired { at } => Notice::Ended(at.map(local_day)),
        Outcome::ProductUnavailable => Notice::Withdrawn,
        Outcome::NeedsCheck => Notice::NeedsCheck,
        Outcome::RateLimited { retry_after } => {
            Notice::Wait { minutes: whole_minutes(*retry_after) }
        }
        Outcome::Unreachable => Notice::Unreachable,
    })
}

/// Whether asking the server can change anything: without an activation there is nothing to ask.
#[must_use]
pub const fn can_be_checked(status: &Outcome) -> bool {
    matches!(
        status,
        Outcome::Licensed { .. }
            | Outcome::NeedsCheck
            | Outcome::Expired { .. }
            | Outcome::ProductUnavailable
    )
}

/// Rounded up: "try again in 0 min" would be wrong.
fn whole_minutes(wait: Duration) -> u64 {
    wait.as_secs().div_ceil(60).max(1)
}

/// The day a moment falls on where this computer is.
pub(crate) fn local_day(at: Timestamp) -> Date {
    at.to_zoned_datetime(TimeZone::system()).date()
}
