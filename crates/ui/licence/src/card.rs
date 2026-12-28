/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:20.288803
+ Revised: 	2026/12/28 18:00:31.517369
*/

//! The screen that asks for a key. It covers everything, also a world that is open behind it.

use crate::licensing::{Ask, Seen, Trial};
use crate::lock::KeyWanted;
use crate::section::check_words;
use crate::words;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::{EditableText, EditableTextSystems, TextEdit, TextReadWriteMode};
use bevy::ui_widgets::{Activate, TextInput};
use siltir_language::Text as Words;
use siltir_licence::{KEY_HINT, LONGEST_KEY};
use siltir_ui_screen::button::{Usable, about_door, whole_screen, worded};
use siltir_ui_screen::icons::Icons;
use siltir_ui_screen::languages::{self, Shows};
use siltir_ui_screen::room::AboveFoot;
use siltir_ui_screen::theme::{Fill, Letters, Role, Style, Theme, Written, sheet};
use siltir_ui_screen::title::cursor;
use siltir_ui_screen::words::Says;
use siltir_ui_screen::{Errand, Notice};
use siltir_ui_shared::{AboutOpen, ListOpen, Speech, Stage};

/// The address of the page that says how to get a key.
#[derive(Resource, Clone, Debug, Default)]
pub struct KeyPage(pub String);

/// The field a key is typed in.
#[derive(Component)]
pub struct KeyField;

/// The whole screen.
#[derive(Component)]
struct Card;

/// A part that isn't always there.
#[derive(Component)]
enum Part {
    /// All of it but the languages.
    Panel,
    /// What is there instead while the trial starts.
    Start,
    /// The way back to a game that may still be played.
    Back,
}

/// What the field shows while it is empty.
#[derive(Component)]
struct Hint;

/// What there is to say about the licence.
#[derive(Component)]
struct Said;

#[derive(Component)]
struct Support;

#[derive(Component)]
struct CheckButton;

/// One of the dots that move while the server is being asked.
#[derive(Component)]
struct Dot(f32);

const DOTS: [f32; 3] = [0.0, 1.0, 2.0];

pub fn build(app: &mut App) {
    app.init_resource::<KeyPage>();
    app.add_systems(OnExit(Stage::Locked), take_down);
    app.add_systems(
        Update,
        (
            lay_out.run_if(|cards: Query<(), With<Card>>| cards.is_empty()),
            // Not while the page about the game or the languages lie over the field.
            (answer_enter, answer_escape).run_if(
                resource_equals(AboutOpen(false)).and_then(resource_equals(ListOpen(false))),
            ),
            (say, show_work, name_check, show_parts, hold_field, move_dots, show_hint),
        )
            .chain()
            .run_if(in_state(Stage::Locked)),
    );
    app.add_systems(PostUpdate, write_large.before(EditableTextSystems));
}

fn take_down(cards: Query<Entity, With<Card>>, mut commands: Commands) {
    cards.iter().for_each(|card| commands.entity(card).despawn());
}

/// The means to lay out the screen.
#[derive(bevy::ecs::system::SystemParam)]
struct Table<'w, 's> {
    commands: Commands<'w, 's>,
    letters: Res<'w, Letters>,
    icons: Res<'w, Icons>,
    theme: Res<'w, Theme>,
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        row_gap: px(gap),
        ..default()
    }
}

fn row(gap: f32) -> Node {
    Node { align_items: AlignItems::Center, column_gap: px(gap), ..default() }
}

fn lay_out(mut table: Table) {
    let look = (Fill(Role::Raised), BackgroundColor(Color::NONE), GlobalZIndex(5));
    // It lies over a world and its menus, which must not be reached through it.
    let layer = (Card, AboveFoot, whole_screen(), look, Pickable::default());
    let card = table.commands.spawn(layer).id();
    let corner = Node {
        position_type: PositionType::Absolute,
        top: px(18),
        right: px(18),
        align_items: AlignItems::FlexEnd,
        ..column(8.0)
    };
    let corner = table.commands.spawn((corner, GlobalZIndex(6), ChildOf(card))).id();
    let Table { commands, letters, icons, .. } = &mut table;
    languages::lay_out(commands, corner, (letters, icons), Shows::Flag);

    let node = Node { width: px(460), padding: UiRect::all(px(28)), ..column(14.0) };
    let panel = table.commands.spawn((Part::Panel, sheet(node), ChildOf(card))).id();
    let node = Node { padding: UiRect::all(px(28)), ..default() };
    let start = table.commands.spawn((Part::Start, sheet(node), ChildOf(card))).id();
    let strong = table.letters.style(Style::Strong, Role::Ink);
    table.commands.spawn((Says(Words::LicenceTrialStarting), strong, ChildOf(start)));
    table.heading(panel);
    table.field(panel);
    table.requests(panel);
    table.ways_out(panel);
    let small = table.letters.style(Style::Small, Role::Faint);
    table.commands.spawn((Support, Text::default(), small, ChildOf(panel)));
}

