/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:21.083944
+ Revised: 	2026/12/28 18:00:31.676037
*/

//! The licence in words.

use jiff::civil::Date;
use siltir_about::CONTACT;
use siltir_language::Text as Words;
use siltir_licence::{Notice, Standing};
use siltir_ui_shared::Speech;

fn date(speech: Speech, on: Date) -> String {
    speech.0.date(on.year(), on.month(), on.day())
}

/// What the licence screen says.
#[must_use]
pub fn notice(speech: Speech, notice: &Notice) -> String {
    let with_contact = |words: Words| speech.say_with(words, &[CONTACT]);
    match notice {
        Notice::AskForKey => speech.say(Words::LicenceAskForKey).to_owned(),
        Notice::TrialNotStarted => speech.say(Words::LicenceTrialNotStarted).to_owned(),
        Notice::TrialEnded => speech.say(Words::LicenceTrialEnded).to_owned(),
        Notice::NoTrialHere => speech.say(Words::LicenceTrialNotHere).to_owned(),
        Notice::InvalidKey => speech.say(Words::LicenceInvalid).to_owned(),
        Notice::InUseElsewhere => with_contact(Words::LicenceElsewhere),
        Notice::Revoked => with_contact(Words::LicenceRevoked),
        Notice::Ended(None) => with_contact(Words::LicenceEnded),
        Notice::Ended(Some(on)) => {
            speech.say_with(Words::LicenceEndedOn, &[&date(speech, *on), CONTACT])
        }
        Notice::Withdrawn => with_contact(Words::LicenceWithdrawn),
        Notice::NeedsCheck => speech.say(Words::LicenceNeedsCheck).to_owned(),
        Notice::Wait { minutes } => speech.say_with(Words::LicenceWait, &[&minutes.to_string()]),
        Notice::Unreachable => speech.say(Words::LicenceUnreachable).to_owned(),
        Notice::NotConfirmed => speech.say(Words::LicenceNotConfirmed).to_owned(),
        Notice::NotSaved => with_contact(Words::LicenceNotSaved),
    }
}

/// How much of the trial is left: "Trial: 1 h 20 min left".
#[must_use]
pub fn trial_left(speech: Speech, minutes: u64) -> String {
    let time = match (minutes / 60, minutes % 60) {
        _ if minutes < 2 => return speech.say(Words::LicenceTrialLastMinute).to_owned(),
        _ if minutes <= 60 => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, rest) => format!("{hours} h {rest} min"),
    };
    speech.say_with(Words::LicenceTrialLeft, &[&time])
}

/// What is said once when the trial is about to end.
#[must_use]
pub fn trial_warning(speech: Speech, minutes: u64) -> String {
    speech.say_with(Words::LicenceTrialWarning, &[&trial_left(speech, minutes)])
}

/// Whom to ask for help.
#[must_use]
pub fn support(speech: Speech) -> String {
    speech.say_with(Words::LicenceSupport, &[CONTACT])
}

/// "Active · permanent"; a licence for trying the game out says so.
#[must_use]
pub fn summary(speech: Speech, standing: &Standing) -> String {
    let kind = if standing.test { Words::LicenceTest } else { Words::LicenceActive };
    let ends = standing.ends.map_or_else(
        || speech.say(Words::LicencePermanent).to_owned(),
        |on| speech.say_with(Words::LicenceEndsOn, &[&date(speech, on)]),
    );
    format!("{} · {ends}", speech.say(kind))
}

/// How long the game works without internet, or the request to connect when that is nearly over.
#[must_use]
pub fn offline(speech: Speech, standing: &Standing) -> String {
    let words = if standing.soon { Words::LicenceConnectSoon } else { Words::LicenceOffline };
    speech.say_with(words, &[&date(speech, standing.offline_until)])
}
