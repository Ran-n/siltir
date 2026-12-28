/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:17.230916
+ Revised: 	2026/12/28 02:18:21.616165
*/

//! The workers' messages: the threads send [`Event`]s over channels, and a timer on the UI thread
//! drains them while a worker runs. Nothing in a worker touches the window or the updater.

use std::sync::mpsc::{Receiver, Sender, TryRecvError};

use crate::rules::OldCopyRemoval;
use crate::state::Event;
use crate::updater::Updater;

const LOG: &str = "siltir::update";

/// Hands an event to the UI thread's drain. A send that finds nobody listening is logged: the
/// updater that asked for the work has gone, so nothing is lost by it.
pub(crate) fn tell(sender: &Sender<Event>, event: Event) {
    if sender.send(event).is_err() {
        tracing::info!(target: LOG, "a worker's message had nobody left to read it");
    }
}

/// Reads everything a receiver holds now; a receiver whose thread has ended adds `lost`.
pub(crate) fn drain(receiver: &Receiver<Event>, lost: Event, out: &mut Vec<Event>) {
    loop {
        match receiver.try_recv() {
            Ok(event) => out.push(event),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                out.push(lost);
                return;
            }
        }
    }
}

impl Updater {
    /// Applies everything the workers said.
    pub(crate) fn pump(&self) {
        for event in self.collect_events() {
            self.apply(event);
        }
    }

    fn collect_events(&self) -> Vec<Event> {
        let state = self.core.state.borrow();
        let mut events = Vec::new();
        if let Some(run) = &state.check {
            drain(&run.events, Event::CheckLost, &mut events);
        }
        if let Some(run) = &state.download {
            drain(&run.events, Event::DownloadLost, &mut events);
        }
        if let Some(run) = &state.uninstall {
            drain(&run.events, Event::OldCopyRemoved(Err(OldCopyRemoval::Failed)), &mut events);
        }
        events
    }

    fn apply(&self, event: Event) {
        match event {
            Event::Checked(status) => self.finish_check(status),
            Event::CheckLost => self.check_lost(),
            Event::Progress(step) => self.progress(step),
            Event::Installing => self.installing(),
            Event::Done(result) => self.finish_download(result),
            Event::DownloadLost => self.download_lost(),
            Event::OldCopyRemoved(result) => self.finish_removal(result),
        }
    }
}
