/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.691778
+ Revised: 	2026/12/28 19:51:11.343084
*/

//! The menu behind Escape, and the curtain while the world grows.

use crate::button::{about_door, whole_screen, worded};
use crate::errand::Errand;
use crate::icons::Icons;
use crate::languages::{self, Shows};
use crate::looks;
use crate::room::AboveFoot;
use crate::sight;
use crate::theme::{Fill, Letters, Role, Style, sheet};
use crate::words::Says;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_language::Text as Words;
use siltir_ui_shared::Stage;

#[derive(Component)]
struct Menu;

#[derive(Component)]
struct Curtain;

pub fn build(app: &mut App) {
    app.add_systems(Startup, (hang_curtain, lay_out));
    app.add_systems(Update, show);
    app.add_systems(OnExit(Stage::Paused), languages::close);
}

fn hang_curtain(mut commands: Commands, letters: Res<Letters>) {
    let look = (Fill(Role::Raised), BackgroundColor(Color::BLACK), GlobalZIndex(3));
    let curtain = commands.spawn((Curtain, whole_screen(), look, Visibility::Hidden)).id();
    let words = letters.style(Style::Title, Role::Ink);
    commands.spawn((Says(Words::GrowingTheWorld), words, ChildOf(curtain)));
}

fn lay_out(mut commands: Commands, letters: Res<Letters>, icons: Res<Icons>) {
    let shade = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45));
    let layer = (Menu, AboveFoot, whole_screen(), shade, Visibility::Hidden, GlobalZIndex(4));
    let menu = commands.spawn(layer).id();
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        width: px(460),
        padding: UiRect::all(px(28)),
        row_gap: px(14),
        ..default()
    };
    let panel = commands.spawn((sheet(node), ChildOf(menu))).id();
    commands.spawn((Says(Words::Paused), letters.style(Style::Title, Role::Ink), ChildOf(panel)));

    let go_on = worded(&mut commands, panel, &letters, (Role::Accent, Words::Continue));
    commands.entity(go_on).observe(|_: On<Activate>, mut next: ResMut<NextState<Stage>>| {
        next.set(Stage::Playing);
    });
    looks::lay_out(&mut commands, panel, &letters);
    sight::lay_out(&mut commands, panel, &letters);
    languages::lay_out(&mut commands, panel, (&letters, &icons), Shows::FlagAndName);
    about_door(&mut commands, panel, &letters);
    let leave = worded(&mut commands, panel, &letters, (Role::Raised, Words::SaveAndLeave));
    commands.entity(leave).observe(|_: On<Activate>, mut asked: MessageWriter<Errand>| {
        asked.write(Errand::Leave);
    });
    let small = letters.style(Style::Small, Role::Faint);
    commands.spawn((Says(Words::Controls), small, ChildOf(panel)));
}

type Layer<'w, 's, This, Other> =
    Single<'w, 's, &'static mut Visibility, (With<This>, Without<Other>)>;

fn show(
    stage: Res<State<Stage>>,
    mut menu: Layer<Menu, Curtain>,
    mut curtain: Layer<Curtain, Menu>,
) {
    let sight = |shown: bool| if shown { Visibility::Inherited } else { Visibility::Hidden };
    menu.set_if_neq(sight(*stage.get() == Stage::Paused));
    curtain.set_if_neq(sight(*stage.get() == Stage::Growing));
}
