//! The menu behind Escape, and the curtain while the world grows.

use crate::icons::Icons;
use crate::theme::{Fill, Letters, Role, Style, Theme, sheet};
use crate::words::Says;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use siltir_language::{Language, Text as Words};
use siltir_ui_shared::{Speech, Stage};

/// Asks for the world to be saved and the game to end.
#[derive(Message, Clone, Copy, Debug)]
pub struct Leave;

#[derive(Component)]
struct Menu;

#[derive(Component)]
struct Curtain;

/// The list of languages that opens under the flag.
#[derive(Component)]
struct LanguageList;

/// Shows the flag of the language in use.
#[derive(Component)]
struct FlagInUse;

/// Shows the name of the language in use.
#[derive(Component)]
struct NameInUse;

/// The mark beside the language in use.
#[derive(Component)]
struct Tick(Language);

/// What a button is coloured with when nobody points at it.
#[derive(Component, Clone, Copy)]
struct Rest(Role);

pub fn build(app: &mut App) {
    app.add_message::<Leave>();
    app.add_systems(Startup, (hang_curtain, lay_out_menu));
    app.add_systems(Update, (show, colour_buttons, show_language));
    app.add_systems(OnExit(Stage::Paused), close_list);
}

fn whole_screen() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn hang_curtain(mut commands: Commands, letters: Res<Letters>) {
    let look = (Fill(Role::Raised), BackgroundColor(Color::BLACK), GlobalZIndex(3));
    let curtain = commands.spawn((Curtain, whole_screen(), look)).id();
    let words = letters.style(Style::Title, Role::Ink);
    commands.spawn((Says(Words::GrowingTheWorld), words, ChildOf(curtain)));
}

fn lay_out_menu(mut commands: Commands, letters: Res<Letters>, icons: Res<Icons>) {
    let shade = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45));
    let layer = (Menu, whole_screen(), shade, Visibility::Hidden, GlobalZIndex(4));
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

    let go_on = button(&mut commands, panel, Rest(Role::Accent));
    let words = letters.style(Style::Strong, Role::AccentInk);
    commands.spawn((Says(Words::Continue), words, ChildOf(go_on)));
    commands.entity(go_on).observe(|_: On<Activate>, mut next: ResMut<NextState<Stage>>| {
        next.set(Stage::Playing);
    });

    lay_out_languages(&mut commands, panel, (&letters, &icons));

    let leave = button(&mut commands, panel, Rest(Role::Raised));
    let words = letters.style(Style::Strong, Role::Ink);
    commands.spawn((Says(Words::SaveAndQuit), words, ChildOf(leave)));
    commands.entity(leave).observe(|_: On<Activate>, mut asked: MessageWriter<Leave>| {
        asked.write(Leave);
    });

    let small = letters.style(Style::Small, Role::Faint);
    commands.spawn((Says(Words::Controls), small, ChildOf(panel)));
}

fn button(commands: &mut Commands, parent: Entity, rest: Rest) -> Entity {
    let node = Node {
        min_height: px(48),
        padding: UiRect::axes(px(16), px(9)),
        column_gap: px(12),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(9)),
        ..default()
    };
    let look = (Fill(rest.0), BackgroundColor(Color::NONE));
    commands.spawn((Button, Hovered::default(), rest, node, look, ChildOf(parent))).id()
}

const FLAG: Vec2 = Vec2::new(36.0, 24.0);

fn flag(commands: &mut Commands, parent: Entity, picture: Handle<Image>) -> Entity {
    let node = Node { width: px(FLAG.x), height: px(FLAG.y), ..default() };
    let rim = Outline::new(px(1), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.35));
    commands.spawn((ImageNode::new(picture), node, rim, ChildOf(parent))).id()
}

fn lay_out_languages(commands: &mut Commands, panel: Entity, look: (&Letters, &Icons)) {
    let (letters, icons) = look;
    let open = button(commands, panel, Rest(Role::Raised));
    let picture = flag(commands, open, Handle::default());
    commands.entity(picture).insert(FlagInUse);
    let words = letters.style(Style::Strong, Role::Ink);
    commands.spawn((NameInUse, Text::default(), words, ChildOf(open)));
    commands.entity(open).observe(
        |_: On<Activate>, mut list: Single<&mut Node, With<LanguageList>>| {
            list.display =
                if list.display == Display::None { Display::Flex } else { Display::None };
        },
    );
    let node = Node {
        display: Display::None,
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        padding: UiRect::left(px(24)),
        ..default()
    };
    let list = commands.spawn((LanguageList, node, ChildOf(panel))).id();
    for language in Language::ALL {
        let one = button(commands, list, Rest(Role::Raised));
        flag(commands, one, icons.flags.get(&language).cloned().unwrap_or_default());
        let words = letters.style(Style::Body, Role::Ink);
        commands.spawn((Text::new(language.own_name()), words, ChildOf(one)));
        let mark = Node { width: px(9), height: px(9), border_radius: BorderRadius::MAX, ..default() };
        let mark = (Tick(language), mark, Fill(Role::Accent), BackgroundColor(Color::NONE));
        commands.spawn((mark, ChildOf(one)));
        commands.entity(one).observe(
            move |_: On<Activate>,
                  mut speech: ResMut<Speech>,
                  mut list: Single<&mut Node, With<LanguageList>>| {
                speech.set_if_neq(Speech(language));
                list.display = Display::None;
            },
        );
    }
}

fn close_list(mut list: Single<&mut Node, With<LanguageList>>) {
    list.display = Display::None;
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

fn colour_buttons(
    theme: Res<Theme>,
    mut buttons: Query<(&Rest, &Hovered, &mut BackgroundColor), Changed<Hovered>>,
) {
    for (rest, hovered, mut colour) in &mut buttons {
        let plain = theme.role(rest.0);
        let pointed = plain.mix(&theme.ink, 0.16);
        colour.0 = if hovered.get() { pointed } else { plain };
    }
}

fn show_language(
    speech: Res<Speech>,
    icons: Res<Icons>,
    mut picture: Single<&mut ImageNode, With<FlagInUse>>,
    mut name: Single<&mut Text, With<NameInUse>>,
    mut ticks: Query<(&Tick, &mut Visibility)>,
) {
    if !speech.is_changed() {
        return;
    }
    picture.image = icons.flags.get(&speech.0).cloned().unwrap_or_default();
    speech.0.own_name().clone_into(&mut name.0);
    for (tick, mut sight) in &mut ticks {
        *sight = if tick.0 == speech.0 { Visibility::Inherited } else { Visibility::Hidden };
    }
}
