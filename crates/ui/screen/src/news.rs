/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:22.780579
+ Revised: 	2026/12/28 18:00:31.778590
*/

//! Short messages about what just happened.

use crate::status::Bare;
use crate::theme::{Letters, Role, Style, sheet};
use crate::words::{crop_name, find_name, good_name};
use bevy::prelude::*;
use siltir_language::Text as Words;
use siltir_realm::News;
use siltir_ui_shared::{Speech, Told};

/// Seconds a message stays.
const STAYS: f32 = 4.5;
/// Seconds an announcement stays, which is longer to read.
const ANNOUNCED: f32 = 10.0;

/// Something the game itself has to say, such as a save that failed.
#[derive(Message, Clone, Copy, Debug)]
pub struct Notice(pub Words);

/// Something important in words already written, such as a trial about to end.
#[derive(Message, Clone, Debug)]
pub struct Announce(pub String);

#[derive(Component)]
struct NewsSheet(f32);

#[derive(Component)]
struct NewsWords;

/// The layer of the news, which stays when everything flat is hidden: a save that fails has to be
/// told all the same.
#[derive(Component)]
pub struct NewsLayer;

pub fn build(app: &mut App) {
    app.add_message::<Notice>();
    app.add_message::<Announce>();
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
    let top = commands.spawn((NewsLayer, top, Pickable::IGNORE, GlobalZIndex(8))).id();
    let node = Node { padding: UiRect::axes(px(18), px(9)), max_width: percent(70), ..default() };
    let sheet = (NewsSheet(0.0), sheet(node), Visibility::Hidden, ChildOf(top));
    let sheet = commands.spawn(sheet).id();
    let line = letters.style(Style::Strong, Role::Ink);
    commands.spawn((NewsWords, Text::default(), line, ChildOf(sheet)));
}

fn tell(
    now: (Res<Time>, Res<Speech>, Res<Bare>),
    mut heard: (MessageReader<Told>, MessageReader<Notice>, MessageReader<Announce>),
    mut sheet: Single<(&mut NewsSheet, &mut Visibility)>,
    mut words: Single<&mut Text, With<NewsWords>>,
) {
    let (time, speech, bare) = now;
    let news = heard.0.read().filter_map(|told| write(*speech, told.0)).last();
    let news = news.filter(|_| !bare.0);
    let notice = heard.1.read().last().map(|notice| speech.say(notice.0).to_owned());
    let announced = heard.2.read().last().map(|announce| (announce.0.clone(), ANNOUNCED));
    if let Some((said, stays)) = announced.or(notice.or(news).map(|said| (said, STAYS))) {
        words.0 = said;
        sheet.0.0 = stays;
    }
    sheet.0.0 -= time.delta_secs();
    let shown = if sheet.0.0 > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    sheet.1.set_if_neq(shown);
}

/// What to say about some news. What can be seen happening needs no words.
#[must_use]
pub fn write(speech: Speech, news: News) -> Option<String> {
    let named = |words: Words, name: &str| speech.say_with(words, &[&name.to_lowercase()]);
    let counted = |words: Words, amount: u32, name: &str| {
        speech.say_with(words, &[&amount.to_string(), &name.to_lowercase()])
    };
    Some(match news {
        News::Harvested { crop, amount, crossed } => {
            let words = if crossed { Words::HarvestedCrossed } else { Words::Harvested };
            counted(words, amount, speech.say(crop_name(crop)))
        }
        News::Gathered { find, amount } => {
            counted(Words::Gathered, amount, speech.say(find_name(find)))
        }
        News::Collected { good, amount } => {
            counted(Words::Gathered, amount, &good_name(speech, good))
        }
        News::Broken { stones } => counted(Words::Gathered, stones, speech.say(Words::Stone)),
        News::Missing { good, amount } => counted(Words::Missing, amount, &good_name(speech, good)),
        News::NoneLeft(find) => named(Words::NoneLeft, speech.say(find_name(find))),
        News::NoSeeds(crop) => named(Words::NoSeeds, speech.say(crop_name(crop))),
        _ => speech.say(plain(news)?).to_owned(),
    })
}

/// The words for news that names nothing.
const fn plain(news: News) -> Option<Words> {
    Some(match news {
        News::NoRoom => Words::NoRoom,
        News::ChestFull => Words::ChestFull,
        News::NeedsTurf => Words::NeedsTurf,
        News::NeedsAxe => Words::NeedsAxe,
        News::NoEarth => Words::NoEarth,
        News::PoorSoil => Words::PoorSoil,
        News::NotTilled => Words::NotTilled,
        News::NotRipe => Words::NotRipe,
        _ => return None,
    })
}
