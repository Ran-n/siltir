/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:20.101025
+ Revised: 	2026/12/28 18:00:31.455125
*/

//! Shows the licence as if a server had answered.

use crate::plan::Licence;
use crate::stage::Show;
use bevy::prelude::*;
use jiff::civil::date;
use siltir_licence::{Notice, Standing};
use siltir_ui_licence::{KeyWanted, Seen, Trial};
use siltir_ui_shared::Stage;

/// Keeps it as the scene wants it. A world has to grow first, which it doesn't behind a lock.
pub fn show_licence(
    show: Res<Show>,
    stage: Res<State<Stage>>,
    (mut seen, mut wanted): (ResMut<Seen>, ResMut<KeyWanted>),
) {
    let Some(scene) = show.now() else { return };
    if show.in_world() && matches!(stage.get(), Stage::Title | Stage::Growing) {
        return;
    }
    wanted.set_if_neq(KeyWanted(matches!(scene.licence, Some(Licence::Enter))));
    seen.set_if_neq(scene.licence.map(seen_as).unwrap_or_default());
}

fn seen_as(licence: Licence) -> Seen {
    let day = date(2027, 1, 27);
    let holds = |soon| Seen {
        can_check: true,
        standing: Some(Standing { test: false, ends: None, offline_until: day, soon }),
        ..Seen::default()
    };
    let locked = |notice| Seen { locked: true, said: Some(notice), ..Seen::default() };
    let trial = |minutes| Seen { trial: Some(Trial::Left(minutes)), ..Seen::default() };
    match licence {
        Licence::Active => holds(false),
        Licence::Soon => holds(true),
        Licence::Failed => Seen { said: Some(Notice::NotConfirmed), ..holds(false) },
        Licence::Ask => locked(Notice::AskForKey),
        Licence::Busy => Seen { busy: true, ..locked(Notice::AskForKey) },
        Licence::Invalid => locked(Notice::InvalidKey),
        Licence::Elsewhere => locked(Notice::InUseElsewhere),
        Licence::Revoked => locked(Notice::Revoked),
        Licence::Ended => Seen { can_check: true, ..locked(Notice::Ended(Some(day))) },
        Licence::Withdrawn => Seen { can_check: true, ..locked(Notice::Withdrawn) },
        Licence::Check => Seen { can_check: true, ..locked(Notice::NeedsCheck) },
        Licence::Wait => locked(Notice::Wait { minutes: 2 }),
        Licence::Unreachable => locked(Notice::Unreachable),
        Licence::Unconfirmed => Seen { can_check: true, ..locked(Notice::NotConfirmed) },
        Licence::Unsaved => locked(Notice::NotSaved),
        Licence::Offline => Seen {
            can_check: true,
            trial: Some(Trial::NotStarted),
            ..locked(Notice::TrialNotStarted)
        },
        Licence::Starting => Seen { locked: true, trial: Some(Trial::Starting), ..Seen::default() },
        Licence::Virtual => locked(Notice::NoTrialHere),
        Licence::Over => locked(Notice::TrialEnded),
        Licence::Trial | Licence::Enter => trial(80),
        Licence::Last => trial(5),
    }
}
