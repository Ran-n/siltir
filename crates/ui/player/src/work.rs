/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.545083
+ Revised: 	2026/12/28 00:20:43.276300
*/

//! Uses the tool in hand where the player aims.

use crate::Step;
use crate::keys::{Wish, next_ground};
use bevy::prelude::*;
use siltir_building::Piece;
use siltir_farming::{Plot, PlotPos};
use siltir_realm::chests::room_of;
use siltir_realm::{Deed, Edge, Find, Good};
use siltir_ui_shared::{Aim, Aimed, Caught, Do, Hand, Homeland, Me, OpenChest, Stage, Tool};
use siltir_world::{CELL, CellPos, Ground};

/// Seconds between strokes while the button stays down.
const SOFT: f32 = 0.27;
const HARD: f32 = 0.75;
const CHOP: f32 = 0.5;

/// How the tool is being swung.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Stroke {
    /// Seconds until the next one can begin.
    rest: f32,
    /// How far the swing is, from 1 at the start to 0 when it is over.
    pub swing: f32,
}

pub fn build(app: &mut App) {
    app.init_resource::<Stroke>();
    app.add_systems(Update, work.in_set(Step::Work).run_if(in_state(Stage::Playing)));
}

/// What a person does with their hands.
#[derive(bevy::ecs::system::SystemParam)]
struct Hands<'w> {
    mouse: Res<'w, ButtonInput<MouseButton>>,
    hand: ResMut<'w, Hand>,
    aim: Res<'w, Aim>,
    me: Res<'w, Me>,
    homeland: Res<'w, Homeland>,
    wish: Res<'w, Wish>,
    chest: ResMut<'w, OpenChest>,
    next: ResMut<'w, NextState<Stage>>,
}

fn work(
    time: Res<Time>,
    mut hands: Hands,
    mut stroke: ResMut<Stroke>,
    mut asked: MessageWriter<Do>,
) {
    stroke.rest -= time.delta_secs();
    stroke.swing = (stroke.swing - time.delta_secs() * 3.8).max(0.0);
    let Some(aimed) = hands.aim.0 else { return };
    if hands.mouse.just_pressed(MouseButton::Middle) {
        hands.pick(aimed);
        return;
    }
    if hands.mouse.just_pressed(MouseButton::Right) && hands.open(aimed) {
        return;
    }
    let fresh = hands.mouse.any_just_pressed([MouseButton::Left, MouseButton::Right]);
    if stroke.rest > 0.0 && !fresh {
        return;
    }
    let deed = if hands.mouse.pressed(MouseButton::Left) {
        hands.take(aimed)
    } else if hands.mouse.pressed(MouseButton::Right) {
        hands.use_tool(aimed)
    } else {
        None
    };
    if let Some(deed) = deed {
        stroke.rest = hands.pace(deed);
        stroke.swing = 1.0;
        asked.write(Do(deed));
    }
}

