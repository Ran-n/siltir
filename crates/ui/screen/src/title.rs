/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.065585
+ Revised: 	2026/12/28 11:19:18.986190
*/

//! The start screen: the saved worlds, and the form for a new one.

use crate::button::{self, button, whole_screen, worded};
use crate::errand::{Errand, WorldLine, Worlds};
use crate::icons::Icons;
use crate::languages::{self, Shows};
use crate::looks;
use crate::room::AboveFoot;
use crate::theme::{Fill, Letters, Role, Style, Theme, sheet};
use crate::words::Says;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::{Activate, TextInput};
use siltir_language::Text as Words;
use siltir_ui_shared::{ListOpen, Speech, Stage};

/// The longest name or seed there is room for.
const LONGEST: usize = 40;

/// What the start screen shows.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Worlds,
    NewWorld,
}

/// The whole start screen.
#[derive(Component)]
struct Title;

/// The list of worlds, which can be longer than the screen.
#[derive(Component)]
struct Shelf;

#[derive(Component)]
struct NameField;

#[derive(Component)]
struct SeedField;

pub fn build(app: &mut App) {
    app.init_resource::<Page>();
    app.add_systems(OnEnter(Stage::Title), |mut page: ResMut<Page>| *page = Page::Worlds);
    app.add_systems(OnExit(Stage::Title), take_down);
    // What is typed for a new world outlives a change of language; the list has days to say again.
    let said_anew = resource_changed::<Speech>.and_then(resource_equals(Page::Worlds));
    let changed = resource_changed::<Page>.or_else(resource_changed::<Worlds>).or_else(said_anew);
    app.add_systems(
        Update,
        (
            (take_down, lay_out).chain().run_if(changed),
            answer_keys
                .run_if(resource_equals(Page::NewWorld).and_then(resource_equals(ListOpen(false)))),
            scroll,
        )
            .chain()
            .run_if(in_state(Stage::Title)),
    );
    app.add_systems(Update, follow_theme);
}

fn take_down(title: Query<Entity, With<Title>>, mut commands: Commands) {
    title.iter().for_each(|title| commands.entity(title).despawn());
}

/// The means to lay out the start screen.
#[derive(bevy::ecs::system::SystemParam)]
struct Table<'w, 's> {
    commands: Commands<'w, 's>,
    letters: Res<'w, Letters>,
    icons: Res<'w, Icons>,
    speech: Res<'w, Speech>,
    theme: Res<'w, Theme>,
}

fn lay_out(page: Res<Page>, worlds: Res<Worlds>, mut table: Table) {
    let look = (Fill(Role::Raised), BackgroundColor(Color::NONE), GlobalZIndex(2));
    let title = table.commands.spawn((Title, AboveFoot, whole_screen(), look)).id();
    let corner = Node {
        position_type: PositionType::Absolute,
        top: px(18),
        right: px(18),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::FlexEnd,
        row_gap: px(8),
        ..default()
    };
    let corner = table.commands.spawn((corner, GlobalZIndex(3), ChildOf(title))).id();
    let Table { commands, letters, icons, .. } = &mut table;
    languages::lay_out(commands, corner, (letters, icons), Shows::Flag);

    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(18),
        ..default()
    };
    let column = commands.spawn((column, ChildOf(title))).id();
    let name = letters.style(Style::Name, Role::Ink);
    commands.spawn((Text::new("Siltir"), name, ChildOf(column)));
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        width: px(520),
        padding: UiRect::all(px(24)),
        row_gap: px(14),
        ..default()
    };
    let panel = commands.spawn((sheet(node), ChildOf(column))).id();
    match *page {
        Page::Worlds => table.worlds(panel, &worlds.0),
        Page::NewWorld => table.new_world(panel),
    }
}

