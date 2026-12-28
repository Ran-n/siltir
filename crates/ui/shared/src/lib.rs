/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.795929
+ Revised: 	2026/12/28 19:51:12.152140
*/

//! What every part of the screen shares: the world being played, the player, the tool in hand and
//! the means to build shapes and pictures in code.

pub mod canvas;
pub mod dice;
pub mod goods;
pub mod homeland;
pub mod pieces;
pub mod sculpt;
pub mod shape;
pub mod sight;
pub mod small;
pub mod speech;
pub mod stage;
pub mod style;
pub mod tool;
pub mod worked;

pub use dice::Dice;
pub use homeland::{
    Aim, Aimed, BuiltChanged, Caught, Do, FieldChanged, Homeland, LandChanged, Me, OpenChest, Told,
    View, WildChanged, world_is_open,
};
pub use shape::{Shape, Stuff, paint};
pub use sight::FieldOfView;
pub use speech::Speech;
pub use stage::{AboutOpen, ListOpen, Stage, world_goes_on};
pub use style::{Drawn, Look};
pub use tool::{Hand, Tool, place_pressed, thrown_amount};
pub use worked::Worked;

use bevy::prelude::*;
use bevy::shader::load_shader_library;

/// The systems and shader code the other parts build on.
pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "noise.wesl");
        app.init_state::<Stage>();
        app.init_resource::<AboutOpen>();
        app.init_resource::<ListOpen>();
        app.init_resource::<Hand>();
        app.init_resource::<Aim>();
        app.init_resource::<FieldOfView>();
        style::build(app);
        homeland::build(app);
        worked::build(app);
    }
}
