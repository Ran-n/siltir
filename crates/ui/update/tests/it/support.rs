/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:18.633528
+ Revised: 	2026/12/28 02:18:25.659398
*/

//! The rig every test starts from: settings that are never written, a local forge
//! serving a signed release, a replacer that records what it was given, and a counter of the
//! window's closes.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use semver::Version;
use siltir_language::Language;
use siltir_network::{HttpClient, HttpOptions, UreqHttp};
use siltir_storage::{Remembered, Settings, Updates};
use siltir_test_forge::TestForge;
use siltir_ui_update::{OldCopy, Seen, UpdateServices, Updater};
use siltir_update::signature::SecretKey;
use siltir_update::{
    Build, Form, InstallError, PendingSetup, Replacer, SourceUrls, Staged, Target,
};

use elevated::fake_elevated;
pub use elevated::{ElevatedCalls, Uninstall};
pub use forge::Serve;
use forge::forge_serving;

mod elevated;
mod forge;

/// How long a test waits for a worker thread: generous, since a loaded machine is slow.
pub const WAIT: Duration = Duration::from_secs(30);
/// When every test begins.
pub const NOW: i64 = 1_800_000_000;
pub const PAGE: &str = "https://example.invalid/releases/1.1.0";

/// How the program's replacer behaves on a restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restart {
    /// the new program starts itself
    Relaunch,
    /// the restart is refused
    Refused,
    /// an installer runs on the way out, and can't be started
    SetupRefused,
    /// an administrator's installer, and the user says no to the prompt while the app is open
    PermissionRefused,
}

/// What a test sets the rig up with.
pub struct Options {
    pub serve: Serve,
    pub build: Build,
    /// whether the updater may check on its own (the test driver turns it off)
    pub automatic: bool,
    pub remembered: Updates,
    pub failed_setup: Option<PendingSetup>,
    pub restart: Restart,
    /// the all-users copy the app found beside this one, when there is one
    pub old_copy: Option<OldCopy>,
    pub uninstall: Uninstall,
    pub elevated: ElevatedCalls,
}

impl Options {
    pub fn serving(serve: Serve) -> Self {
        Self {
            serve,
            build: Build::Release(Target::WindowsX86_64),
            automatic: false,
            remembered: Updates::default(),
            failed_setup: None,
            restart: Restart::Relaunch,
            old_copy: None,
            uninstall: Uninstall::Removed,
            elevated: ElevatedCalls::default(),
        }
    }
}

/// Puts a verified file in place by copying it to `target`, and records what it did.
pub struct Recording {
    pub target: PathBuf,
    /// the BLAKE3 hash of every file put in place
    pub replaced: Mutex<Vec<String>>,
    /// the arguments of every restart
    pub restarts: Mutex<Vec<Vec<String>>>,
    /// how often the old copy was opened again
    pub reopened: Mutex<u32>,
    restart: Restart,
}

impl Replacer for Recording {
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        if self.restart == Restart::PermissionRefused {
            return Err(InstallError::NoPermission);
        }
        std::fs::copy(file.path(), &self.target)
            .map_err(|error| InstallError::Replace(error.to_string()))?;
        self.replaced
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(file.blake3().to_owned());
        Ok(())
    }

    fn restart(&self, _program: &Path, arguments: &[String]) -> io::Result<()> {
        self.restarts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(arguments.to_vec());
        match self.restart {
            Restart::Refused | Restart::SetupRefused => {
                Err(io::Error::other("refused by the test"))
            }
            Restart::Relaunch | Restart::PermissionRefused => Ok(()),
        }
    }

    fn installs_on_restart(&self) -> bool {
        matches!(self.restart, Restart::SetupRefused | Restart::PermissionRefused)
    }

    fn reopen(&self, _program: &Path, _arguments: &[String]) -> io::Result<()> {
        *self.reopened.lock().unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
        Ok(())
    }
}