impl Table<'_, '_> {
    fn worlds(&mut self, panel: Entity, worlds: &[WorldLine]) {
        let new = (Role::Accent, Words::NewWorld);
        let new = worded(&mut self.commands, panel, &self.letters, new);
        self.commands.entity(new).observe(|_: On<Activate>, mut page: ResMut<Page>| {
            *page = Page::NewWorld;
        });
        if !worlds.is_empty() {
            let small = self.letters.style(Style::Small, Role::Faint);
            self.commands.spawn((Says(Words::YourWorlds), small, ChildOf(panel)));
            let shelf = Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                max_height: vh(34),
                overflow: Overflow::scroll_y(),
                ..default()
            };
            let shelf = self.commands.spawn((Shelf, shelf, ChildOf(panel))).id();
            worlds.iter().for_each(|world| self.world(shelf, world));
        }
        looks::lay_out(&mut self.commands, panel, &self.letters);
        let row = Node { column_gap: px(8), ..default() };
        let row = self.commands.spawn((row, ChildOf(panel))).id();
        let about = button::about_door(&mut self.commands, row, &self.letters);
        let quit = worded(&mut self.commands, row, &self.letters, (Role::Raised, Words::Quit));
        for half in [about, quit] {
            self.commands.entity(half).entry::<Node>().and_modify(|mut node| {
                node.flex_grow = 1.0;
                node.flex_basis = px(0);
            });
        }
        self.commands.entity(quit).observe(|_: On<Activate>, mut asked: MessageWriter<Errand>| {
            asked.write(Errand::Quit);
        });
    }

    fn world(&mut self, shelf: Entity, world: &WorldLine) {
        let node = Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            min_height: px(48),
            padding: UiRect::axes(px(16), px(9)),
            border_radius: BorderRadius::all(px(9)),
            ..default()
        };
        let (name, day) = match &world.told {
            Ok(told) => told,
            Err(why) => {
                let words = self.letters.style(Style::Small, Role::Faint);
                let line = self.commands.spawn((node, ChildOf(shelf))).id();
                self.commands.spawn((Says(*why), words, ChildOf(line)));
                return;
            }
        };
        let one = button(&mut self.commands, shelf, Role::Raised);
        self.commands.entity(one).insert(node);
        let words = self.letters.style(Style::Strong, Role::Ink);
        self.commands.spawn((Text::new(name.clone()), words, ChildOf(one)));
        let day = self.speech.say_with(Words::OnDay, &[&day.to_string()]);
        let words = self.letters.style(Style::Small, Role::Faint);
        self.commands.spawn((Text::new(day), words, ChildOf(one)));
        let folder = world.folder.clone();
        self.commands.entity(one).observe(
            move |_: On<Activate>, mut asked: MessageWriter<Errand>| {
                asked.write(Errand::Open(folder.clone()));
            },
        );
    }

    fn new_world(&mut self, panel: Entity) {
        let heading = self.letters.style(Style::Title, Role::Ink);
        self.commands.spawn((Says(Words::NewWorld), heading, ChildOf(panel)));
        let name = self.field(panel, Words::WorldName, self.speech.say(Words::NewWorldName));
        self.commands.entity(name).insert((NameField, AutoFocus));
        let seed = self.field(panel, Words::Seed, "");
        self.commands.entity(seed).insert(SeedField);
        let small = self.letters.style(Style::Small, Role::Faint);
        self.commands.spawn((Says(Words::SeedHelp), small, ChildOf(panel)));
        let create = (Role::Accent, Words::Create);
        let create = worded(&mut self.commands, panel, &self.letters, create);
        self.commands.entity(create).observe(|_: On<Activate>, mut commands: Commands| {
            commands.run_system_cached(create_world);
        });
        let back = (Role::Raised, Words::Back);
        let back = worded(&mut self.commands, panel, &self.letters, back);
        self.commands.entity(back).observe(|_: On<Activate>, mut page: ResMut<Page>| {
            *page = Page::Worlds;
        });
    }

    fn field(&mut self, panel: Entity, label: Words, start: &str) -> Entity {
        let small = self.letters.style(Style::Small, Role::Faint);
        self.commands.spawn((Says(label), small, ChildOf(panel)));
        let node = Node {
            flex_shrink: 0.0,
            padding: UiRect::axes(px(14), px(11)),
            border_radius: BorderRadius::all(px(9)),
            overflow: Overflow::clip_x(),
            ..default()
        };
        let text = EditableText { max_characters: Some(LONGEST), ..EditableText::new(start) };
        let look = (node, Fill(Role::Raised), BackgroundColor(Color::NONE), cursor(&self.theme));
        let words = self.letters.style(Style::Body, Role::Ink);
        let layout = TextLayout::no_wrap();
        self.commands.spawn((TextInput, text, look, words, layout, ChildOf(panel))).id()
    }
}

/// The cursor of a text field in the colours in use.
#[must_use]
pub fn cursor(theme: &Theme) -> TextCursorStyle {
    TextCursorStyle {
        color: theme.ink,
        selection_color: theme.accent,
        selected_text_color: Some(theme.accent_ink),
        ..default()
    }
}

fn follow_theme(theme: Res<Theme>, mut fields: Query<&mut TextCursorStyle>) {
    if theme.is_changed() {
        fields.iter_mut().for_each(|mut field| *field = cursor(&theme));
    }
}

fn create_world(
    name: Single<&EditableText, With<NameField>>,
    seed: Single<&EditableText, With<SeedField>>,
    speech: Res<Speech>,
    mut asked: MessageWriter<Errand>,
) {
    let typed = |field: &EditableText| field.value().to_string().trim().to_owned();
    let name = Some(typed(&name)).filter(|name| !name.is_empty());
    let name = name.unwrap_or_else(|| speech.say(Words::NewWorldName).to_owned());
    asked.write(Errand::Create { name, seed: typed(&seed) });
}

fn answer_keys(keys: Res<ButtonInput<KeyCode>>, mut page: ResMut<Page>, mut commands: Commands) {
    if keys.just_pressed(KeyCode::Escape) {
        *page = Page::Worlds;
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        commands.run_system_cached(create_world);
    }
}

fn scroll(
    wheel: Res<AccumulatedMouseScroll>,
    mut shelves: Query<(&mut ScrollPosition, &ComputedNode), With<Shelf>>,
) {
    for (mut place, node) in &mut shelves {
        let hidden = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
        let wanted = (place.y - wheel.delta.y * 54.0).clamp(0.0, hidden.max(0.0));
        if (wanted - place.y).abs() > 0.01 {
            place.y = wanted;
        }
    }
}
