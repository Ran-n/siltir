/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:18.022141
+ Revised: 	2026/12/28 02:18:23.096625
*/

//! What the updater has to show, as plain data worded in the language in use. The screens draw it
//! and send [`Action`]s back.

use std::path::Path;

use siltir_language::Language;
use siltir_update::{Build, DownloadError, Status};

use crate::rules::{
    AutoCheck, CheckOrigin, Notices, OldCopyRemoval, Phase, Problem, Shown, banner, cancel_applies,
};
use crate::state::{Core, Recorded, State};
use crate::updater::Updater;
use crate::words;

/// Everything the screens show about updates.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seen {
    /// The running version and which build it is.
    pub version_line: String,
    /// What the last check found.
    pub status_line: String,
    /// A copy built from source has no update controls at all.
    pub from_source: bool,
    pub automatic: bool,
    pub skipped: Option<String>,
    /// Whether a newer version can be installed.
    pub available: bool,
    pub work: Work,
    pub banner: Banner,
    pub banner_text: String,
}

/// What the updater is busy with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Work {
    #[default]
    None,
    Checking,
    /// A download that can still be cancelled.
    Fetching,
    /// The new version is being put in place, or waits for the game to close.
    Installing,
}

/// What the strip over the menus is about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Banner {
    #[default]
    Hidden,
    Offer,
    Downloading,
    Installing,
    Installed,
    Problem,
    OldCopy,
    Updated,
}

/// Something a person can do about updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    CheckNow,
    SwitchAutomatic,
    StopSkipping,
    Install,
    RestartNow,
    Cancel,
    Skip,
    RemoveOldCopy,
    /// Hides whatever the strip shows.
    Hide,
}

impl Banner {
    /// The buttons beside its sentence, the most important first.
    #[must_use]
    pub const fn actions(self) -> &'static [Action] {
        match self {
            Self::Offer => &[Action::Install, Action::Skip, Action::Hide],
            Self::Downloading => &[Action::Cancel],
            Self::Installed => &[Action::RestartNow],
            Self::OldCopy => &[Action::RemoveOldCopy, Action::Hide],
            Self::Problem | Self::Updated => &[Action::Hide],
            Self::Hidden | Self::Installing => &[],
        }
    }
}

impl Seen {
    /// The buttons under the status line, the most important first.
    #[must_use]
    pub fn actions(&self) -> Vec<Action> {
        if self.from_source {
            return Vec::new();
        }
        let offered = self.available && matches!(self.work, Work::None | Work::Checking);
        let buttons = [
            (offered, Action::Install),
            (self.work == Work::Fetching, Action::Cancel),
            (self.work == Work::None, Action::CheckNow),
            (self.skipped.is_some(), Action::StopSkipping),
        ];
        buttons.into_iter().filter_map(|(shown, action)| shown.then_some(action)).collect()
    }
}

impl Updater {
    /// Does what a button asks.
    pub fn act(&self, action: Action) {
        match action {
            Action::CheckNow => self.check(CheckOrigin::User),
            Action::SwitchAutomatic => {
                let on = self.core.settings.read(|settings| settings.updates.check_automatically);
                self.set_automatic(if on { AutoCheck::Off } else { AutoCheck::On });
            }
            Action::StopSkipping => self.stop_skipping(),
            Action::Install => self.update_and_restart(),
            Action::RestartNow => self.restart_now(),
            Action::Cancel => self.cancel(),
            Action::Skip => self.skip(),
            Action::RemoveOldCopy => self.remove_old_copy(),
            Action::Hide => self.hide(),
        }
    }

    fn hide(&self) {
        // Looked at first, because hiding it changes the state.
        let shown = shown(&self.core.state.borrow());
        match shown {
            Shown::Problem => self.dismiss_problem(),
            Shown::Offer(_) => self.dismiss(),
            Shown::OldCopy(_) => self.dismiss_old_copy(),
            Shown::Updated(_) => self.dismiss_updated(),
            _ => {}
        }
    }