impl Hands<'_> {
    /// Seconds a deed takes.
    fn pace(&self, deed: Deed) -> f32 {
        let is_hard = |point| self.homeland.0.land.cell(CellPos::at(point)).ground.is_hard();
        match deed {
            Deed::Strike(..) => CHOP,
            Deed::Dig(point) | Deed::Level(point, _) if is_hard(point) => HARD,
            Deed::TakeDown(_) => 0.34,
            _ => SOFT,
        }
    }

    /// Opens the chest or hopper in sight, if there is one. Whoever sneaks builds against it instead, as with
    /// doors.
    fn open(&mut self, aimed: Aimed) -> bool {
        let Some(Caught::Built(hit)) = aimed.caught else { return false };
        if room_of(hit.built.piece).is_none() || self.wish.0.sneak {
            return false;
        }
        self.chest.0 = Some(hit.place);
        self.next.set(Stage::Packing);
        true
    }

    /// The left button takes whatever is there: breaks, picks, harvests or digs.
    fn take(&self, aimed: Aimed) -> Option<Deed> {
        match aimed.caught {
            Some(Caught::Large(thing)) => {
                let edge = if self.hand.tool() == Tool::Axe { Edge::Axe } else { Edge::Other };
                return Some(Deed::Strike(thing.spot, edge));
            }
            Some(Caught::Small(wild)) => return Some(Deed::Gather(wild.spot)),
            Some(Caught::Built(hit)) => return Some(Deed::TakeDown(hit.place)),
            None => {}
        }
        let plot = self.plot(aimed.point);
        if plot.and_then(|plot| plot.plant).is_some_and(|plant| plant.is_ripe()) {
            return Some(Deed::Harvest(aimed.point));
        }
        // Whoever harvests a row with the button down should not dig up the field as well.
        let once = self.mouse.just_pressed(MouseButton::Left);
        let digs = self.hand.tool() == Tool::Spade && (plot.is_none() || once);
        digs.then_some(Deed::Dig(aimed.point))
    }

    /// The right button uses what is in the hand.
    fn use_tool(&mut self, aimed: Aimed) -> Option<Deed> {
        let once = self.mouse.just_pressed(MouseButton::Right);
        let point = aimed.point;
        if let Some(Caught::Built(hit)) = aimed.caught
            && hit.built.piece == Piece::Door
            && !self.wish.0.sneak
        {
            return once.then_some(Deed::Swing(hit.place));
        }
        if let Tool::Piece(piece) = self.hand.tool() {
            let (place, turn) = aimed.room_for(piece, &self.homeland.0, &self.me)?;
            let has_room =
                self.homeland.0.takes(piece, place) && !self.me.is_in(piece, place, turn);
            // Holding the button builds on, and only a fresh press complains.
            return (once || has_room && self.me.belongings.possible(piece) > 0)
                .then_some(())
                .filter(|()| !self.me.is_in(piece, place, turn))
                .map(|()| Deed::Build(place, piece, turn));
        }
        if matches!(aimed.caught, Some(Caught::Large(_) | Caught::Built(_))) {
            return None;
        }
        match self.hand.tool() {
            Tool::Spade => Some(self.put_down(point)),
            Tool::Rake => Some(Deed::Level(point, self.me.body.feet.y)),
            Tool::Hoe if once => Some(Deed::Till(point)),
            Tool::WateringCan if once || self.is_dry(point) => Some(Deed::Water(point)),
            Tool::Seeds(crop) if once || self.is_empty(point) => Some(Deed::Sow(point, crop)),
            Tool::Find(find) if aimed.caught.is_none() && (once || self.has(find)) => {
                Some(Deed::Lay(point, find))
            }
            Tool::Axe
            | Tool::Hoe
            | Tool::WateringCan
            | Tool::Seeds(_)
            | Tool::Find(_)
            | Tool::Piece(_) => None,
        }
    }

    /// The middle button takes into the hand what goes with whatever is in sight.
    fn pick(&mut self, aimed: Aimed) {
        if let Some(Caught::Large(_)) = aimed.caught {
            self.hand.belt.take(Tool::Axe);
        } else if let Some(Caught::Built(hit)) = aimed.caught {
            self.hand.belt.take(Tool::Piece(hit.built.piece));
        } else if let Some(Caught::Small(wild)) = aimed.caught {
            let find = Find::from(wild.kind);
            if self.has(find) {
                self.hand.belt.take(Tool::Find(find));
            }
        } else if let Some(plant) = self.plot(aimed.point).and_then(|plot| plot.plant) {
            self.hand.belt.take(Tool::Seeds(plant.crop));
        } else {
            let under = CellPos::at(aimed.point - Vec3::Y * CELL * 0.5);
            let ground = self.homeland.0.land.cell(under).ground.once_dug();
            self.hand.belt.take(Tool::Spade);
            if self.me.belongings.bag.earths(ground) > 0 {
                self.hand.ground = ground;
            }
        }
    }

    fn has(&self, find: Find) -> bool {
        self.me.belongings.whole(Good::Find(find)) > 0
    }

    fn plot(&self, point: Vec3) -> Option<&Plot> {
        self.homeland.0.field.plot(PlotPos::at(point))
    }

    /// Whether going on watering along a row makes sense here.
    fn is_dry(&self, point: Vec3) -> bool {
        self.plot(point).is_some_and(|plot| plot.moisture < siltir_farming::field::WATERING * 0.9)
    }

    fn is_empty(&self, point: Vec3) -> bool {
        self.plot(point).is_some_and(|plot| plot.plant.is_none())
    }

    fn put_down(&mut self, point: Vec3) -> Deed {
        if self.me.belongings.bag.earths(self.hand.ground) == 0 {
            let other: Ground = next_ground(&self.me, self.hand.ground);
            self.hand.ground = other;
        }
        Deed::Fill(point, self.hand.ground)
    }
}
