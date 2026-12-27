/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:20.755816
+ Revised: 	2026/12/27 19:49:20.755816
*/

//! The colours a farmer is made in. Everything else about the clothes is the same in both looks.

use bevy::prelude::*;
use siltir_ui_shared::paint;
use siltir_ui_shared::shape::Stuff;

type Look = (Vec3, Stuff);

/// The colours, as web numbers, and how creased the cloth is.
#[derive(Clone, Copy, Debug)]
pub struct Outfit {
    pub skin: u32,
    pub hair: u32,
    pub shirt: u32,
    pub trousers: u32,
    pub boots: u32,
    pub canvas: u32,
    pub strap: u32,
    pub straw: u32,
    /// The band around the hat.
    pub band: u32,
    /// The rolled blanket, and the lines between its layers.
    pub roll: u32,
    pub layers: u32,
    /// How deep the creases of sleeves and trousers are, in metres.
    pub creases: f32,
}

impl Outfit {
    pub fn skin(&self) -> Look {
        (paint(self.skin), Stuff::Skin)
    }

    pub fn hair(&self) -> Look {
        (paint(self.hair), Stuff::Hair)
    }

    pub fn shirt(&self) -> Look {
        (paint(self.shirt), Stuff::Cloth)
    }

    pub fn trousers(&self) -> Look {
        (paint(self.trousers), Stuff::Cloth)
    }

    pub fn boots(&self) -> Look {
        (paint(self.boots), Stuff::Leather)
    }

    pub fn canvas(&self) -> Look {
        (paint(self.canvas), Stuff::Cloth)
    }

    pub fn strap(&self) -> Look {
        (paint(self.strap), Stuff::Leather)
    }
}

/// A place on the body, in metres from between the soles. The face looks towards negative `z`.
pub const fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
