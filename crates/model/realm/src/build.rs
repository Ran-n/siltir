/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 22:20:50.334286
+ Revised: 	2026/12/27 23:27:29.025584
*/

//! Building and taking down, and what each piece costs.

use crate::belongings::Belongings;
use crate::deed::{News, Outcome, Realm};
use crate::finds::Find;
use crate::goods::Good;
use crate::wilds::columns_at;
use glam::{IVec2, Vec2, Vec3};
use siltir_building::{Built, Face, Form, Matter, Piece, Place};
use siltir_farming::PlotPos;
use siltir_world::scatter::SPACING;
use siltir_world::{Ground, SPADE};

/// What a piece is made from. Taking it down gives back exactly the same.
#[must_use]
pub fn cost(piece: Piece) -> Vec<(Good, u32)> {
    let find = |find: Find, amount: u32| vec![(Good::Find(find), amount)];
    match piece {
        Piece::Plain(form, matter) => {
            let parts = match form {
                Form::Block | Form::Stairs => 2,
                Form::Slab | Form::Roof => 1,
            };
            match matter {
                Matter::Wood => find(Find::Wood, parts),
                Matter::Stone => vec![(Good::Earth(Ground::Stone), parts * SPADE)],
            }
        }
        Piece::Fence => find(Find::Wood, 1),
        Piece::Door | Piece::Chest => find(Find::Wood, 4),
        Piece::Ladder => find(Find::Stick, 2),
        Piece::Torch => vec![(Good::Find(Find::Stick), 1), (Good::Find(Find::Grass), 1)],
    }
}

/// Where someone wants to build: the point they look at, the way the surface faces there, and the
/// piece it belongs to, if it is not the land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub point: Vec3,
    pub out: Vec3,
    pub onto: Option<(Place, Built)>,
}

impl Site {
    /// The place where a piece would go.
    #[must_use]
    pub fn place(&self, realm: &Realm, piece: Piece) -> Place {
        let Some((foot, built)) = self.onto else {
            // It sinks into uneven ground a little rather than stand over it.
            let place = Place::at(self.point + Vec3::Y * 0.17);
            let is_taken = realm.builds.holding(place).is_some();
            return if is_taken { place.up(1) } else { place };
        };
        if self.out.y > 0.5 {
            return foot.up(built.piece.height());
        }
        if self.out.y < -0.5 {
            return foot.up(-piece.height());
        }
        let nearest = |a: &Face, b: &Face| a.way().dot(self.out).total_cmp(&b.way().dot(self.out));
        let side = Face::ALL.into_iter().max_by(nearest).unwrap_or(Face::South);
        // Whole blocks line up with their neighbours, and slabs with the half that is looked at.
        let above = Place::at(self.point - self.out * 0.01).y - foot.y;
        let steps = if piece.height() == 1 { above } else { above.div_euclid(2) * 2 };
        foot.beside(side).up(steps.clamp(0, built.piece.height() - 1))
    }
}

/// The quarter turns that bring the front of a piece towards someone who looks along `yaw`.
#[must_use]
pub fn turn_towards(yaw: f32) -> u8 {
    let quarters = (yaw / std::f32::consts::FRAC_PI_2).round().rem_euclid(4.0);
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "0 to 4")]
    let turn = quarters as u8;
    turn % 4
}

impl Belongings {
    /// How many of a piece can be built.
    #[must_use]
    pub fn possible(&self, piece: Piece) -> u32 {
        cost(piece).iter().map(|(good, each)| self.amount(*good) / each).min().unwrap_or(0)
    }

    /// Takes out a whole price, or nothing. The error is what there is too little of.
    fn pay(&mut self, price: &[(Good, u32)]) -> Result<(), (Good, u32)> {
        if let Some(missing) = price.iter().find(|(good, each)| self.amount(*good) < *each) {
            return Err(*missing);
        }
        for (good, amount) in price {
            if !self.remove(*good, *amount) {
                return Err((*good, *amount));
            }
        }
        Ok(())
    }
}

impl Realm {
    /// Whether nothing is in the way of a piece: no other piece, tree, rock or field, and not the
    /// land itself.
    #[must_use]
    pub fn takes(&self, piece: Piece, place: Place) -> bool {
        let foot = place.foot();
        let high = half_metres(piece.height());
        let is_buried = self.land.density(foot + Vec3::Y * (high - 0.12)) > 0.5;
        let plot = self.field.plot(PlotPos::at(foot));
        let is_field =
            plot.is_some_and(|plot| (foot.y - 0.5..foot.y + high).contains(&plot.height));
        self.builds.has_room(piece, place) && !is_buried && !is_field && !self.is_overgrown(foot)
    }

    /// Whether a tree or rock stands where a piece would go.
    fn is_overgrown(&self, foot: Vec3) -> bool {
        let place = Vec2::new(foot.x, foot.z);
        let square = (place / SPACING).floor().as_ivec2();
        let mut things = (0..9)
            .filter_map(|index| self.thing(square + IVec2::new(index % 3 - 1, index / 3 - 1)));
        things.any(|thing| {
            let away = (Vec2::new(thing.at.x, thing.at.z) - place).abs() - 0.5;
            away.max(Vec2::ZERO).length() < thing.girth() && (thing.at.y - foot.y).abs() < 5.0
        })
    }

    pub(crate) fn build(
        &mut self,
        place: Place,
        (piece, turn): (Piece, u8),
        own: &mut Belongings,
    ) -> Outcome {
        if !self.takes(piece, place) {
            return Outcome { news: Some(News::NoRoom), ..Outcome::default() };
        }
        if let Err((good, amount)) = own.pay(&cost(piece)) {
            let amount = if matches!(good, Good::Earth(_)) { amount / SPADE } else { amount };
            return Outcome { news: Some(News::Missing { good, amount }), ..Outcome::default() };
        }
        // Whatever small stood there goes into the bag.
        let foot = place.foot();
        self.gather(IVec2::new(place.x, place.z), own);
        self.builds.put(place, Built { piece, turn: turn % 4, open: false });
        let grown = columns_at(foot);
        Outcome { news: Some(News::Built), grown, built: Some(place), ..Outcome::default() }
    }

    pub(crate) fn take_down(&mut self, place: Place, own: &mut Belongings) -> Outcome {
        let Some(built) = self.builds.take(place) else { return Outcome::default() };
        self.empty_chest(place, own);
        cost(built.piece).into_iter().for_each(|(good, amount)| own.add(good, amount));
        let grown = columns_at(place.foot());
        Outcome { news: Some(News::TakenDown), grown, built: Some(place), ..Outcome::default() }
    }

    pub(crate) fn swing(&mut self, place: Place) -> Outcome {
        Outcome { built: self.builds.swing(place).then_some(place), ..Outcome::default() }
    }
}

/// Some half metres in metres.
fn half_metres(steps: i32) -> f32 {
    f32::from(i16::try_from(steps).unwrap_or(0)) / 2.0
}
