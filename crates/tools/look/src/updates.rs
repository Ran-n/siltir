/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 02:18:20.288970
+ Revised: 	2026/12/28 02:18:20.288970
*/

//! Shows the page about the game and the strip about updates, with a version that does not exist.

use crate::plan::{News, Scene};
use crate::stage::Show;
use bevy::prelude::*;
use siltir_language::Language;
use siltir_ui_shared::{AboutOpen, Speech};
use siltir_ui_update::{Banner, Seen, Showing, Work, words};

const OFFERED: &str = "9.9.0";

/// Keeps both as the scene wants them.
pub fn show_updates(
    show: Res<Show>,
    speech: Res<Speech>,
    mut open: ResMut<AboutOpen>,
    mut showing: ResMut<Showing>,
) {
    let Some(scene) = show.now() else { return };
    open.set_if_neq(AboutOpen(scene.about));
    showing.set_if_neq(Showing(seen(scene, speech.0)));
}

fn seen(scene: &Scene, language: Language) -> Seen {
    let version = env!("CARGO_PKG_VERSION");
    let mut seen = Seen {
        version_line: words::version_line(language, version, Some("windows-x86_64")),
        status_line: words::status_line(language, None, ""),
        automatic: true,
        ..Seen::default()
    };
    let page = "https://github.com/Ran-n/siltir/releases";
    match scene.news {
        None => {}
        Some(News::Offer) => {
            seen.available = true;
            seen.banner = Banner::Offer;
            seen.banner_text = words::offer(language, OFFERED);
            seen.status_line.clone_from(&seen.banner_text);
        }
        Some(News::Download) => {
            seen.available = true;
            seen.work = Work::Fetching;
            seen.banner = Banner::Downloading;
            let part = siltir_update::Progress::Percent(42);
            seen.banner_text = words::downloading(language, OFFERED, Some(part));
        }
        Some(News::Problem) => {
            seen.banner = Banner::Problem;
            seen.banner_text = words::setup_not_started(language, OFFERED, page);
        }
    }
    seen
}
