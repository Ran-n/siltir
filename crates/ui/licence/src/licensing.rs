/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:20.467908
+ Revised: 	2026/12/29 11:13:05.388909
*/

//! Asks the licence server without holding up the game, and says where the licence stands.

use crate::lock::KeyWanted;
use bevy::prelude::*;
use jiff::Timestamp;
use siltir_licence::{
    Answer, Background, Client, Notice, Outcome, Standing, can_be_checked, minutes_left,
    notice_for, standing,
};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Seconds between looks at the saved licence, which can run out while the game is open.
const LOOK: f32 = 1.0;
/// How long a new trial may take to begin before the player is told to connect.
const TRIAL_BEGINS_WITHIN: Duration = Duration::from_secs(5);

/// Something asked of the licence server. It carries a key, so it is never written to a log.
#[derive(Message, Clone, PartialEq, Eq)]
pub enum Ask {
    Activate(String),
    Check,
}

/// Where the trial stands on a computer without a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trial {
    /// The server is being asked for the first time.
    Starting,
    /// The server could not be asked yet.
    NotStarted,
    /// It runs, with this many minutes left.
    Left(u64),
}

/// What the screens show about the licence. By default it holds and there is nothing to say.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// Whether nothing may be played.
    pub locked: bool,
    /// Whether the server is being asked.
    pub busy: bool,
    pub said: Option<Notice>,
    /// Whether asking the server again can change anything.
    pub can_check: bool,
    /// Where a licence that holds stands.
    pub standing: Option<Standing>,
    pub trial: Option<Trial>,
}

enum News {
    /// What came of something that was asked.
    Answered(Answer),
    /// The daily check found something else than before.
    Changed,
}

/// This computer's licence and the requests under way.
#[derive(Resource)]
pub struct Licensing {
    client: Arc<Client>,
    tell: Sender<News>,
    news: Mutex<Receiver<News>>,
    busy: bool,
    /// What the last request came back with, for as long as it is worth telling.
    answer: Option<Answer>,
    checks: Checks,
    /// Since when a new trial has had the chance to begin.
    began: Option<Instant>,
    /// Whether anything was heard since the game opened.
    heard: bool,
    /// There is no trial in a virtual machine, and the player is told why.
    in_virtual_machine: bool,
}

impl Licensing {
    #[must_use]
    pub fn new(client: Arc<Client>) -> Self {
        let (tell, news) = mpsc::channel();
        let checks = Checks::default();
        Self {
            client,
            tell,
            news: Mutex::new(news),
            busy: false,
            answer: None,
            checks,
            began: None,
            heard: false,
            in_virtual_machine: false,
        }
    }

    /// The same on a virtual machine.
    #[must_use]
    pub fn on_virtual_machine(self) -> Self {
        Self { in_virtual_machine: true, ..self }
    }

    /// Whether the game may be played now, on a licence or on the trial. It never goes online.
    #[must_use]
    pub fn holds(&self) -> bool {
        self.client.status().may_run()
    }

    /// The daily check, to be stopped once the game has closed.
    #[must_use]
    pub fn checks(&self) -> Checks {
        self.checks.clone()
    }

    /// The page that says how to get a key.
    #[must_use]
    pub fn key_page(&self) -> String {
        self.client.get_key_url()
    }

    /// What there is to show at this moment.
    #[must_use]
    pub fn seen(&self) -> Seen {
        let status = self.client.status();
        let said = match &self.answer {
            Some(Err(notice)) => Some(notice.clone()),
            Some(Ok(outcome)) if !outcome.may_run() => notice_for(outcome),
            _ => notice_for(&status),
        };
        let trial = self.trial(&status);
        let said = match said {
            Some(Notice::TrialNotStarted) if trial == Some(Trial::Starting) => None,
            Some(Notice::AskForKey) if self.in_virtual_machine => Some(Notice::NoTrialHere),
            said => said,
        };
        Seen {
            locked: !status.may_run(),
            busy: self.busy,
            said,
            can_check: can_be_checked(&status),
            standing: standing(&status, Timestamp::now()),
            trial,
        }
    }