impl Table<'_, '_> {
    fn heading(&mut self, panel: Entity) {
        let line = self.commands.spawn((row(12.0), ChildOf(panel))).id();
        let node = Node { width: px(44), height: px(44), flex_shrink: 0.0, ..default() };
        self.commands.spawn((ImageNode::new(self.icons.key.clone()), node, ChildOf(line)));
        let name = self.letters.style(Style::Title, Role::Ink);
        self.commands.spawn((Text::new(siltir_about::DISPLAY_NAME), name, ChildOf(line)));
        let strong = self.letters.style(Style::Strong, Role::Ink);
        self.commands.spawn((Says(Words::LicenceTitle), strong, ChildOf(panel)));
        let body = self.letters.style(Style::Body, Role::Ink);
        self.commands.spawn((Said, Text::default(), body, ChildOf(panel)));
    }

    fn field(&mut self, panel: Entity) {
        let node = Node {
            flex_shrink: 0.0,
            padding: UiRect::axes(px(14), px(11)),
            border_radius: BorderRadius::all(px(9)),
            overflow: Overflow::clip_x(),
            ..default()
        };
        let whole = self.commands.spawn((column(0.0), ChildOf(panel))).id();
        let text = EditableText { max_characters: Some(LONGEST_KEY), ..EditableText::new("") };
        let look = (node.clone(), Fill(Role::Raised), BackgroundColor(Color::NONE));
        let words = (self.letters.style(Style::Code, Role::Ink), TextLayout::no_wrap());
        let kind = (KeyField, TextInput, text, cursor(&self.theme));
        self.commands.spawn((kind, look, words, ChildOf(whole)));
        // A little to the right, clear of the cursor.
        let over = Node { position_type: PositionType::Absolute, left: px(4), ..node };
        let words = (Text::new(KEY_HINT), self.letters.style(Style::Code, Role::Faint));
        self.commands.spawn((Hint, over, words, Pickable::IGNORE, ChildOf(whole)));
    }

    fn requests(&mut self, panel: Entity) {
        let line = self.commands.spawn((row(12.0), ChildOf(panel))).id();
        let activate = (Role::Accent, Words::LicenceActivate);
        let activate = worded(&mut self.commands, line, &self.letters, activate);
        let usable = Usable { now: true, rest: Role::Accent };
        self.commands.entity(activate).insert(usable).observe(
            |_: On<Activate>, mut commands: Commands| {
                commands.run_system_cached(send_key);
            },
        );
        let check = (Role::Raised, Words::LicenceCheck);
        let check = worded(&mut self.commands, line, &self.letters, check);
        let usable = Usable { now: true, rest: Role::Raised };
        self.commands.entity(check).insert((CheckButton, usable)).observe(
            |_: On<Activate>, mut asked: MessageWriter<Ask>| {
                asked.write(Ask::Check);
            },
        );
        let dots = self.commands.spawn((row(6.0), ChildOf(line))).id();
        for place in DOTS {
            let node =
                Node { width: px(9), height: px(9), border_radius: BorderRadius::MAX, ..default() };
            let look = (BackgroundColor(Color::NONE), Visibility::Hidden);
            self.commands.spawn((Dot(place), node, look, ChildOf(dots)));
        }
    }

    fn ways_out(&mut self, panel: Entity) {
        let how = (Role::Raised, Words::LicenceHowToGet);
        let how = worded(&mut self.commands, panel, &self.letters, how);
        self.commands.entity(how).observe(
            |_: On<Activate>, page: Res<KeyPage>, mut notices: MessageWriter<Notice>| {
                if let Err(error) = open::that_detached(&page.0) {
                    error!("{} could not be opened: {error}", page.0);
                    notices.write(Notice(Words::NotOpened));
                }
            },
        );
        let back = worded(&mut self.commands, panel, &self.letters, (Role::Raised, Words::Back));
        self.commands
            .entity(back)
            .insert(Part::Back)
            .observe(|_: On<Activate>, mut wanted: ResMut<KeyWanted>| wanted.0 = false);
        let line = self.commands.spawn((row(8.0), ChildOf(panel))).id();
        let about = about_door(&mut self.commands, line, &self.letters);
        let quit = worded(&mut self.commands, line, &self.letters, (Role::Raised, Words::Quit));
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
}

/// Whether nothing can be entered for the moment.
fn is_held(seen: &Seen) -> bool {
    seen.busy || seen.trial == Some(Trial::Starting)
}

fn send_key(
    field: Single<&EditableText, With<KeyField>>,
    seen: Res<Seen>,
    mut asked: MessageWriter<Ask>,
) {
    let key = field.value().to_string().trim().to_owned();
    if !key.is_empty() && !is_held(&seen) {
        asked.write(Ask::Activate(key));
    }
}

fn answer_enter(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    fields: Query<(), With<KeyField>>,
    mut commands: Commands,
) {
    let typing = focus.get().is_some_and(|entity| fields.contains(entity));
    if typing && keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        commands.run_system_cached(send_key);
    }
}

fn answer_escape(keys: Res<ButtonInput<KeyCode>>, mut wanted: ResMut<KeyWanted>) {
    if keys.just_pressed(KeyCode::Escape) && wanted.0 {
        wanted.0 = false;
    }
}

