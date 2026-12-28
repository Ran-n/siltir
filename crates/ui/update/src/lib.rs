/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:17.384219
+ Revised: 	2026/12/28 02:18:21.833888
*/

//! Siltir's in-app updater on the player's side: what is offered, the schedule of automatic checks,
//! the threads that check and download, and the screens that show it. The rules of a release are in
//! `siltir-update`, which knows nothing of the game. The app hands over the concrete pieces through
//! [`UpdateServices`], calls [`Updater::start`], and [`Updater::quit`] once the window has closed.

mod about;
mod actions;
mod check;
mod events;
mod install;
mod plugin;
mod quit;
mod schedule;
mod services;
mod startup;
mod state;
mod strip;
mod uninstall;
mod updater;
mod view;

pub mod rules;
pub mod words;

pub use about::Papers;
pub use plugin::{DrivePlugin, NewerWorldMet, Press, Showing, UpdatePlugin};
pub use quit::{QuitPlan, Restart};
pub use services::{Clock, ElevatedRun, HttpFactory, OldCopy, Purpose, UpdateServices};
pub use updater::Updater;
pub use view::{Action, Banner, Seen, Work};
