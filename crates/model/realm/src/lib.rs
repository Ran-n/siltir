/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.577423
+ Revised: 	2026/12/27 19:49:09.577423
*/

//! Everything one world holds, and the only way to change it.
//!
//! Every change a player makes is a [`Deed`] performed on the [`Realm`]. Nothing else touches the
//! land, the fields or what grows wild, so that playing together can later send the same deeds between computers.

pub mod belongings;
pub mod clock;
pub mod deed;
pub mod finds;
pub mod taken;
pub mod wilds;

pub use belongings::Belongings;
pub use clock::Clock;
pub use deed::{Deed, Edge, News, Outcome, Realm};
pub use finds::Find;
pub use taken::Taken;
