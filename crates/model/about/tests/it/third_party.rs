/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.060966
+ Revised: 	2026/12/28 23:36:17.046299
*/

//! Every library built into the game, as `Cargo.lock` has it for Windows, must be in
//! `THIRD-PARTY-LICENSES.txt`.

use std::collections::BTreeSet;
use std::process::Command;

/// The libraries the game is built from, without the ones that only tests or build scripts use.
fn built_in() -> BTreeSet<String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        // GitHub asks for colours everywhere.
        .args(["tree", "--color", "never", "--locked", "--package", "siltir", "--edges", "normal"])
        .args(["--target", "x86_64-pc-windows-msvc", "--prefix", "none", "--format", "{p}"])
        .current_dir(super::REPO)
        .output()
        .expect("cargo tree runs");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let listed = String::from_utf8(output.stdout).expect("plain text");
    // Our own crates are listed with their folder or, Clavren's, their address. A macro library is
    // marked as one.
    let ours = |line: &str| line.contains("siltir") || line.contains("github.com/Ran-n/");
    let foreign = listed.lines().filter(|line| !ours(line));
    let named = foreign.filter_map(|line| {
        line.trim_end_matches(" (*)").trim_end_matches(" (proc-macro)").split_once(" v")
    });
    named.map(|(name, version)| format!("{name} {version}")).collect()
}

#[test]
fn every_library_in_the_game_is_named_with_its_licence() {
    let built_in = built_in();
    assert!(built_in.iter().any(|one| one.starts_with("bevy ")), "the engine is built in");
    let licences = siltir_about::third_party();
    let named: BTreeSet<&str> = licences.lines().flat_map(|line| line.split(", ")).collect();
    let missing: Vec<&String> =
        built_in.iter().filter(|one| !named.contains(one.as_str())).collect();
    assert!(missing.is_empty(), "write THIRD-PARTY-LICENSES.txt again; it lacks {missing:?}");
}
