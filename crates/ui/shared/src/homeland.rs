/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:23.710322
+ Revised: 	2026/12/28 19:51:11.923664
*/

//! The world being played, and the one road by which it changes.

use crate::stage::{Stage, world_goes_on};
use bevy::prelude::*;
use siltir_building::{Builds, Built, Hit, Piece, Place};
use siltir_player::{Body, Gaze};
use siltir_realm::build::{Site, turn_towards};
use siltir_realm::{Belongings, Deed, News, Realm};
use siltir_world::scatter::Thing;
use siltir_world::{ChunkPos, Wild};
use std::collections::HashSet;

/// The world being played.
#[derive(Resource)]
pub struct Homeland(pub Realm);

/// Where the player sees from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    ThroughTheEyes,
    FromBehind,
    /// Face to face with the player.
    FromFront,
}

impl View {
    /// The one after this, in Minecraft's order.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::ThroughTheEyes => Self::FromBehind,
            Self::FromBehind => Self::FromFront,
            Self::FromFront => Self::ThroughTheEyes,
        }
    }
}

/// The player at this computer.
#[derive(Resource)]
pub struct Me {
    pub body: Body,
    pub gaze: Gaze,
    pub belongings: Belongings,
    pub view: View,
}

/// A point on the ground the player aims at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aimed {
    pub point: Vec3,
    /// The way the ground faces there.
    pub up: Vec3,
    /// What grows or stands in sight, closer than the ground.
    pub caught: Option<Caught>,
}

/// Something wild that the player aims at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Caught {
    Small(Wild),
    Large(Thing),
    Built(Hit),
}

impl Aimed {
    /// Where a piece would go, and how it would be turned. There is no answer where something wild
    /// is in the way.
    #[must_use]
    pub fn room_for(&self, piece: Piece, realm: &Realm, me: &Me) -> Option<(Place, u8)> {
        let onto = match self.caught {
            Some(Caught::Large(_)) => return None,
            Some(Caught::Built(hit)) => Some((hit.place, hit.built)),
            Some(Caught::Small(_)) | None => None,
        };
        let site = Site { point: self.point, out: self.up, onto };
        Some((site.place(realm, piece), turn_towards(me.gaze.yaw)))
    }
}

impl Me {
    /// Where something thrown away begins, and how fast it goes.
    #[must_use]
    pub fn throwing(&self) -> (Vec3, Vec3) {
        let way = self.gaze.direction();
        let from = self.body.eyes() - Vec3::Y * 0.3 + self.gaze.heading() * Vec3::NEG_Z * 0.3;
        (from, way * 5.0 + Vec3::Y * 1.5 + self.body.velocity * 0.5)
    }

    /// Whether a piece would be built into this body.
    #[must_use]
    pub fn is_in(&self, piece: Piece, place: Place, turn: u8) -> bool {
        let mut alone = Builds::default();
        let built = Built { piece, turn, open: false };
        alone.put(place, built);
        let parts = if piece == Piece::Torch { Vec::new() } else { alone.parts(place, built) };
        [0.35, 0.95, 1.5].iter().any(|high| {
            let point = self.body.feet + Vec3::Y * *high;
            parts.iter().any(|part| part.distance(point) < 0.26)
        })
    }
}

/// The chest or hopper the player looks into, by the place of its foot.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenChest(pub Option<Place>);

/// What the player aims at, if anything is close enough.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Aim(pub Option<Aimed>);

/// Asks for a deed to be done.
#[derive(Message, Clone, Copy, Debug)]
pub struct Do(pub Deed);

/// The pieces of land that look different now.
#[derive(Message, Clone, Debug)]
pub struct LandChanged(pub HashSet<ChunkPos>);

/// A plot was tilled, sown, watered, harvested or lost.
#[derive(Message, Clone, Copy, Debug)]
pub struct FieldChanged;

/// Something wild was taken or grew back in these columns of chunks.
#[derive(Message, Clone, Debug)]
pub struct WildChanged(pub HashSet<IVec2>);

/// A piece was built, taken down, opened or closed here.
#[derive(Message, Clone, Copy, Debug)]
pub struct BuiltChanged(pub Place);

/// Something to tell the player.
#[derive(Message, Clone, Copy, Debug)]
pub struct Told(pub News);

/// Whether there is a world with a player in it: when most systems have something to do.
#[must_use]
pub fn world_is_open(homeland: Option<Res<Homeland>>, me: Option<Res<Me>>) -> bool {
    homeland.is_some() && me.is_some()
}

pub fn build(app: &mut App) {
    app.init_resource::<OpenChest>();
    app.add_message::<Do>()
        .add_message::<LandChanged>()
        .add_message::<FieldChanged>()
        .add_message::<WildChanged>()
        .add_message::<BuiltChanged>()
        .add_message::<Told>()
        .add_systems(OnExit(Stage::Packing), |mut open: ResMut<OpenChest>| open.0 = None)
        .add_systems(OnEnter(Stage::Title), close)
        .add_systems(Update, (perform, pass_time).chain().run_if(world_goes_on));
}

fn close(mut commands: Commands, mut aim: ResMut<Aim>) {
    commands.remove_resource::<Homeland>();
    commands.remove_resource::<Me>();
    aim.0 = None;
}

#[derive(bevy::ecs::system::SystemParam)]
struct Heralds<'w> {
    land: MessageWriter<'w, LandChanged>,
    field: MessageWriter<'w, FieldChanged>,
    wild: MessageWriter<'w, WildChanged>,
    built: MessageWriter<'w, BuiltChanged>,
    news: MessageWriter<'w, Told>,
}

fn perform(
    mut asked: MessageReader<Do>,
    mut homeland: ResMut<Homeland>,
    mut me: ResMut<Me>,
    mut heralds: Heralds,
) {
    for Do(deed) in asked.read() {
        let outcome = homeland.0.perform(*deed, &mut me.belongings);
        if !outcome.redraw.is_empty() {
            heralds.land.write(LandChanged(outcome.redraw));
        }
        if outcome.field_changed {
            heralds.field.write(FieldChanged);
        }
        if !outcome.grown.is_empty() {
            heralds.wild.write(WildChanged(outcome.grown));
        }
        if let Some(place) = outcome.built {
            heralds.built.write(BuiltChanged(place));
        }
        if let Some(news) = outcome.news {
            heralds.news.write(Told(news));
        }
    }
}

fn pass_time(
    now: (Res<Time>, Res<Me>),
    mut homeland: ResMut<Homeland>,
    mut untended: Local<f32>,
    mut wild: MessageWriter<WildChanged>,
) {
    let (time, me) = now;
    homeland.0.clock.pass(time.delta_secs());
    homeland.0.work(time.delta_secs(), &[me.body.feet]);
    *untended += time.delta_secs();
    if *untended >= 1.0 {
        let back = homeland.0.tend(*untended);
        if !back.is_empty() {
            wild.write(WildChanged(back));
        }
        *untended = 0.0;
    }
}
