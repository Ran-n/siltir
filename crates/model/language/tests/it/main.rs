/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:08.560794
+ Revised: 	2026/12/28 11:19:18.207396
*/

//! Checks that hold for every language.

use siltir_language::{Language, Text, fill_in};

fn blanks(text: &str) -> usize {
    text.matches('{').count()
}

#[test]
fn every_text_says_something_with_the_same_blanks_in_every_language() {
    for text in Text::ALL {
        let expected = blanks(Language::English.say(text));
        for language in Language::ALL {
            let said = language.say(text);
            assert!(!said.trim().is_empty(), "{text:?} is empty in {language:?}");
            assert_eq!(blanks(said), expected, "{text:?} in {language:?}");
            assert_eq!(said.matches('}').count(), expected, "{text:?} in {language:?}");
        }
    }
}

#[test]
fn blanks_are_filled_in_order() {
    assert_eq!(fill_in("{a} of {b}.", &["2", "wheat"]), "2 of wheat.");
    assert_eq!(fill_in("nothing here", &["x"]), "nothing here");
    assert_eq!(fill_in("{missing} value", &[]), " value");
}

#[test]
fn system_codes_find_their_language() {
    assert_eq!(Language::from_code("gl-ES"), Language::Galician);
    assert_eq!(Language::from_code("GL"), Language::Galician);
    assert_eq!(Language::from_code("es-ES"), Language::English);
    for language in Language::ALL {
        assert_eq!(Language::from_code(language.code()), language);
    }
}

#[test]
fn a_day_is_written_out_in_every_language() {
    assert_eq!(Language::English.date(2027, 1, 9), "9 January 2027");
    assert_eq!(Language::Galician.date(2026, 12, 28), "28 de decembro de 2026");
}
