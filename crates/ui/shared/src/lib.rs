//! What every part of the screen shares: the world being played, the player, the tool in hand and
//! the means to build shapes and pictures in code.

pub mod canvas;
pub mod dice;
pub mod homeland;
pub mod sculpt;
pub mod shape;
pub mod speech;
pub mod stage;
pub mod tool;
pub mod worked;

pub use dice::Dice;
pub use homeland::{Aim, Aimed, Do, FieldChanged, Homeland, LandChanged, Me, Told, View, world_is_open};
pub use shape::{Shape, Stuff, paint};
pub use speech::Speech;
pub use stage::Stage;
pub use tool::{Hand, Tool};
pub use worked::Worked;

use bevy::prelude::*;
use bevy::shader::load_shader_library;

/// The systems and shader code the other parts build on.
pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "noise.wesl");
        app.init_state::<Stage>();
        app.init_resource::<Hand>();
        app.init_resource::<Aim>();
        homeland::build(app);
        worked::build(app);
    }
}
