/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.331665
+ Revised: 	2026/12/28 02:18:24.625554
*/

//! The notes a run starts with and the restart's outcome: a failed restart kept for the next start, the
//! run after an update, and an installer that stopped on the way out.

use semver::Version;
use siltir_ui_update::rules::Problem;
use siltir_ui_update::{Action, Banner};

use crate::support::{Options, Rig, Serve};

#[test]
fn a_restart_that_failed_last_time_is_shown_once_at_the_next_start() {
    let mut options = Options::serving(Serve::Same);
    options.remembered.update_failed = Some("restart".to_owned());
    let rig = Rig::with(options);
    assert_eq!(rig.updater.problem(), Some(Problem::RestartFailed));
    assert_eq!(rig.remembered().update_failed, None);
}

#[test]
fn the_run_after_an_update_says_so_once() {
    let mut options = Options::serving(Serve::Same);
    options.remembered.last_run_version = Some("0.9.0".to_owned());
    let rig = Rig::with(options);
    assert_eq!(rig.seen().banner, Banner::Updated);
    assert_eq!(rig.seen().banner_text, "Updated to Siltir 1.0.0.");
    rig.updater.act(Action::Hide);
    assert_eq!(rig.seen().banner, Banner::Hidden);
    assert_eq!(rig.remembered().last_run_version.as_deref(), Some("1.0.0"));
}

#[test]
fn an_installer_that_stopped_on_the_way_out_is_shown_with_its_log() {
    let log = std::path::PathBuf::from("C:/cache/siltir-update-setup-1.1.0.log");
    let mut options = Options::serving(Serve::Same);
    options.failed_setup = Some(siltir_update::PendingSetup {
        version: Version::new(1, 1, 0),
        page: "https://example.invalid/v1.1.0".to_owned(),
        log: log.clone(),
        pid: None,
    });
    let rig = Rig::with(options);
    match rig.updater.problem() {
        Some(Problem::SetupStopped { version, log: shown, .. }) => {
            assert_eq!(version, Version::new(1, 1, 0));
            assert_eq!(shown, log);
        }
        other => panic!("expected the stopped installer, got {other:?}"),
    }
}
