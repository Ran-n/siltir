/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 02:18:21.307380
+ Revised: 	2026/12/28 11:19:19.208605
*/

//! The page about the game: its version and updates, the licence key, who makes it, its licence, and
//! the links.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use siltir_about::{AUTHOR, CONTACT, DISPLAY_NAME, LICENCE, Link};
use siltir_language::Text as Words;
use siltir_ui_licence::Seen as LicenceSeen;
use siltir_ui_screen::Notice;
use siltir_ui_screen::button::{button, whole_screen, worded};
use siltir_ui_screen::room::AboveFoot;
use siltir_ui_screen::theme::{Fill, Letters, Role, Style, Theme, sheet};
use siltir_ui_screen::words::Says;
use siltir_ui_shared::{AboutOpen, Speech};

use crate::plugin::{Press, Showing};
use crate::strip::press_button;
use crate::view::{Action, Seen};

/// Opens an address or a file with whatever the system opens it with.
type Opener = Arc<dyn Fn(&str) -> io::Result<()> + Send + Sync>;

/// How the page hands things to the rest of the computer.
#[derive(Resource, Clone)]
pub struct Papers {
    /// Where the third-party licences are written, to be read in a text editor.
    pub folder: PathBuf,
    pub open: Opener,
}

impl Papers {
    /// Papers written into a folder and opened with the system's own programs.
    #[must_use]
    pub fn in_folder(folder: PathBuf) -> Self {
        Self { folder, open: Arc::new(|what| open::that_detached(what)) }
    }

    fn open_licences(&self) -> io::Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        let paper = self.folder.join("third-party-licences.txt");
        std::fs::write(&paper, siltir_about::third_party())?;
        (self.open)(&paper.to_string_lossy())
    }
}

/// The whole page.
#[derive(Component)]
struct Page;

/// The company's mark for a light and for a dark paper.
#[derive(Resource)]
struct Marks {
    game: Handle<Image>,
    light: Handle<Image>,
    dark: Handle<Image>,
}

#[derive(Component)]
struct CompanyMark;

/// Something the page opens outside the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opens {
    Page(Link),
    Licences,
}

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, load_marks);
    app.add_systems(Update, (renew, colour_mark).chain());
    // After everything that Escape does elsewhere, so that one press closes only this page.
    app.add_systems(PostUpdate, close_with_escape);
}

fn load_marks(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut load = |bytes: &[u8]| {
        let kind = ImageType::Extension("png");
        let formats = CompressedImageFormats::NONE;
        let (sampler, usage) = (ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD);
        let image = Image::from_buffer(bytes, kind, formats, true, sampler, usage);
        image.map(|image| images.add(image)).unwrap_or_else(|error| {
            error!("a mark could not be read: {error}");
            Handle::default()
        })
    };
    commands.insert_resource(Marks {
        game: load(include_bytes!("../../../../assets/brand/siltir.png")),
        light: load(include_bytes!("../../../../assets/brand/breren-logo-light.png")),
        dark: load(include_bytes!("../../../../assets/brand/breren-logo-dark.png")),
    });
}

fn close_with_escape(keys: Res<ButtonInput<KeyCode>>, mut open: ResMut<AboutOpen>) {
    if open.0 && keys.just_pressed(KeyCode::Escape) {
        open.0 = false;
    }
}

/// The means to lay out the page.
#[derive(bevy::ecs::system::SystemParam)]
struct Table<'w, 's> {
    commands: Commands<'w, 's>,
    letters: Res<'w, Letters>,
    marks: Res<'w, Marks>,
    speech: Res<'w, Speech>,
}

/// The part of what the updater shows that is on the page. A download's progress is not.
fn on_the_page(seen: &Seen) -> Seen {
    Seen { banner: Default::default(), banner_text: String::new(), ..seen.clone() }
}

fn renew(
    (open, showing, licence): (Res<AboutOpen>, Res<Showing>, Res<LicenceSeen>),
    pages: Query<Entity, With<Page>>,
    mut table: Table,
    mut shown: Local<Option<(Seen, LicenceSeen)>>,
) {
    let wanted = open.0.then(|| (on_the_page(&showing.0), licence.clone()));
    if *shown == wanted && !table.speech.is_changed() {
        return;
    }
    pages.iter().for_each(|page| table.commands.entity(page).despawn());
    if let Some((seen, licence)) = &wanted {
        table.page(seen, licence);
    }
    *shown = wanted;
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
    Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(gap),
        row_gap: px(gap),
        ..default()
    }
}

impl Table<'_, '_> {
    fn page(&mut self, seen: &Seen, licence: &LicenceSeen) {
        let look = (Fill(Role::Raised), BackgroundColor(Color::NONE), GlobalZIndex(6));
        // It lies over a menu whose buttons must not be reached through it.
        let layer = (Page, AboveFoot, whole_screen(), look, Pickable::default());
        let page = self.commands.spawn(layer).id();
        let node = Node { width: px(700), padding: UiRect::all(px(24)), ..column(14.0) };
        let panel = self.commands.spawn((sheet(node), ChildOf(page))).id();
        self.game(panel, seen);
        self.updates(panel, seen);
        let means = (&*self.letters, *self.speech);
        siltir_ui_licence::lay_out_section(&mut self.commands, panel, means, licence);
        self.company(panel);
        self.links(panel);
        let back = worded(&mut self.commands, panel, &self.letters, (Role::Accent, Words::Back));
        self.commands.entity(back).observe(|_: On<Activate>, mut open: ResMut<AboutOpen>| {
            open.0 = false;
        });
    }