type Line<'w, 's> = Single<'w, 's, (&'static mut Text, &'static mut Written), With<Said>>;

fn say(
    seen: Res<Seen>,
    speech: Res<Speech>,
    mut said: Line,
    mut support: Single<&mut Text, (With<Support>, Without<Said>)>,
) {
    let notice = seen.said.as_ref();
    let left = || match seen.trial {
        Some(Trial::Left(minutes)) => words::trial_left(*speech, minutes),
        _ => String::new(),
    };
    let text = notice.map_or_else(left, |notice| words::notice(*speech, notice));
    let (line, written) = &mut *said;
    if line.0 != text {
        line.0 = text;
    }
    let problem = notice.is_some_and(siltir_licence::Notice::is_problem);
    let role = if problem { Role::Danger } else { Role::Ink };
    if written.0 != role {
        written.0 = role;
    }
    support.set_if_neq(Text(words::support(*speech)));
}

/// Nothing can be pressed while the server is being asked, and dots move meanwhile.
fn show_work(
    seen: Res<Seen>,
    fresh: Query<(), Added<CheckButton>>,
    mut buttons: Query<(&mut Usable, &mut Node, Has<CheckButton>)>,
    mut dots: Query<&mut Visibility, With<Dot>>,
) {
    if !seen.is_changed() && fresh.is_empty() {
        return;
    }
    for (mut usable, mut node, checks) in &mut buttons {
        let now = !seen.busy;
        usable.set_if_neq(Usable { now, ..*usable });
        if checks {
            node.display = if seen.can_check { Display::Flex } else { Display::None };
        }
    }
    let sight = if seen.busy { Visibility::Inherited } else { Visibility::Hidden };
    dots.iter_mut().for_each(|mut dot| {
        dot.set_if_neq(sight);
    });
}

/// A trial that could not begin is tried again, and a licence is checked.
fn name_check(
    seen: Res<Seen>,
    button: Single<&Children, With<CheckButton>>,
    mut said: Query<&mut Says>,
) {
    for child in &**button {
        if let Ok(mut says) = said.get_mut(*child) {
            says.set_if_neq(Says(check_words(&seen)));
        }
    }
}

/// While the trial starts there is only a word about it, and there is a way back only to a game that
/// may be played.
fn show_parts(seen: Res<Seen>, mut parts: Query<(&Part, &mut Node)>) {
    let starting = seen.trial == Some(Trial::Starting);
    for (part, mut node) in &mut parts {
        let shown = match part {
            Part::Panel => !starting,
            Part::Start => starting,
            Part::Back => !seen.locked,
        };
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

/// Nothing can be typed while the server is being asked. Afterwards the field has the keys again,
/// so that a mistyped key can be put right.
fn hold_field(
    seen: Res<Seen>,
    field: Single<(Entity, &mut TextReadWriteMode, Ref<KeyField>)>,
    mut focus: ResMut<InputFocus>,
) {
    let (field, mut mode, fresh) = field.into_inner();
    let held = is_held(&seen);
    let wanted = if held { TextReadWriteMode::ReadOnly } else { TextReadWriteMode::Editable };
    let turned = *mode != wanted;
    if turned {
        *mode = wanted;
    }
    if fresh.is_added() || turned && !held {
        focus.set(field, FocusCause::Auto);
    }
}

fn move_dots(
    time: Res<Time<Real>>,
    theme: Res<Theme>,
    mut dots: Query<(&Dot, &mut BackgroundColor)>,
) {
    for (dot, mut colour) in &mut dots {
        let wave = (time.elapsed_secs() * 5.0 - dot.0 * 0.9).sin();
        colour.0 = theme.accent.with_alpha(0.6 + wave * 0.4);
    }
}

fn show_hint(
    field: Single<&EditableText, With<KeyField>>,
    mut hint: Single<&mut Visibility, With<Hint>>,
) {
    let empty = field.value().to_string().is_empty();
    hint.set_if_neq(if empty { Visibility::Inherited } else { Visibility::Hidden });
}

/// Keys are written in capitals, whether they are typed or pasted.
fn write_large(mut fields: Query<&mut EditableText, With<KeyField>>) {
    let small = |text: &str| text.chars().any(|letter| letter.is_ascii_lowercase());
    for mut field in &mut fields {
        let typed = |edit: &TextEdit| matches!(edit, TextEdit::Insert(text) if small(text));
        if field.pending_edits.iter().any(typed) {
            let edits = std::mem::take(&mut field.pending_edits);
            field.pending_edits = edits.into_iter().map(large).collect();
        }
        // What was pasted is only known once it is in the field.
        let value = field.value().to_string();
        if small(&value) && !field.is_composing() {
            field.editor_mut().set_text(&value.to_ascii_uppercase());
            field.queue_edit(TextEdit::TextEnd(false));
        }
    }
}

fn large(edit: TextEdit) -> TextEdit {
    match edit {
        TextEdit::Insert(text) => TextEdit::Insert(text.to_ascii_uppercase().into()),
        other => other,
    }
}
