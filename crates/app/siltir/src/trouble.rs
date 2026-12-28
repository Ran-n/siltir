/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:46:02.009361
+ Revised: 	2026/12/28 19:51:05.115094
*/

//! What happens when the graphics fail or the game breaks: the world is saved if it can be, the game closes,
//! and a message says why. The engine alone would close at once, without a word.

use crate::journal;
use crate::keeper::close_in_trouble;
use crate::window::NO_DRAWING;
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::error_handler::{ErrorType, RenderErrorHandler, RenderErrorPolicy};
use bevy::render::pipelined_rendering::RenderExtractApp;
use siltir_about::DISPLAY_NAME;
use siltir_desktop::show_message;
use siltir_language::{Language, Text as Words};
use siltir_storage::Storage;
use std::sync::{Arc, Mutex, PoisonError};

/// What became of the open world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    Saved,
    AsLastSaved,
}

/// What the graphics failed with, and whether the open world was saved after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fault {
    memory: bool,
    /// Nothing while no world is open.
    world: Option<Kept>,
    handled: bool,
}

/// The trouble there is, if any. Every clone is the same, so that it can still be told after the game ended.
#[derive(Resource, Clone, Debug, Default)]
pub struct Trouble(Arc<Mutex<Option<Fault>>>);

impl Trouble {
    /// Notes that drawing failed. Only the first time counts: what follows comes of it.
    pub fn note(&self, error: ErrorType) {
        let memory = matches!(error, ErrorType::OutOfMemory);
        self.with(|fault| {
            fault.get_or_insert(Fault { memory, world: None, handled: false });
        });
    }

    /// Whether the game has to close now. It is true once.
    #[must_use]
    pub fn closes(&self) -> bool {
        self.with(|fault| {
            fault.as_mut().is_some_and(|fault| !std::mem::replace(&mut fault.handled, true))
        })
    }

    /// Notes what became of the open world.
    pub fn world_is(&self, world: Kept) {
        self.with(|fault| {
            if let Some(fault) = fault {
                fault.world = Some(world);
            }
        });
    }

    fn with<T>(&self, act: impl FnOnce(&mut Option<Fault>) -> T) -> T {
        act(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// What to tell the player, if anything went wrong.
    #[must_use]
    pub fn words(&self) -> Option<Vec<Words>> {
        let fault = self.with(|fault| *fault)?;
        let why = if fault.memory { Words::GraphicsFull } else { Words::GraphicsFailed };
        let world = match fault.world {
            Some(Kept::Saved) => Some(Words::WorldIsSaved),
            Some(Kept::AsLastSaved) => Some(Words::WorldAsLastSaved),
            None => None,
        };
        Some([Some(why), world].into_iter().flatten().collect())
    }
}

/// Watches the drawing. The engine has to be there already.
pub fn build(app: &mut App) {
    app.init_resource::<Trouble>();
    watch_the_drawing_thread(app);
    app.insert_resource(RenderErrorHandler(|error, game, _| {
        game.resource::<Trouble>().note(error.ty);
        RenderErrorPolicy::StopRendering
    }));
}

/// When its drawing thread breaks, the engine asks to close and does so before any other system runs. So the
/// world is saved in the same breath.
fn watch_the_drawing_thread(app: &mut App) {
    // Without a graphics card there is no such thread.
    let Some(drawing) = app.get_sub_app_mut(RenderExtractApp) else { return };
    let Some(mut hand_over) = drawing.take_extract() else { return };
    drawing.set_extract(move |game, own| {
        let exits = |game: &World| game.resource::<Messages<AppExit>>().len();
        let before = exits(game);
        hand_over(game, own);
        if exits(game) > before {
            error!("the drawing thread broke");
            game.resource::<Trouble>().note(ErrorType::Internal);
            if let Err(error) = game.run_system_cached(close_in_trouble) {
                error!("the world could not be saved: {error}");
            }
        }
    });
}

/// Shows a message with these sentences and where the log is.
pub fn tell(words: &[Words], language: Language, storage: &Storage) {
    let told: Vec<&str> = words.iter().map(|words| language.say(*words)).collect();
    let log = journal::place(storage).display().to_string();
    let log = language.say(Words::LogIsAt).replace("{path}", &log);
    // A test has nobody to close the message.
    if std::env::var_os(NO_DRAWING).is_some() {
        return;
    }
    show_message(DISPLAY_NAME, &format!("{}\n\n{log}", told.join(" ")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_fault_is_told_once_with_what_became_of_the_world() {
        let trouble = Trouble::default();
        assert!(!trouble.closes() && trouble.words().is_none());
        trouble.note(ErrorType::OutOfMemory);
        trouble.note(ErrorType::Validation);
        assert!(trouble.closes(), "the game closes");
        assert!(!trouble.closes(), "and only once");
        assert_eq!(trouble.words(), Some(vec![Words::GraphicsFull]), "no world is open");
        trouble.world_is(Kept::Saved);
        assert_eq!(trouble.words(), Some(vec![Words::GraphicsFull, Words::WorldIsSaved]));
        trouble.world_is(Kept::AsLastSaved);
        assert_eq!(trouble.words(), Some(vec![Words::GraphicsFull, Words::WorldAsLastSaved]));
    }
}
