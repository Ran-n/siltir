/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 13:52:04.652327
+ Revised: 	2026/12/28 02:18:24.823620
*/

//! When the updater checks by itself: at every start, then an hour after an answer and a quarter of an
//! hour after a check that didn't settle it. The rig's clock is moved by hand.

use std::time::Duration;

use siltir_storage::Updates;

use crate::support::{NOW, Options, Rig, Serve};

const MINUTE: Duration = Duration::from_secs(60);

fn automatic(serve: Serve, remembered: Updates) -> Rig {
    Rig::with(Options { automatic: true, remembered, ..Options::serving(serve) })
}

/// Lets `time` pass and any check it starts end; how often GitHub has been asked so far.
fn asked_after(rig: &Rig, time: Duration) -> usize {
    rig.pass(time);
    rig.forge.hits("/github")
}

#[test]
fn every_start_checks_two_seconds_in_however_recent_the_last_check_was() {
    // the rig's clock stands at this very second, so the last run checked just now
    let rig = automatic(Serve::Newer, Updates { last_check: Some(NOW), ..Updates::default() });
    assert_eq!(asked_after(&rig, Duration::from_secs(1)), 0, "the screen is drawn first");
    assert_eq!(asked_after(&rig, Duration::from_secs(1)), 1);
    assert_eq!(
        rig.updater.offer_version().map(|version| version.to_string()).as_deref(),
        Some("1.1.0")
    );
}

#[test]
fn an_open_app_asks_again_an_hour_after_an_answer() {
    let rig = automatic(Serve::Same, Updates::default());
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
    assert_eq!(asked_after(&rig, 59 * MINUTE), 1);
    assert_eq!(asked_after(&rig, 2 * MINUTE), 2);
}

fn is_asked_about_after_a_quarter_of_an_hour(serve: Serve) {
    let rig = automatic(serve, Updates::default());
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
    assert_eq!(asked_after(&rig, 14 * MINUTE), 1);
    assert_eq!(asked_after(&rig, 2 * MINUTE), 2);
}

#[test]
fn a_failure_is_asked_about_again_after_a_quarter_of_an_hour() {
    is_asked_about_after_a_quarter_of_an_hour(Serve::BothDown);
}

#[test]
fn a_release_still_going_up_is_asked_about_again_after_a_quarter_of_an_hour() {
    is_asked_about_after_a_quarter_of_an_hour(Serve::NoBinary);
}

#[test]
fn a_check_that_fell_due_in_a_sleep_runs_once_on_the_way_back() {
    let rig = automatic(Serve::Same, Updates::default());
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
    assert_eq!(asked_after(&rig, 9 * 60 * MINUTE), 2);
}

#[test]
fn switched_off_nothing_is_asked_and_switched_on_it_asks_at_once() {
    let rig = automatic(Serve::Same, Updates { check_automatically: false, ..Updates::default() });
    assert_eq!(asked_after(&rig, 120 * MINUTE), 0);
    rig.updater.set_automatic(siltir_ui_update::rules::AutoCheck::On);
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
}

#[test]
fn a_failed_check_for_newer_data_is_made_again_soon_whatever_the_switch_says() {
    let off = Updates { check_automatically: false, ..Updates::default() };
    let rig = automatic(Serve::BothDown, off);
    rig.updater.newer_data();
    assert_eq!(asked_after(&rig, Duration::ZERO), 1);
    for (minutes, asked) in [(1, 2), (2, 3), (4, 4)] {
        assert_eq!(asked_after(&rig, minutes * MINUTE - Duration::from_secs(1)), asked - 1);
        assert_eq!(asked_after(&rig, Duration::from_secs(1)), asked);
    }
}

#[test]
fn a_clock_set_back_does_not_put_the_next_check_off() {
    let rig = automatic(Serve::Same, Updates::default());
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
    rig.set_back(5 * 60 * MINUTE);
    assert_eq!(asked_after(&rig, Duration::ZERO), 1);
    assert_eq!(asked_after(&rig, 61 * MINUTE), 2);
}
