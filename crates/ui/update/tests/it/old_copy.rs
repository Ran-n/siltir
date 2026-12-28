/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:40:45.706646
+ Revised: 	2026/12/28 02:18:25.233510
*/

//! The old all-users copy beside a per-user copy: its banner, the elevated uninstaller that removes
//! it, the answers that leave it in place, and × hiding it until the next start.

use std::path::PathBuf;

use siltir_ui_update::OldCopy;
use siltir_ui_update::rules::CheckOrigin;
use siltir_ui_update::{Action, Banner};

use crate::support::{Options, Rig, Serve, Uninstall, WAIT};

const LOCATION: &str = "C:/Program Files/Siltir";
const UNINSTALLER: &str = "C:/Program Files/Siltir/unins000.exe";
const SILENT: [&str; 3] = ["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

fn old_copy() -> OldCopy {
    OldCopy { location: PathBuf::from(LOCATION), uninstaller: PathBuf::from(UNINSTALLER) }
}

fn with_old_copy(uninstall: Uninstall) -> Options {
    let mut options = Options::serving(Serve::Same);
    options.old_copy = Some(old_copy());
    options.uninstall = uninstall;
    options
}

#[test]
fn an_old_all_users_copy_is_offered_removal_and_the_banner_says_where_it_is() {
    let rig = Rig::with(with_old_copy(Uninstall::Removed));
    assert_eq!(rig.seen().banner, Banner::OldCopy);
    assert!(rig.seen().banner_text.contains(LOCATION), "{}", rig.seen().banner_text);
}

#[test]
fn without_an_old_copy_no_such_banner_is_shown() {
    let rig = Rig::serving(Serve::Same);
    assert_ne!(rig.seen().banner, Banner::OldCopy);
}

#[test]
fn remove_runs_the_uninstaller_elevated_and_silently_and_the_banner_clears() {
    let options = with_old_copy(Uninstall::Removed);
    let calls = options.elevated.clone();
    let rig = Rig::with(options);
    rig.updater.act(Action::RemoveOldCopy);
    rig.updater.wait_for_work(WAIT);
    let recorded = calls.lock().expect("the calls").clone();
    let arguments: Vec<String> = SILENT.iter().map(|argument| (*argument).to_owned()).collect();
    assert_eq!(recorded, vec![(PathBuf::from(UNINSTALLER), arguments)]);
    assert_eq!(rig.seen().banner, Banner::Hidden);
}

#[test]
fn a_declined_prompt_says_the_copy_is_still_there_and_how_to_remove_it() {
    let rig = Rig::with(with_old_copy(Uninstall::Declined));
    rig.updater.act(Action::RemoveOldCopy);
    rig.updater.wait_for_work(WAIT);
    assert_eq!(rig.seen().banner, Banner::Problem);
    assert_eq!(
        rig.seen().banner_text,
        "The old copy couldn't be removed: administrator permission wasn't given. \
         Remove “siltir” in Windows Settings › Apps instead."
    );
}

#[test]
fn an_uninstaller_that_fails_says_so_and_keeps_the_copy_offered() {
    let rig = Rig::with(with_old_copy(Uninstall::Failed));
    rig.updater.act(Action::RemoveOldCopy);
    rig.updater.wait_for_work(WAIT);
    assert_eq!(rig.seen().banner, Banner::Problem);
    assert!(rig.seen().banner_text.contains("its uninstaller stopped"));
}

#[test]
fn the_x_hides_the_old_copy_for_this_run_only() {
    let rig = Rig::with(with_old_copy(Uninstall::Removed));
    rig.updater.act(Action::Hide);
    assert_eq!(rig.seen().banner, Banner::Hidden);
}

#[test]
fn an_offered_update_is_said_before_the_old_copy() {
    let mut options = Options::serving(Serve::Newer);
    options.old_copy = Some(old_copy());
    let rig = Rig::with(options);
    rig.updater.check(CheckOrigin::User);
    rig.updater.wait_for_work(WAIT);
    assert_eq!(rig.seen().banner, Banner::Offer);
}