/// One test's settings, forge, clock and updater.
pub struct Rig {
    pub forge: TestForge,
    settings: Remembered,
    pub updater: Updater,
    pub replacer: Arc<Recording>,
    /// what the updater takes for the time, in seconds since the epoch
    clock: Arc<AtomicI64>,
    /// the scratch folder, kept until the rig is dropped
    _scratch: tempfile::TempDir,
}

/// What the services share with the rig: the replacer, the clock and the scratch folder.
struct Ports {
    replacer: Arc<Recording>,
    clock: Arc<AtomicI64>,
    dir: PathBuf,
}

impl Rig {
    /// What the screens show, in English.
    pub fn seen(&self) -> Seen {
        self.updater.seen(Language::English)
    }

    /// What is remembered about updates now.
    pub fn remembered(&self) -> Updates {
        self.settings.read(|settings| settings.updates.clone())
    }

    /// Sets the clock back, as a person or the network can.
    pub fn set_back(&self, time: Duration) {
        let seconds = i64::try_from(time.as_secs()).expect("a short time");
        self.clock.fetch_sub(seconds, Ordering::SeqCst);
    }

    /// Lets time pass, and whatever falls due in it end.
    pub fn pass(&self, time: Duration) {
        let seconds = i64::try_from(time.as_secs()).expect("a short time");
        self.clock.fetch_add(seconds, Ordering::SeqCst);
        self.updater.tick();
        self.updater.wait_for_work(WAIT);
    }

    pub fn serving(serve: Serve) -> Rig {
        Rig::with(Options::serving(serve))
    }

    /// The rig, started: its settings are read and its schedule planned.
    pub fn with(options: Options) -> Rig {
        let dir = tempfile::tempdir().expect("a scratch folder");
        let key = SecretKey::generate().expect("a release key");
        let forge = forge_serving(options.serve, &key);
        let replacer = Arc::new(Recording {
            target: dir.path().join("siltir.exe"),
            replaced: Mutex::default(),
            restarts: Mutex::default(),
            reopened: Mutex::default(),
            restart: options.restart,
        });
        let clock = Arc::new(AtomicI64::new(NOW));
        let ports =
            Ports { replacer: replacer.clone(), clock: clock.clone(), dir: dir.path().to_owned() };
        let services = services(&forge, &key, &options, ports);
        let begin = Settings { updates: options.remembered, ..Settings::default() };
        let settings = Remembered::new(None, begin);
        let updater = Updater::new(settings.clone(), services);
        updater.start();
        Rig { forge, settings, updater, replacer, clock, _scratch: dir }
    }
}

fn services(forge: &TestForge, key: &SecretKey, options: &Options, ports: Ports) -> UpdateServices {
    let urls =
        SourceUrls { github: forge.url("/github"), gitlab: forge.url("/gitlab"), overridden: true };
    let time = ports.clock;
    UpdateServices {
        http_for: Arc::new(|_purpose| {
            let options = HttpOptions {
                user_agent: "siltir-test".to_owned(),
                connect_timeout: Duration::from_secs(5),
                total_timeout: Some(Duration::from_secs(30)),
                https_only: false,
            };
            let http: Arc<dyn HttpClient> = Arc::new(UreqHttp::new(&options));
            Ok(http)
        }),
        sources: urls,
        keys: vec![key.public()],
        build: options.build,
        form: Form::Portable,
        current: Version::new(1, 0, 0),
        download_folder: ports.dir.join("updates"),
        replacer: ports.replacer,
        program: ports.dir.join("siltir.exe"),
        automatic_checks: options.automatic,
        failed_setup: options.failed_setup.clone(),
        clock: Arc::new(move || {
            Timestamp::from_second(time.load(Ordering::SeqCst)).expect("a time")
        }),
        local: jiff::tz::TimeZone::UTC,
        old_copy: options.old_copy.clone(),
        run_elevated: fake_elevated(options.uninstall, options.elevated.clone()),
    }
}
