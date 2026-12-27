/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.780579
+ Revised: 	2026/12/27 22:19:57.802779
*/

//! Short messages about what just happened.

use crate::theme::{Letters, Role, Style, sheet};
use crate::words::{crop_name, find_name};
use bevy::prelude::*;
use siltir_language::Text as Words;
use siltir_realm::News;
use siltir_ui_shared::{Speech, Told};

/// Seconds a message stays.
const STAYS: f32 = 4.5;

/// Something the game itself has to say, such as a save that failed.
#[derive(Message, Clone, Copy, Debug)]
pub struct Notice(pub Words);

#[derive(Component)]
struct NewsSheet(f32);

#[derive(Component)]
struct NewsWords;

pub fn build(app: &mut App) {
    app.add_message::<Notice>();
    app.add_systems(Startup, lay_out);
    app.add_systems(Update, tell);
}

fn lay_out(mut commands: Commands, letters: Res<Letters>) {
    let top = Node {
        position_type: PositionType::Absolute,
        top: px(76),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let top = commands.spawn((top, Pickable::IGNORE, GlobalZIndex(5))).id();
    let node = Node { padding: UiRect::axes(px(18), px(9)), max_width: percent(70), ..default() };
    let sheet = (NewsSheet(0.0), sheet(node), Visibility::Hidden, ChildOf(top));
    let sheet = commands.spawn(sheet).id();
    let line = letters.style(Style::Strong, Role::Ink);
    commands.spawn((NewsWords, Text::default(), line, ChildOf(sheet)));
}

fn tell(
    now: (Res<Time>, Res<Speech>),
    mut heard: (MessageReader<Told>, MessageReader<Notice>),
    mut sheet: Single<(&mut NewsSheet, &mut Visibility)>,
    mut words: Single<&mut Text, With<NewsWords>>,
) {
    let (time, speech) = now;
    let news = heard.0.read().filter_map(|told| write(*speech, told.0)).last();
    let notice = heard.1.read().last().map(|notice| speech.say(notice.0).to_owned());
    if let Some(said) = notice.or(news) {
        words.0 = said;
        sheet.0.0 = STAYS;
    }
    sheet.0.0 -= time.delta_secs();
    let shown = if sheet.0.0 > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    sheet.1.set_if_neq(shown);
}

/// What to say about some news. What can be seen happening needs no words.
#[must_use]
pub fn write(speech: Speech, news: News) -> Option<String> {
    let plain = |words: Words| Some(speech.say(words).to_owned());
    match news {
        News::Dug
        | News::Filled
        | News::Levelled
        | News::Tilled
        | News::Sown(_)
        | News::Watered
        | News::Laid
        | News::Struck => None,
        News::Harvested { crop, amount, crossed } => {
            let words = if crossed { Words::HarvestedCrossed } else { Words::Harvested };
            let name = speech.say(crop_name(crop)).to_lowercase();
            Some(speech.say_with(words, &[&amount.to_string(), &name]))
        }
        News::Gathered { find, amount } => {
            let name = speech.say(find_name(find)).to_lowercase();
            Some(speech.say_with(Words::Gathered, &[&amount.to_string(), &name]))
        }
        News::Broken { stones } => {
            let name = speech.say(Words::Stone).to_lowercase();
            Some(speech.say_with(Words::Gathered, &[&stones.to_string(), &name]))
        }
        News::NoneLeft(find) => {
            let name = speech.say(find_name(find)).to_lowercase();
            Some(speech.say_with(Words::NoneLeft, &[&name]))
        }
        News::NeedsTurf => plain(Words::NeedsTurf),
        News::NeedsAxe => plain(Words::NeedsAxe),
        News::NoEarth => plain(Words::NoEarth),
        News::NoSeeds(crop) => {
            let name = speech.say(crop_name(crop)).to_lowercase();
            Some(speech.say_with(Words::NoSeeds, &[&name]))
        }
        News::PoorSoil => plain(Words::PoorSoil),
        News::NotTilled => plain(Words::NotTilled),
        News::NotRipe => plain(Words::NotRipe),
    }
}
