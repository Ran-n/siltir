/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:17.848822
+ Revised: 	2026/12/28 02:18:22.602032
*/

//! The updater's state, held by the window's updater: the last check, the offer, the workers
//! and their events. Only the game's main thread touches it; a worker thread sends
//! [`Event`]s, which the UI drains.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

use semver::Version;
use siltir_storage::{Remembered, Updates};
use siltir_update::{Checked, DownloadError, InstallError, Offer, Progress, Status};

use crate::rules::{CheckOrigin, OldCopyRemoval, Phase, Problem};
use crate::services::{OldCopy, UpdateServices};

/// The updater: fixed inputs in `services`, the mutable part behind a cell.
pub(crate) struct Core {
    pub(crate) settings: Remembered,
    pub(crate) services: UpdateServices,
    pub(crate) state: RefCell<State>,
}

/// What the updater remembers while the window is open.
pub(crate) struct State {
    /// the last check's answer and the time it ended, as the Settings line shows it
    pub(crate) status: Option<Recorded>,
    /// the newer version on offer; a failed check never removes it
    pub(crate) offer: Option<Box<Offer>>,
    pub(crate) problem: Option<Problem>,
    /// × hid the offer for this version until the next start or another version
    pub(crate) dismissed: Option<Version>,
    /// the version this run was updated to, said once until its ×
    pub(crate) updated: Option<Version>,
    pub(crate) phase: Phase,
    pub(crate) check: Option<CheckRun>,
    pub(crate) download: Option<DownloadRun>,
    /// set by Cancel or quit; the download stops at its next chunk
    pub(crate) cancel: Arc<AtomicBool>,
    /// set by the download's thread once the program is in place
    pub(crate) installed: Arc<AtomicBool>,
    /// when the next check is due, in seconds since the epoch, and what for; none while they are off
    pub(crate) due: Option<(i64, CheckOrigin)>,
    /// how many checks for newer data failed in a row
    pub(crate) newer_failures: u32,
    /// an installed update waits for the game to close
    pub(crate) wants_to_close: bool,
    /// how this run's last check ended; the next one is planned from it
    pub(crate) checked: Option<Checked>,
    /// seconds since the epoch when this run's schedule began
    pub(crate) started: i64,
    /// a newer-data check was asked for while busy: it runs once free
    pub(crate) newer_pending: bool,
    /// the old all-users copy to offer removing; cleared once it is gone
    pub(crate) old_copy: Option<OldCopy>,
    /// × hid the old-copy banner until the next start
    pub(crate) old_copy_hidden: bool,
    /// the old copy's uninstaller, on its own thread
    pub(crate) uninstall: Option<UninstallRun>,
}

/// The old copy's uninstaller on its thread.
pub(crate) struct UninstallRun {
    pub(crate) events: Receiver<Event>,
}

/// A check's answer with the time it ended ("14:02", local time).
pub(crate) struct Recorded {
    pub(crate) status: Status,
    pub(crate) time: String,
}

/// A check on its thread.
pub(crate) struct CheckRun {
    pub(crate) origin: CheckOrigin,
    /// the skipped version the check was asked with
    pub(crate) asked: Option<Version>,
    pub(crate) events: Receiver<Event>,
}

/// A download on its thread, which also puts the program in place.
pub(crate) struct DownloadRun {
    pub(crate) version: Version,
    pub(crate) page: String,
    pub(crate) events: Receiver<Event>,
    /// taken at quit, so the app can wait for the thread
    pub(crate) thread: Option<JoinHandle<()>>,
}

/// What a worker thread reports to the UI.
pub(crate) enum Event {
    Checked(Status),
    Progress(Progress),
    /// the bytes are verified and the program is being put in place
    Installing,
    Done(Result<(), Failure>),
    /// the check's thread ended without its answer
    CheckLost,
    /// the download's thread ended without its last word
    DownloadLost,
    /// the old copy's uninstaller finished: removed, or why it wasn't
    OldCopyRemoved(Result<(), OldCopyRemoval>),
}

/// Why a download didn't finish.
pub(crate) enum Failure {
    Download(DownloadError),
    Install(InstallError),
}

impl Core {
    pub(crate) fn new(settings: Remembered, services: UpdateServices) -> Self {
        let old_copy = services.old_copy.clone();
        let state = State {
            status: None,
            offer: None,
            problem: None,
            dismissed: None,
            updated: None,
            phase: Phase::Idle,
            check: None,
            download: None,
            cancel: Arc::new(AtomicBool::new(false)),
            installed: Arc::new(AtomicBool::new(false)),
            due: None,
            newer_failures: 0,
            wants_to_close: false,
            checked: None,
            started: 0,
            newer_pending: false,
            old_copy,
            old_copy_hidden: false,
            uninstall: None,
        };
        Self { settings, services, state: RefCell::new(state) }
    }

    /// Changes what is remembered about updates. What the disk refuses still holds until the game
    /// closes, so it is only logged.
    pub(crate) fn save(&self, edit: impl FnOnce(&mut Updates)) {
        if let Err(error) = self.settings.change(|settings| edit(&mut settings.updates)) {
            tracing::warn!(target: "siltir::update", %error, "the settings could not be written");
        }
    }
}
