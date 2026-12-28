/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:19.996729
+ Revised: 	2026/12/28 18:00:31.424083
*/

//! What each answer means, against a licence server in memory. Clavren's own tests cover its client.

mod live;
mod trial;

use jiff::{SignedDuration, Timestamp};
use siltir_licence::test_support::{FakeLicence, KEY, Mode, days, local_day};
use siltir_licence::{
    Notice, Outcome, TOKEN_KEYS, activate, can_be_checked, check, client, notice_for, standing,
};

const NOW: Timestamp = Timestamp::constant(1_800_000_000, 0);

#[test]
fn the_built_in_keys_are_read_and_the_page_names_the_game() {
    let folder = tempfile::tempdir().expect("a folder");
    let client = client(Some(folder.path()));
    assert_eq!(TOKEN_KEYS.len(), 2);
    assert_eq!(client.status(), Outcome::NeedsActivation);
    assert_eq!(client.get_key_url(), "https://clavren.breren.com/apply?product=siltir");
}

#[test]
fn what_is_no_key_is_refused_before_anything_is_sent_or_saved() {
    let folder = tempfile::tempdir().expect("a folder");
    assert_eq!(activate(&client(Some(folder.path())), "not a key"), Ok(Outcome::InvalidKey));
    assert!(!folder.path().join("licence.dat").exists());
}

#[test]
fn a_key_activates_this_computer_for_the_next_start_too() {
    let computer = FakeLicence::new();
    assert!(activate(&computer.client(), KEY).expect("it is saved").is_licensed());
    assert!(computer.client().status().is_licensed());
}

#[test]
fn every_refusal_has_its_own_words() {
    for (code, status, expected) in [
        ("invalid_key", 404, Notice::InvalidKey),
        ("already_activated", 409, Notice::InUseElsewhere),
        ("licence_revoked", 403, Notice::Revoked),
        ("licence_expired", 403, Notice::Ended(None)),
        ("product_unavailable", 403, Notice::Withdrawn),
        ("rate_limited", 429, Notice::Wait { minutes: 2 }),
    ] {
        let computer = FakeLicence::new();
        computer.server.set_mode(Mode::Refuse(code, status));
        let answer = activate(&computer.client(), KEY).expect("an answer");
        assert_eq!(notice_for(&answer), Some(expected), "{code}");
    }
    let computer = FakeLicence::new();
    computer.server.set_mode(Mode::Offline);
    let answer = activate(&computer.client(), KEY).expect("an answer");
    assert_eq!(notice_for(&answer), Some(Notice::Unreachable));
    assert_eq!(activate(&computer.failing_client(), KEY), Err(Notice::NotSaved));
}

#[test]
fn a_check_without_an_answer_changes_nothing() {
    let computer = FakeLicence::activated();
    computer.server.set_mode(Mode::Offline);
    let client = computer.client();
    assert_eq!(check(&client), Err(Notice::NotConfirmed));
    assert!(client.status().is_licensed());
}

#[test]
fn it_runs_out_after_thirty_days_offline_or_when_the_clock_goes_back() {
    let computer = FakeLicence::activated();
    computer.advance(days(29));
    assert!(computer.client().status().is_licensed());
    computer.advance(days(2));
    let late = computer.client();
    assert_eq!(notice_for(&late.status()), Some(Notice::NeedsCheck));
    assert!(can_be_checked(&late.status()));
    assert!(check(&late).expect("an answer").is_licensed(), "one check brings it back");

    let computer = FakeLicence::activated();
    let client = computer.client();
    assert!(client.status().is_licensed());
    computer.advance(SignedDuration::from_hours(-2));
    assert_eq!(notice_for(&client.status()), Some(Notice::NeedsCheck));
}

#[test]
fn an_ended_licence_says_when() {
    let computer = FakeLicence::new();
    let end = NOW + days(3);
    computer.ends_at(Some(end));
    let computer = computer.activate();
    let stands = standing(&computer.client().status(), NOW).expect("it holds");
    assert_eq!(stands.ends, Some(local_day(end)));
    computer.server.set_mode(Mode::Refuse("licence_expired", 403));
    let answer = check(&computer.client()).expect("an answer");
    assert_eq!(notice_for(&answer), Some(Notice::Ended(Some(local_day(end)))));
}

#[test]
fn the_last_five_days_offline_are_soon() {
    let status = FakeLicence::activated().client().status();
    let at = |days_later: i64| standing(&status, NOW + days(days_later)).expect("it holds");
    assert!(!at(0).soon && !at(24).soon);
    assert!(at(26).soon);
    assert_eq!((at(0).ends, at(0).test), (None, false));
    assert_eq!(at(0).offline_until, local_day(NOW + days(30)));
    assert_eq!(standing(&Outcome::NeedsActivation, NOW), None);
}

#[test]
fn only_an_activated_computer_can_be_checked() {
    assert!(can_be_checked(&Outcome::Expired { at: None }));
    assert!(!can_be_checked(&Outcome::NeedsActivation) && !can_be_checked(&Outcome::Revoked));
}
