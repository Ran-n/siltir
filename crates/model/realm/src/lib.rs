//! Everything one world holds, and the only way to change it.
//!
//! Every change a player makes is a [`Deed`] performed on the [`Realm`]. Nothing else touches the
//! land or the fields, so that playing together can later send the same deeds between computers.

pub mod belongings;
pub mod clock;
pub mod deed;

pub use belongings::Belongings;
pub use clock::Clock;
pub use deed::{Deed, News, Outcome, Realm};
