/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.105143
+ Revised: 	2026/12/27 19:49:24.105143
*/

//! The language in use.

use bevy::prelude::*;
use siltir_language::{Language, Text as Words, fill_in};

/// The language everything is written in.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Speech(pub Language);

impl Speech {
    /// A text in the language in use.
    #[must_use]
    pub const fn say(self, words: Words) -> &'static str {
        self.0.say(words)
    }

    /// The same, with its blanks filled in.
    #[must_use]
    pub fn say_with(self, words: Words, values: &[&str]) -> String {
        fill_in(self.0.say(words), values)
    }
}
