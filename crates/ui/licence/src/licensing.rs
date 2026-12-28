/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:20.467908
+ Revised: 	2026/12/28 11:19:20.467908
*/

//! Asks the licence server without holding up the game, and says where the licence stands.

use bevy::prelude::*;
use jiff::Timestamp;
use siltir_licence::{
    Answer, Background, Client, Notice, Standing, can_be_checked, notice_for, standing,
};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// Seconds between looks at the saved licence, which can run out while the game is open.
const LOOK: f32 = 1.0;

/// Something asked of the licence server. It carries a key, so it is never written to a log.
#[derive(Message, Clone, PartialEq, Eq)]
pub enum Ask {
    Activate(String),
    Check,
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
}

impl Licensing {
    #[must_use]
    pub fn new(client: Arc<Client>) -> Self {
        let (tell, news) = mpsc::channel();
        let checks = Checks::default();
        Self { client, tell, news: Mutex::new(news), busy: false, answer: None, checks }
    }

    /// Whether the saved licence holds now. It never goes online.
    #[must_use]
    pub fn holds(&self) -> bool {
        self.client.status().is_licensed()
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
            Some(Ok(outcome)) if !outcome.is_licensed() => notice_for(outcome),
            _ => notice_for(&status),
        };
        Seen {
            locked: !status.is_licensed(),
            busy: self.busy,
            said,
            can_check: can_be_checked(&status),
            standing: standing(&status, Timestamp::now()),
        }
    }

    fn start_checks(&self) {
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
            let answer = match asked {
                Ask::Activate(key) => siltir_licence::activate(&client, &key),
                Ask::Check => siltir_licence::check(&client),
            };
            drop(tell.send(News::Answered(answer)));
        };
        if let Err(error) = std::thread::Builder::new().name("siltir-licence".into()).spawn(work) {
            error!("the licence server can't be asked: {error}");
            self.busy = false;
            self.answer = Some(Err(Notice::NotConfirmed));
        }
    }

    /// Takes in what the threads found. The answer is whether there was anything.
    fn listen(&mut self) -> bool {
        let news = self.news.get_mut().unwrap_or_else(PoisonError::into_inner);
        let Some(last) = news.try_iter().last() else { return false };
        self.answer = match last {
            News::Answered(answer) => {
                self.busy = false;
                Some(answer)
            }
            News::Changed => None,
        };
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
    app.add_systems(Startup, |licensing: Option<Res<Licensing>>| {
        if let Some(licensing) = licensing {
            licensing.start_checks();
        }
    });
    app.add_systems(Update, drive.run_if(resource_exists::<Licensing>));
}

fn drive(
    mut licensing: ResMut<Licensing>,
    mut asked: MessageReader<Ask>,
    mut seen: ResMut<Seen>,
    (time, mut since): (Res<Time<Real>>, Local<f32>),
) {
    let mut touched = licensing.listen();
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
