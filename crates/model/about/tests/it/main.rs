/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.000632
+ Revised: 	2026/12/28 02:18:09.109318
*/

//! The links, and the licences of what other people made. A new library fails
//! `every_library_in_the_game_is_named_with_its_licence` until the file is written again; how is in
//! `docs/development.md`.

mod third_party;

use siltir_about::{LICENCE, Link, third_party};

const REPO: &str = env!("SILTIR_REPO");

#[test]
fn every_link_is_a_secure_page() {
    for link in Link::ALL {
        assert!(link.address().starts_with("https://"), "{link:?}: {}", link.address());
    }
    assert_eq!(Link::Releases.address(), "https://github.com/Ran-n/siltir/releases");
}

#[test]
fn the_licence_named_is_the_one_in_the_repository() {
    let text = std::fs::read_to_string(format!("{REPO}/LICENSE")).expect("the licence");
    let version = LICENCE.rsplit_once(" v").expect("a version").1;
    assert!(text.contains("PayBack License"));
    assert!(text.contains(&format!("Version {version}")), "it is not version {version}");
}

#[test]
fn the_letters_come_with_their_licence() {
    assert!(third_party().contains("SIL OPEN FONT LICENSE"));
}
