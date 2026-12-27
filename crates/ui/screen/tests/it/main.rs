/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.235471
+ Revised: 	2026/12/27 19:49:23.235471
*/

//! Tests of what the game says.

use siltir_farming::Crop;
use siltir_language::Language;
use siltir_realm::News;
use siltir_ui_screen::news::write;
use siltir_ui_screen::words::tool_name;
use siltir_ui_shared::{Speech, Tool};

const ENGLISH: Speech = Speech(Language::English);
const GALICIAN: Speech = Speech(Language::Galician);

#[test]
fn names_of_crops_fit_into_sentences() {
    assert_eq!(tool_name(ENGLISH, Tool::Seeds(Crop::Wheat)), "Wheat seeds");
    assert_eq!(tool_name(GALICIAN, Tool::Seeds(Crop::Wheat)), "Sementes de trigo");
    let news = News::Harvested { crop: Crop::Pumpkin, amount: 2, crossed: false };
    assert_eq!(write(GALICIAN, news).as_deref(), Some("Colleita: 2 de cabaza"));
}

#[test]
fn what_can_be_seen_needs_no_words() {
    assert_eq!(write(ENGLISH, News::Dug), None);
    assert!(write(ENGLISH, News::NoEarth).is_some());
}
