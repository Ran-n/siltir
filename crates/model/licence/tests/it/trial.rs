/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:20:05.410493
+ Revised: 	2026/12/28 18:52:13.805121
*/

//! What the trial means for the player. Clavren's own tests cover how it is counted.

use siltir_licence::test_support::{FakeLicence, KEY, Mode, play};
use siltir_licence::{Notice, activate, can_be_checked, check, minutes_left, notice_for};
use std::time::Duration;

fn hour() -> FakeLicence {
    let computer = FakeLicence::new();
    computer.server.set_trial(Duration::from_hours(1));
    computer
}

#[test]
fn it_begins_online_and_goes_on_offline_to_its_end() {
    let computer = hour();
    let client = computer.trying_client();
    assert_eq!(notice_for(&client.status()), Some(Notice::TrialNotStarted));
    assert!(can_be_checked(&client.status()), "it can be tried again");
    let begun = check(&client).expect("an answer");
    assert_eq!((notice_for(&begun), minutes_left(&begun)), (None, Some(60)));
    computer.server.set_mode(Mode::Offline);
    play(&client, 58);
    // Each minute is charged before it runs, and only a game that closes in order gets it back.
    assert_eq!(minutes_left(&computer.trying_client().status()), Some(1), "the next start too");
    play(&client, 2);
    assert_eq!(notice_for(&client.status()), Some(Notice::TrialEnded));
    assert_eq!(minutes_left(&client.status()), None);
}

#[test]
fn without_internet_it_asks_for_a_connection_and_not_about_a_licence() {
    let computer = hour();
    computer.server.set_mode(Mode::Offline);
    let client = computer.trying_client();
    assert_eq!(check(&client), Err(Notice::Unreachable));
    assert_eq!(notice_for(&client.status()), Some(Notice::TrialNotStarted));
}

#[test]
fn a_wrong_key_leaves_it_running_and_a_right_one_takes_its_place() {
    let client = hour().trying_client();
    check(&client).expect("an answer");
    let wrong = activate(&client, "BRN-NONSENSE").expect("an answer");
    assert_eq!(notice_for(&wrong), Some(Notice::InvalidKey));
    assert!(client.status().may_run());
    assert!(activate(&client, KEY).expect("it is saved").is_licensed());
    assert_eq!(minutes_left(&client.status()), None);
}

#[test]
fn deleted_data_does_not_begin_it_again() {
    let mut computer = hour();
    check(&computer.trying_client()).expect("an answer");
    computer.delete_data();
    let answer = check(&computer.trying_client()).expect("an answer");
    assert_eq!(notice_for(&answer), Some(Notice::TrialEnded));
}

#[test]
fn a_product_without_one_asks_for_a_key() {
    let client = FakeLicence::new().trying_client();
    let answer = check(&client).expect("an answer");
    assert_eq!(notice_for(&answer), Some(Notice::AskForKey));
}
