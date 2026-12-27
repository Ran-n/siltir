/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.155400
+ Revised: 	2026/12/28 00:20:43.700002
*/

//! Fixed texts that follow the language.

use bevy::prelude::*;
use siltir_building::{Form, Matter, Piece};
use siltir_farming::Crop;
use siltir_language::Text as Words;
use siltir_realm::{Find, Good};
use siltir_ui_shared::{Speech, Tool};
use siltir_world::Ground;

/// A text that says one thing in whatever language is in use.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(Text)]
pub struct Says(pub Words);

pub fn build(app: &mut App) {
    app.add_systems(PreUpdate, speak);
}

fn speak(speech: Res<Speech>, mut texts: Query<(Ref<Says>, &mut Text)>) {
    for (says, mut text) in &mut texts {
        if speech.is_changed() || says.is_changed() {
            speech.say(says.0).clone_into(&mut text.0);
        }
    }
}

/// The name of a crop.
#[must_use]
pub const fn crop_name(crop: Crop) -> Words {
    match crop {
        Crop::Wheat => Words::Wheat,
        Crop::Cabbage => Words::Cabbage,
        Crop::Pumpkin => Words::Pumpkin,
        Crop::Duskbell => Words::Duskbell,
    }
}

/// The name of a kind of ground in the bag.
#[must_use]
pub const fn ground_name(ground: Ground) -> Words {
    match ground {
        Ground::Turf | Ground::Soil => Words::Soil,
        Ground::Sand => Words::Sand,
        Ground::Clay => Words::Clay,
        Ground::Stone => Words::Stone,
        Ground::Snow => Words::Snow,
        Ground::Copper => Words::Copper,
        Ground::Iron => Words::Iron,
        Ground::Crystal => Words::Crystal,
    }
}

/// The name of something found.
#[must_use]
pub const fn find_name(find: Find) -> Words {
    match find {
        Find::Wood => Words::Wood,
        Find::Stick => Words::Stick,
        Find::Pebble => Words::Pebble,
        Find::Grass => Words::Grass,
        Find::Mushroom => Words::Mushroom,
        Find::Daisy => Words::Daisy,
        Find::Buttercup => Words::Buttercup,
        Find::Poppy => Words::Poppy,
        Find::Violet => Words::Violet,
        Find::Mallow => Words::Mallow,
    }
}

/// The name of a piece to build with.
#[must_use]
pub const fn piece_name(piece: Piece) -> Words {
    match piece {
        Piece::Plain(Form::Block, Matter::Wood) => Words::WoodBlock,
        Piece::Plain(Form::Slab, Matter::Wood) => Words::WoodSlab,
        Piece::Plain(Form::Stairs, Matter::Wood) => Words::WoodStairs,
        Piece::Plain(Form::Roof, Matter::Wood) => Words::WoodRoof,
        Piece::Plain(Form::Block, Matter::Stone) => Words::StoneBlock,
        Piece::Plain(Form::Slab, Matter::Stone) => Words::StoneSlab,
        Piece::Plain(Form::Stairs, Matter::Stone) => Words::StoneStairs,
        Piece::Plain(Form::Roof, Matter::Stone) => Words::StoneRoof,
        Piece::Fence => Words::Fence,
        Piece::Door => Words::Door,
        Piece::Ladder => Words::Ladder,
        Piece::Torch => Words::Torch,
        Piece::Chest => Words::Chest,
        Piece::Hopper => Words::Hopper,
    }
}

/// The name of a tool.
#[must_use]
pub fn tool_name(speech: Speech, tool: Tool) -> String {
    match tool {
        Tool::Spade => speech.say(Words::Spade).to_owned(),
        Tool::Rake => speech.say(Words::Rake).to_owned(),
        Tool::Hoe => speech.say(Words::Hoe).to_owned(),
        Tool::WateringCan => speech.say(Words::WateringCan).to_owned(),
        Tool::Axe => speech.say(Words::Axe).to_owned(),
        Tool::Seeds(crop) => seeds_name(speech, crop),
        Tool::Find(find) => speech.say(find_name(find)).to_owned(),
        Tool::Piece(piece) => speech.say(piece_name(piece)).to_owned(),
    }
}

fn seeds_name(speech: Speech, crop: Crop) -> String {
    let name = speech.say(crop_name(crop));
    // Galician joins the name into the phrase, where it is not a word of its own.
    let start = speech.say(Words::SeedsOf).starts_with('{');
    let name = if start { name.to_owned() } else { name.to_lowercase() };
    speech.say_with(Words::SeedsOf, &[&name])
}

/// The name of something carried.
#[must_use]
pub fn good_name(speech: Speech, good: Good) -> String {
    match good {
        Good::Earth(ground) => speech.say(ground_name(ground)).to_owned(),
        Good::Seeds(crop) => seeds_name(speech, crop),
        Good::Crop(crop) => speech.say(crop_name(crop)).to_owned(),
        Good::Find(find) => speech.say(find_name(find)).to_owned(),
    }
}

/// What a tool does.
#[must_use]
pub const fn tool_help(tool: Tool) -> Words {
    match tool {
        Tool::Spade => Words::HelpSpade,
        Tool::Rake => Words::HelpRake,
        Tool::Hoe => Words::HelpHoe,
        Tool::WateringCan => Words::HelpWateringCan,
        Tool::Axe => Words::HelpAxe,
        Tool::Seeds(_) => Words::HelpSeeds,
        Tool::Find(_) => Words::HelpFind,
        Tool::Piece(Piece::Hopper) => Words::HelpHopper,
        Tool::Piece(_) => Words::HelpPiece,
    }
}