    /// Everything there is to show now.
    #[must_use]
    pub fn seen(&self, language: Language) -> Seen {
        let core = &*self.core;
        let build = core.services.build;
        let state = core.state.borrow();
        let (automatic, skipped) = core.settings.read(|settings| {
            (settings.updates.check_automatically, settings.updates.skipped_version.clone())
        });
        let target = match build {
            Build::Release(target) => Some(target.key()),
            Build::Source => None,
        };
        let (banner, banner_text) = strip(language, core, &state);
        Seen {
            version_line: words::version_line(language, &core.services.current.to_string(), target),
            status_line: if state.check.is_some() {
                words::checking(language).to_owned()
            } else {
                status_text(language, build, state.status.as_ref())
            },
            from_source: build == Build::Source,
            automatic,
            skipped,
            available: state.offer.is_some(),
            work: work(&state),
            banner,
            banner_text,
        }
    }
}

fn work(state: &State) -> Work {
    match &state.phase {
        phase if cancel_applies(phase) => Work::Fetching,
        Phase::Idle if state.check.is_some() => Work::Checking,
        Phase::Idle => Work::None,
        Phase::Downloading { .. } | Phase::Installed { .. } => Work::Installing,
    }
}

/// The status line: a source build's note, else what the last check found.
fn status_text(language: Language, build: Build, recorded: Option<&Recorded>) -> String {
    match (build, recorded) {
        (Build::Source, _) => words::status_line(language, Some(&Status::SourceBuild), ""),
        (Build::Release(_), None) => words::status_line(language, None, ""),
        (Build::Release(_), Some(recorded)) => {
            words::status_line(language, Some(&recorded.status), &recorded.time)
        }
    }
}

/// The most pressing thing to say.
fn shown(state: &State) -> Shown {
    let offer = state
        .offer
        .as_ref()
        .map(|offer| offer.release.version.clone())
        .filter(|version| state.dismissed.as_ref() != Some(version));
    let old_copy = state.old_copy.as_ref().filter(|_| !state.old_copy_hidden);
    let notices = Notices {
        problem: state.problem.as_ref(),
        offer: offer.as_ref(),
        old_copy: old_copy.map(|old| old.location.as_path()),
        updated: state.updated.as_ref(),
    };
    banner(&state.phase, notices)
}

/// The strip and its sentence.
fn strip(language: Language, core: &Core, state: &State) -> (Banner, String) {
    match shown(state) {
        Shown::Hidden => (Banner::Hidden, String::new()),
        Shown::Downloading(version, progress) => {
            (Banner::Downloading, words::downloading(language, &version.to_string(), progress))
        }
        Shown::Installing(version) => {
            (Banner::Installing, words::installing(language, &version.to_string()))
        }
        Shown::Installed(version) => {
            (Banner::Installed, words::installed(language, &version.to_string()))
        }
        Shown::Problem => {
            let problem = state.problem.as_ref();
            let text = problem.map(|one| problem_text(language, one, &core.services.program));
            (Banner::Problem, text.unwrap_or_default())
        }
        Shown::Offer(version) => (Banner::Offer, words::offer(language, &version.to_string())),
        Shown::OldCopy(location) => {
            (Banner::OldCopy, words::old_copy(language, &location.display().to_string()))
        }
        Shown::Updated(version) => {
            (Banner::Updated, words::updated(language, &version.to_string()))
        }
    }
}

/// A problem's sentence, in the language; the system's own words are never in it.
fn problem_text(language: Language, problem: &Problem, program: &Path) -> String {
    match problem {
        Problem::CheckFailed(reasons) => words::check_failed(language, reasons),
        Problem::Download { version, error: DownloadError::ChecksumMismatch, .. } => {
            words::checksum_refused(language, &version.to_string())
        }
        Problem::Download { version, error: DownloadError::Signature(_), .. } => {
            words::signature_refused(language, &version.to_string())
        }
        Problem::Download { version, page, error } => {
            words::download_failed(language, &version.to_string(), error, page)
        }
        Problem::Replace { page, error, .. } => {
            words::replace_failed(language, &program.display().to_string(), error, page)
        }
        Problem::SetupStopped { version, log, page } => {
            words::setup_stopped(language, &version.to_string(), &log.display().to_string(), page)
        }
        Problem::SetupNotStarted { version, page } => {
            words::setup_not_started(language, &version.to_string(), page)
        }
        Problem::RestartFailed => words::restart_failed(language),
        Problem::OldCopyNotRemoved(OldCopyRemoval::Declined) => {
            words::old_copy_not_removed(language, words::old_copy_declined(language))
        }
        Problem::OldCopyNotRemoved(OldCopyRemoval::Failed) => {
            words::old_copy_not_removed(language, words::old_copy_failed(language))
        }
    }
}
