/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:09.577423
+ Revised: 	2026/12/27 23:27:29.174237
*/

//! Everything one world holds, and the only way to change it.
//!
//! Every change a player makes is a [`Deed`] performed on the [`Realm`]. Nothing else touches the
//! land, the fields or what grows wild, so that playing together can later send the same deeds between computers.

pub mod belongings;
pub mod belt;
pub mod build;
pub mod chests;
pub mod clock;
pub mod deed;
pub mod finds;
pub mod goods;
pub mod laid;
pub mod taken;
pub mod wilds;

pub use belongings::Belongings;
pub use belt::{Belt, Tool};
pub use chests::Chests;
pub use clock::Clock;
pub use deed::{Deed, Edge, News, Outcome, Realm};
pub use finds::Find;
pub use goods::Good;
pub use laid::Laid;
pub use taken::Taken;