    fn write(&mut self, parent: Entity, (style, role): (Style, Role), text: String) {
        let words = self.letters.style(style, role);
        self.commands.spawn((Text::new(text), words, ChildOf(parent)));
    }

    fn picture(&mut self, parent: Entity, image: Handle<Image>, size: f32) -> Entity {
        let node = Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() };
        self.commands.spawn((ImageNode::new(image), node, ChildOf(parent))).id()
    }

    fn game(&mut self, panel: Entity, seen: &Seen) {
        let line = self.commands.spawn((row(16.0), ChildOf(panel))).id();
        self.picture(line, self.marks.game.clone(), 72.0);
        let node = Node { flex_grow: 1.0, flex_basis: px(0), ..column(2.0) };
        let told = self.commands.spawn((node, ChildOf(line))).id();
        self.write(told, (Style::Title, Role::Ink), DISPLAY_NAME.to_owned());
        let version = if seen.version_line.is_empty() {
            env!("CARGO_PKG_VERSION").to_owned()
        } else {
            seen.version_line.clone()
        };
        self.write(told, (Style::Small, Role::Faint), version);
        self.write(told, (Style::Body, Role::Ink), self.speech.say(Words::Tagline).to_owned());
        let by = self.speech.say_with(Words::MadeBy, &[AUTHOR, CONTACT]);
        self.write(told, (Style::Small, Role::Faint), by);
    }

    fn updates(&mut self, panel: Entity, seen: &Seen) {
        if seen.version_line.is_empty() {
            return;
        }
        let part = self.commands.spawn((column(8.0), ChildOf(panel))).id();
        self.write(part, (Style::Strong, Role::Ink), self.speech.say(Words::Updates).to_owned());
        self.write(part, (Style::Body, Role::Ink), seen.status_line.clone());
        if seen.from_source {
            return;
        }
        self.write(
            part,
            (Style::Small, Role::Faint),
            self.speech.say(Words::UpdatesHelp).to_owned(),
        );
        let line = self.commands.spawn((row(8.0), ChildOf(part))).id();
        for wanted in seen.actions().into_iter().enumerate() {
            press_button(&mut self.commands, line, &self.letters, wanted);
        }
        self.switch(line, seen);
    }

    /// The switch for automatic checks: a box that is filled while it is on.
    fn switch(&mut self, line: Entity, seen: &Seen) {
        let one = button(&mut self.commands, line, Role::Raised);
        let node = Node {
            width: px(20),
            height: px(20),
            border: UiRect::all(px(2)),
            padding: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        };
        let frame = (node, Fill(Role::Ink), BackgroundColor(Color::NONE));
        let frame = self.commands.spawn((frame, ChildOf(one))).id();
        let whole = Node { width: percent(100), height: percent(100), ..default() };
        let role = if seen.automatic { Role::Accent } else { Role::Paper };
        self.commands.spawn((whole, Fill(role), BackgroundColor(Color::NONE), ChildOf(frame)));
        let words = self.letters.style(Style::Body, Role::Ink);
        self.commands.spawn((Says(Words::CheckAutomatically), words, ChildOf(one)));
        self.commands.entity(one).observe(|_: On<Activate>, mut presses: MessageWriter<Press>| {
            presses.write(Press(Action::SwitchAutomatic));
        });
    }

    fn company(&mut self, panel: Entity) {
        let line = self.commands.spawn((row(12.0), ChildOf(panel))).id();
        let mark = self.picture(line, self.marks.dark.clone(), 56.0);
        self.commands.entity(mark).insert(CompanyMark);
        self.write(line, (Style::Body, Role::Ink), self.speech.say(Words::OfBreren).to_owned());
        self.link(line, "breren.com", Opens::Page(Link::Website));
        self.link(line, LICENCE, Opens::Page(Link::Licence));
    }

    fn links(&mut self, panel: Entity) {
        let line = self.commands.spawn((row(8.0), ChildOf(panel))).id();
        for (words, opens) in [
            (Words::SourceCode, Opens::Page(Link::Source)),
            (Words::AllVersions, Opens::Page(Link::Releases)),
            (Words::WhatIsNew, Opens::Page(Link::Changelog)),
            (Words::ReportProblem, Opens::Page(Link::Issues)),
            (Words::ThirdPartyLicences, Opens::Licences),
        ] {
            self.link(line, self.speech.say(words), opens);
        }
    }

    fn link(&mut self, line: Entity, text: &str, opens: Opens) {
        let one = button(&mut self.commands, line, Role::Raised);
        self.commands.entity(one).entry::<Node>().and_modify(|mut node| {
            node.min_height = px(34);
            node.padding = UiRect::axes(px(12), px(5));
        });
        self.write(one, (Style::Small, Role::Ink), text.to_owned());
        self.commands.entity(one).observe(
            move |_: On<Activate>, papers: Res<Papers>, mut notices: MessageWriter<Notice>| {
                let done = match opens {
                    Opens::Page(link) => (papers.open)(&link.address()),
                    Opens::Licences => papers.open_licences(),
                };
                if let Err(error) = done {
                    error!("{opens:?} could not be opened: {error}");
                    notices.write(Notice(Words::NotOpened));
                }
            },
        );
    }
}

/// The company's mark comes in the colours that show on the paper in use.
fn colour_mark(
    theme: Res<Theme>,
    marks: Res<Marks>,
    mut shown: Query<Mut<ImageNode>, With<CompanyMark>>,
) {
    let fitting = if *theme == Theme::LIGHT { &marks.light } else { &marks.dark };
    for mut mark in &mut shown {
        if mark.image != *fitting {
            mark.image = fitting.clone();
        }
    }
}