    fn trial(&self, status: &Outcome) -> Option<Trial> {
        if *status == Outcome::TrialNotStarted {
            let in_time = self.began.is_none_or(|began| began.elapsed() < TRIAL_BEGINS_WITHIN);
            return Some(if in_time && !self.heard { Trial::Starting } else { Trial::NotStarted });
        }
        minutes_left(status).map(Trial::Left)
    }

    fn start_checks(&mut self) {
        self.began = Some(Instant::now());
        let tell = self.tell.clone();
        // When nobody listens any more the game is closing.
        let changed = move |_| drop(tell.send(News::Changed));
        match Background::spawn(self.client.clone(), changed) {
            Ok(checks) => self.checks.hold(checks),
            Err(error) => error!("the licence can't be checked in the background: {error}"),
        }
    }

    fn ask(&mut self, asked: Ask) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.answer = None;
        let (client, tell) = (self.client.clone(), self.tell.clone());
        let work = move || {
            let request = || match asked {
                Ask::Activate(key) => siltir_licence::activate(&client, &key),
                Ask::Check => siltir_licence::check(&client),
            };
            // Without an answer nothing could be pressed any more. The panic itself is in the log.
            let answer = catch_unwind(AssertUnwindSafe(request));
            let answer = answer.unwrap_or(Err(Notice::NotConfirmed));
            drop(tell.send(News::Answered(answer)));
        };
        if let Err(error) = std::thread::Builder::new().name("siltir-licence".into()).spawn(work) {
            error!("the licence server can't be asked: {error}");
            self.busy = false;
            self.answer = Some(Err(Notice::NotConfirmed));
        }
    }

    /// Forgets what the last request came back with.
    fn forget_answer(&mut self) {
        self.answer = None;
    }

    /// Takes in what the threads found. The answer is whether there was anything.
    fn listen(&mut self) -> bool {
        let news = self.news.get_mut().unwrap_or_else(PoisonError::into_inner);
        let news: Vec<News> = news.try_iter().collect();
        if news.is_empty() {
            return false;
        }
        self.heard = true;
        // What was heard before is out of date, but an answer that came just now has yet to be told.
        self.answer = None;
        for one in news {
            if let News::Answered(answer) = one {
                self.busy = false;
                self.answer = Some(answer);
            }
        }
        true
    }
}

/// The daily check while the game is open. Every clone is the same one.
#[derive(Clone, Default)]
pub struct Checks(Arc<Mutex<Option<Background>>>);

impl Checks {
    fn hold(&self, checks: Background) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(checks);
    }

    /// Stops the check and waits for one under way, but no longer than `limit`: a server that
    /// doesn't answer can take half a minute. The answer is whether it had stopped by then.
    #[must_use]
    pub fn stop(&self, limit: Duration) -> bool {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        let Some(checks) = held else { return true };
        let (done, stopped) = mpsc::channel();
        let stop = move || {
            checks.stop();
            // Nobody listens any more once the wait has given up.
            let _ = done.send(());
        };
        if let Err(error) =
            std::thread::Builder::new().name("siltir-licence-stop".into()).spawn(stop)
        {
            // The check went with the thread that never began, which stops it too.
            warn!("the licence check was stopped without a thread of its own: {error}");
        }
        !matches!(stopped.recv_timeout(limit), Err(mpsc::RecvTimeoutError::Timeout))
    }
}

pub fn build(app: &mut App) {
    app.add_message::<Ask>();
    app.init_resource::<Seen>();
    app.add_systems(Startup, |licensing: Option<ResMut<Licensing>>| {
        if let Some(mut licensing) = licensing {
            licensing.start_checks();
        }
    });
    app.add_systems(Update, drive.run_if(resource_exists::<Licensing>));
}

fn drive(
    mut licensing: ResMut<Licensing>,
    mut asked: MessageReader<Ask>,
    (mut seen, wanted): (ResMut<Seen>, Res<KeyWanted>),
    (time, mut since): (Res<Time<Real>>, Local<f32>),
) {
    let mut touched = licensing.listen();
    if wanted.is_changed() && !wanted.0 {
        // A key mistyped during the trial is no news once the player went back to the game.
        licensing.forget_answer();
        touched = true;
    }
    for ask in asked.read() {
        licensing.ask(ask.clone());
        touched = true;
    }
    *since += time.delta_secs();
    if touched || *since >= LOOK {
        *since = 0.0;
        seen.set_if_neq(licensing.seen());
    }
}
