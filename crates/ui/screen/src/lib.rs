/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.539780
+ Revised: 	2026/12/27 22:19:57.771731
*/

//! Everything flat on the screen: the start screen, the tools, the bag, the news and the menu.

pub mod bag;
pub mod bar;
pub mod button;
pub mod errand;
pub mod icons;
pub mod languages;
pub mod looks;
pub mod menu;
pub mod news;
pub mod status;
pub mod theme;
pub mod title;
pub mod words;

pub use errand::{Errand, WorldLine, Worlds};
pub use news::Notice;

use bevy::prelude::*;

/// Everything flat on the screen.
pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        theme::build(app);
        icons::build(app);
        words::build(app);
        errand::build(app);
        button::build(app);
        languages::build(app);
        looks::build(app);
        title::build(app);
        bar::build(app);
        bag::build(app);
        status::build(app);
        news::build(app);
        menu::build(app);
    }
}
