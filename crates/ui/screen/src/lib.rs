//! What is written over the world: the tools, the bag, the news and the menu.

pub mod bar;
pub mod icons;
pub mod menu;
pub mod news;
pub mod status;
pub mod theme;
pub mod words;

pub use menu::Leave;
pub use news::Notice;

use bevy::prelude::*;

/// Everything flat on the screen.
pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        theme::build(app);
        icons::build(app);
        words::build(app);
        bar::build(app);
        status::build(app);
        news::build(app);
        menu::build(app);
    }
}
