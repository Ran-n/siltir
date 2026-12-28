/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.996973
+ Revised: 	2026/12/28 19:51:06.943440
*/

//! What the game needs from Windows: the installed-app record, replacing the running program,
//! running a program with administrator rights, the console, and the installer's running mark.
//! Knows nothing of releases or signatures.

mod console;
mod elevate;
mod fresh;
mod launch;
mod leftovers;
mod message;
mod plain;
mod probe;
mod process;
mod record;
mod replace;
mod running_mark;
mod swap;

pub use console::attach_parent_console;
pub use elevate::{
    ERROR_CANCELLED, ERROR_REFUSED_BY_POLICY, join_arguments, quote_argument, run_elevated,
};
pub use fresh::{copy_fresh, copy_new, create_fresh, write_new};
pub use launch::{launch_detached, launch_detached_in, launch_detached_pid};
pub use leftovers::remove_leftovers;
pub use message::show_message;
pub use plain::read_plain;
pub use probe::probe_beside;
pub use process::process_running_since;
pub use record::{Hive, RecordFields, UninstallEntry};
pub use replace::{replace_program, schedule_removal};
pub use running_mark::{RUNNING_MUTEX, RunningMark, folder_mutex_name};
pub use swap::{ASIDE, STAGED, StdOps, SwapOps, sibling, swap_in};
