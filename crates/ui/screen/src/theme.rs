/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.967589
+ Revised: 	2026/12/28 11:19:18.919455
*/

//! Colours and letters, light or dark as the system is.

use bevy::prelude::*;
use bevy::text::FontSource;
use bevy::window::WindowTheme;

/// The colours in use.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub paper: Color,
    pub ink: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_ink: Color,
    pub raised: Color,
    /// What went wrong, written on the paper.
    pub danger: Color,
}

impl Theme {
    pub const LIGHT: Self = Self {
        paper: Color::srgba(0.965, 0.945, 0.895, 0.93),
        ink: Color::srgb(0.17, 0.13, 0.09),
        faint: Color::srgb(0.36, 0.31, 0.24),
        accent: Color::srgb(0.27, 0.42, 0.18),
        accent_ink: Color::srgb(0.99, 0.98, 0.94),
        raised: Color::srgba(0.86, 0.82, 0.73, 1.0),
        danger: Color::srgb(0.66, 0.12, 0.08),
    };
    pub const DARK: Self = Self {
        paper: Color::srgba(0.105, 0.098, 0.082, 0.90),
        ink: Color::srgb(0.95, 0.92, 0.85),
        faint: Color::srgb(0.74, 0.70, 0.62),
        accent: Color::srgb(0.62, 0.77, 0.42),
        accent_ink: Color::srgb(0.09, 0.11, 0.05),
        raised: Color::srgba(0.22, 0.205, 0.17, 1.0),
        danger: Color::srgb(1.0, 0.62, 0.54),
    };

    /// The colour of a role.
    #[must_use]
    pub const fn role(&self, role: Role) -> Color {
        match role {
            Role::Paper => self.paper,
            Role::Ink => self.ink,
            Role::Faint => self.faint,
            Role::Accent => self.accent,
            Role::AccentInk => self.accent_ink,
            Role::Raised => self.raised,
            Role::Danger => self.danger,
        }
    }
}

/// What a colour is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Paper,
    Ink,
    Faint,
    Accent,
    AccentInk,
    Raised,
    Danger,
}

/// Fills a box with the colour of a role.
#[derive(Component, Clone, Copy, Debug)]
pub struct Fill(pub Role);

/// Writes in the colour of a role.
#[derive(Component, Clone, Copy, Debug)]
pub struct Written(pub Role);

/// The letters of the game.
#[derive(Resource, Clone)]
pub struct Letters {
    pub plain: Handle<Font>,
    pub bold: Handle<Font>,
    /// Every letter as wide as the next, for codes.
    pub even: Handle<Font>,
}

/// How a text looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// The name of the game.
    Name,
    Title,
    Strong,
    Body,
    Small,
    /// A code that is typed letter by letter.
    Code,
}

impl Letters {
    /// Everything a text needs besides its words.
    #[must_use]
    pub fn style(&self, style: Style, role: Role) -> impl Bundle + use<> {
        let (font, size) = match style {
            Style::Name => (&self.bold, 84.0),
            Style::Title => (&self.bold, 34.0),
            Style::Strong => (&self.bold, 19.0),
            Style::Body => (&self.plain, 18.0),
            Style::Small => (&self.plain, 15.0),
            Style::Code => (&self.even, 19.0),
        };
        let font = FontSource::Handle(font.clone());
        (TextFont { font, font_size: FontSize::Px(size), ..default() }, Written(role))
    }
}

/// The rounded sheet that texts stand on.
#[must_use]
pub fn sheet(mut node: Node) -> impl Bundle {
    node.border_radius = BorderRadius::all(px(12));
    (node, Fill(Role::Paper), BackgroundColor(Color::NONE))
}

pub fn build(app: &mut App) {
    app.insert_resource(Theme::DARK);
    app.add_systems(PreStartup, load_letters);
    app.add_systems(PreUpdate, follow_system);
    app.add_systems(PostUpdate, (fill, write).before(bevy::ui::UiSystems::Prepare));
}

fn load_letters(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let plain = include_bytes!("../../../../assets/fonts/FiraSans-Regular.ttf");
    let bold = include_bytes!("../../../../assets/fonts/FiraSans-Bold.ttf");
    commands.insert_resource(Letters {
        plain: fonts.add(Font::from_bytes(plain.to_vec())),
        bold: fonts.add(Font::from_bytes(bold.to_vec())),
        // The engine keeps its own font there: Fira Mono, with the letters of plain English.
        even: Handle::default(),
    });
}

fn follow_system(windows: Query<&Window>, mut theme: ResMut<Theme>) {
    let wanted = windows.iter().find_map(|window| window.window_theme);
    match wanted {
        Some(WindowTheme::Light) => theme.set_if_neq(Theme::LIGHT),
        Some(WindowTheme::Dark) => theme.set_if_neq(Theme::DARK),
        None => false,
    };
}

fn fill(theme: Res<Theme>, mut boxes: Query<(Ref<Fill>, &mut BackgroundColor)>) {
    for (fill, mut colour) in &mut boxes {
        if theme.is_changed() || fill.is_changed() {
            colour.0 = theme.role(fill.0);
        }
    }
}

fn write(theme: Res<Theme>, mut texts: Query<(Ref<Written>, &mut TextColor)>) {
    for (written, mut colour) in &mut texts {
        if theme.is_changed() || written.is_changed() {
            colour.0 = theme.role(written.0);
        }
    }
}
