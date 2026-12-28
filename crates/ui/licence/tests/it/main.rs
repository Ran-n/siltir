/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:21.236005
+ Revised: 	2026/12/28 18:00:31.709531
*/

//! What is said about the licence, in every language.

use jiff::civil::date;
use siltir_language::Language;
use siltir_licence::{Notice, Standing};
use siltir_ui_licence::words;
use siltir_ui_shared::Speech;

fn every_notice() -> [Notice; 15] {
    [
        Notice::AskForKey,
        Notice::TrialNotStarted,
        Notice::TrialEnded,
        Notice::NoTrialHere,
        Notice::InvalidKey,
        Notice::InUseElsewhere,
        Notice::Revoked,
        Notice::Ended(None),
        Notice::Ended(Some(date(2027, 3, 1))),
        Notice::Withdrawn,
        Notice::NeedsCheck,
        Notice::Wait { minutes: 2 },
        Notice::Unreachable,
        Notice::NotConfirmed,
        Notice::NotSaved,
    ]
}

#[test]
fn everything_is_said_in_full_and_differently_in_every_language() {
    for language in Language::ALL {
        let said = every_notice().map(|notice| words::notice(Speech(language), &notice));
        for (place, text) in said.iter().enumerate() {
            assert!(!text.is_empty() && !text.contains(['{', '}']), "{language:?}: {text}");
            assert!(!said[..place].contains(text), "said twice in {language:?}: {text}");
        }
    }
}

#[test]
fn only_a_refusal_or_a_failure_is_a_problem() {
    let calm: Vec<Notice> = every_notice().into_iter().filter(|one| !one.is_problem()).collect();
    let trial = [Notice::TrialNotStarted, Notice::TrialEnded, Notice::NoTrialHere];
    assert_eq!(calm[0], Notice::AskForKey);
    assert_eq!(calm[1..4], trial);
    assert_eq!(calm[4..], [Notice::NeedsCheck]);
}

#[test]
fn what_is_left_of_the_trial_is_said_in_hours_and_minutes() {
    let (english, galician) = (Speech(Language::English), Speech(Language::Galician));
    let said = [1, 2, 60, 80, 120].map(|minutes| words::trial_left(english, minutes));
    let expected = ["less than a minute", "2 min", "60 min", "1 h 20 min", "2 h"];
    assert_eq!(said, expected.map(|time| format!("Trial: {time} left")));
    assert_eq!(words::trial_left(galician, 80), "Proba: quedan 1 h 20 min");
    assert_eq!(words::trial_left(galician, 1), "Proba: queda menos dun minuto");
    assert!(words::trial_warning(english, 5).starts_with("Trial: 5 min left. Your world"));
}

#[test]
fn a_licence_that_holds_says_what_it_is_and_until_when() {
    let day = date(2027, 1, 9);
    let mut stands = Standing { test: false, ends: None, offline_until: day, soon: false };
    let (english, galician) = (Speech(Language::English), Speech(Language::Galician));
    assert_eq!(words::summary(english, &stands), "Active · permanent");
    assert!(words::offline(english, &stands).contains("until 9 January 2027"));
    stands = Standing { test: true, ends: Some(day), soon: true, ..stands };
    assert_eq!(
        words::summary(galician, &stands),
        "Licenza de proba · remata o 9 de xaneiro de 2027"
    );
    assert!(words::offline(galician, &stands).contains("antes do 9 de xaneiro de 2027"));
}
