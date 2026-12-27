/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.154850
+ Revised: 	2026/12/28 00:20:41.068173
*/

//! The kinds of pieces.

use serde::{Deserialize, Serialize};

/// What a piece is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Matter {
    Wood,
    Stone,
}

/// The shape of a piece that comes in every matter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// A whole metre each way.
    Block,
    /// Half as high.
    Slab,
    Stairs,
    /// A roof that rises one metre over one metre.
    Roof,
}

impl Form {
    /// Every shape.
    pub const ALL: [Self; 4] = [Self::Block, Self::Slab, Self::Stairs, Self::Roof];
}

/// A kind of piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Piece {
    Plain(Form, Matter),
    /// Joins whatever stands beside it.
    Fence,
    /// Two metres high. It opens and closes.
    Door,
    /// Hangs on the side it faces away from.
    Ladder,
    /// Gives light.
    Torch,
    /// Keeps things.
    Chest,
    /// Takes in what falls into it or lies in a chest above, and lets it out below.
    Hopper,
}

impl Piece {
    /// Every kind, in the order it is listed.
    pub fn every() -> impl Iterator<Item = Self> {
        let plain = |matter| Form::ALL.map(|form| Self::Plain(form, matter));
        let rest = [Self::Fence, Self::Door, Self::Ladder, Self::Torch, Self::Chest, Self::Hopper];
        plain(Matter::Wood).into_iter().chain(plain(Matter::Stone)).chain(rest)
    }

    /// How many half metres high it is.
    #[must_use]
    pub const fn height(self) -> i32 {
        match self {
            Self::Plain(Form::Slab, _) => 1,
            Self::Door => 4,
            Self::Plain(..)
            | Self::Fence
            | Self::Ladder
            | Self::Torch
            | Self::Chest
            | Self::Hopper => 2,
        }
    }
}
