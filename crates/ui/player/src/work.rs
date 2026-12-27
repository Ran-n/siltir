//! Uses the tool in hand where the player aims.

use crate::Step;
use crate::keys::next_ground;
use bevy::prelude::*;
use siltir_realm::Deed;
use siltir_ui_shared::{Aim, Do, Hand, Homeland, Me, Stage, Tool};
use siltir_world::{CellPos, Ground};

/// Seconds between strokes while the button stays down.
const SOFT: f32 = 0.27;
const HARD: f32 = 0.75;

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
    keys: Res<'w, ButtonInput<KeyCode>>,
    hand: ResMut<'w, Hand>,
    aim: Res<'w, Aim>,
    me: Res<'w, Me>,
    homeland: Res<'w, Homeland>,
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
    if hands.keys.just_pressed(KeyCode::KeyE) {
        asked.write(Do(Deed::Harvest(aimed.point)));
        stroke.swing = 1.0;
        return;
    }
    let fresh = hands.mouse.any_just_pressed([MouseButton::Left, MouseButton::Right]);
    if stroke.rest > 0.0 && !fresh {
        return;
    }
    let deed = if hands.mouse.pressed(MouseButton::Left) {
        hands.use_tool(aimed.point)
    } else if hands.mouse.pressed(MouseButton::Right) && hands.hand.tool == Tool::Spade {
        Some(hands.put_down(aimed.point))
    } else {
        None
    };
    if let Some(deed) = deed {
        let ground = hands.homeland.0.land.cell(CellPos::at(aimed.point)).ground;
        let digs = matches!(deed, Deed::Dig(_) | Deed::Level(..));
        stroke.rest = if digs && ground.is_hard() { HARD } else { SOFT };
        stroke.swing = 1.0;
        asked.write(Do(deed));
    }
}

impl Hands<'_> {
    fn use_tool(&self, point: Vec3) -> Option<Deed> {
        let once = self.mouse.just_pressed(MouseButton::Left);
        match self.hand.tool {
            Tool::Spade => Some(Deed::Dig(point)),
            Tool::Rake => Some(Deed::Level(point, self.me.body.feet.y)),
            Tool::Hoe if once => Some(Deed::Till(point)),
            Tool::WateringCan => Some(Deed::Water(point)).filter(|_| once || self.is_dry(point)),
            Tool::Seeds(crop) if once || self.is_empty(point) => Some(Deed::Sow(point, crop)),
            Tool::Hoe | Tool::Seeds(_) => None,
        }
    }

    /// Whether going on watering along a row makes sense here.
    fn is_dry(&self, point: Vec3) -> bool {
        let plot = self.homeland.0.field.plot(siltir_farming::PlotPos::at(point));
        plot.is_some_and(|plot| plot.moisture < siltir_farming::field::WATERING * 0.9)
    }

    fn is_empty(&self, point: Vec3) -> bool {
        let plot = self.homeland.0.field.plot(siltir_farming::PlotPos::at(point));
        plot.is_some_and(|plot| plot.plant.is_none())
    }

    fn put_down(&mut self, point: Vec3) -> Deed {
        if self.me.belongings.bag.earths(self.hand.ground) == 0 {
            let other: Ground = next_ground(&self.me, self.hand.ground);
            self.hand.ground = other;
        }
        Deed::Fill(point, self.hand.ground)
    }
}
