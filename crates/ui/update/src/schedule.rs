/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:17.616516
+ Revised: 	2026/12/28 02:18:22.248176
*/

//! When the updater checks by itself: at every start, then at the times the model's schedule gives.
//! Nothing here waits: the game calls [`Updater::tick`] now and then.

use siltir_update::{Build, CHECK_INTERVAL, newer_data_wait, next_check_at};

use crate::rules::CheckOrigin;
use crate::updater::Updater;

impl Updater {
    /// Applies what the workers said, and starts a check that fell due. Called every [`POLL`].
    ///
    /// [`POLL`]: crate::rules::POLL
    pub fn tick(&self) {
        self.pump();
        self.check_if_due();
    }

    /// Plans the next check. A check for newer data that failed is made again whatever the player's
    /// switch says; otherwise there is none while automatic checks are off (the switch, a test, or a
    /// build from source).
    pub(crate) fn schedule(&self) {
        let now = self.now().as_second();
        let automatic = self.automatic();
        let mut state = self.core.state.borrow_mut();
        state.due = if state.newer_failures > 0 {
            let wait = newer_data_wait(state.newer_failures).as_secs();
            Some((now.saturating_add_unsigned(wait), CheckOrigin::NewerData))
        } else {
            let at = next_check_at(state.started, state.checked, now);
            automatic.then_some((at, CheckOrigin::Timer))
        };
    }

    fn check_if_due(&self) {
        let Some((due, origin)) = self.core.state.borrow().due else { return };
        let now = self.now().as_second();
        if now >= due {
            self.core.state.borrow_mut().due = None;
            self.check(origin);
        } else if (due - now).unsigned_abs() > CHECK_INTERVAL.as_secs() {
            // The clock was set back, which must not put the check off for as long.
            self.schedule();
        }
    }

    /// Whether automatic checks run at all for this copy and this player.
    fn automatic(&self) -> bool {
        self.core.services.automatic_checks
            && self.core.services.build != Build::Source
            && self.core.settings.read(|settings| settings.updates.check_automatically)
    }
}
