/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:18.541453
+ Revised: 	2026/12/28 02:18:25.467484
*/

//! What each state shows, and what the buttons do to it.

use siltir_ui_update::rules::CheckOrigin;
use siltir_ui_update::{Action, Banner};
use siltir_update::Build;

use crate::support::{Options, Rig, Serve, WAIT};

fn check(rig: &Rig, origin: CheckOrigin) {
    rig.updater.check(origin);
    rig.updater.wait_for_work(WAIT);
}

#[test]
fn a_newer_release_shows_the_offer_and_its_settings_line() {
    let rig = Rig::serving(Serve::Newer);
    check(&rig, CheckOrigin::User);
    assert_eq!(rig.seen().banner, Banner::Offer);
    assert_eq!(rig.seen().banner_text, "Siltir 1.1.0 is available.");
    assert!(rig.seen().available);
    assert_eq!(rig.seen().status_line, "Siltir 1.1.0 is available (checked 08:00).");
}

#[test]
fn nothing_shows_before_a_check_and_the_version_line_names_the_build() {
    let rig = Rig::serving(Serve::Newer);
    assert_eq!(rig.seen().banner, Banner::Hidden);
    assert_eq!(rig.seen().status_line, "Not checked for updates yet.");
    assert_eq!(rig.seen().version_line, "Version 1.0.0 · release build for windows-x86_64");
    assert!(!rig.seen().from_source);
}

#[test]
fn a_source_build_shows_no_controls_and_asks_nobody() {
    let mut options = Options::serving(Serve::Newer);
    options.build = Build::Source;
    let rig = Rig::with(options);
    check(&rig, CheckOrigin::User);
    assert!(rig.seen().from_source);
    assert_eq!(rig.seen().version_line, "Version 1.0.0 · built from source");
    assert!(rig.seen().status_line.contains("git pull"));
    assert_eq!(rig.seen().banner, Banner::Hidden);
    assert_eq!(rig.forge.hits("/github"), 0, "a build from source never asks a forge");
}

#[test]
fn a_user_check_that_fails_shows_the_problem_until_its_close() {
    let rig = Rig::serving(Serve::BothDown);
    check(&rig, CheckOrigin::User);
    assert_eq!(rig.seen().banner, Banner::Problem);
    assert_eq!(
        rig.seen().banner_text,
        "Couldn't check for updates: GitHub: the server answered 503; GitLab: the server answered 404."
    );
    rig.updater.act(Action::Hide);
    assert_eq!(rig.seen().banner, Banner::Hidden);
}

#[test]
fn skip_hides_the_offer_and_stop_skipping_offers_it_again() {
    let rig = Rig::serving(Serve::Newer);
    check(&rig, CheckOrigin::User);
    rig.updater.act(Action::Skip);
    assert_eq!(rig.seen().banner, Banner::Hidden);
    assert_eq!(rig.seen().skipped.as_deref(), Some("1.1.0"));
    assert!(rig.seen().status_line.contains("you chose to skip it"));
    rig.updater.act(Action::StopSkipping);
    rig.updater.wait_for_work(WAIT);
    assert_eq!(rig.seen().banner, Banner::Offer);
    assert_eq!(rig.seen().skipped, None);
}

#[test]
fn dismissing_the_offer_hides_it_but_keeps_the_offer() {
    let rig = Rig::serving(Serve::Newer);
    check(&rig, CheckOrigin::User);
    rig.updater.act(Action::Hide);
    assert_eq!(rig.seen().banner, Banner::Hidden);
    assert!(rig.seen().available, "the Settings line still offers it");
    assert_eq!(
        rig.updater.offer_version().map(|version| version.to_string()).as_deref(),
        Some("1.1.0")
    );
}

#[test]
fn the_switch_is_saved_and_shown() {
    let rig = Rig::serving(Serve::Same);
    assert!(rig.seen().automatic);
    rig.updater.act(Action::SwitchAutomatic);
    assert!(!rig.seen().automatic);
    assert!(!rig.remembered().check_automatically);
}

#[test]
fn the_check_now_button_checks_and_shows_up_to_date() {
    let rig = Rig::serving(Serve::Same);
    rig.updater.act(Action::CheckNow);
    rig.updater.wait_for_work(WAIT);
    assert!(rig.seen().status_line.starts_with("Siltir is up to date (checked 08:00)"));
    assert_eq!(rig.seen().banner, Banner::Hidden);
}
