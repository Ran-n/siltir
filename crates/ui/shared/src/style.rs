/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:24.387504
+ Revised: 	2026/12/27 22:19:58.264586
*/

//! The two looks of the game, and starting everything drawn afresh.

use crate::stage::Stage;
use bevy::ecs::component::Mutable;
use bevy::prelude::*;

/// How the world is drawn. The world itself is the same in both.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Look {
    #[default]
    Realistic,
    Cartoon,
}

impl Look {
    /// Both looks, in the order they are listed.
    pub const ALL: [Self; 2] = [Self::Realistic, Self::Cartoon];

    /// The short name it is saved as.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Realistic => "realistic",
            Self::Cartoon => "cartoon",
        }
    }

    /// The look saved under a name. Anything unknown is the usual one.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        Self::ALL.into_iter().find(|look| look.code() == code).unwrap_or_default()
    }

    /// Picks what belongs to the look in use.
    pub fn choose<Thing>(self, realistic: Thing, cartoon: Thing) -> Thing {
        match self {
            Self::Realistic => realistic,
            Self::Cartoon => cartoon,
        }
    }

    /// What the shaders get to know: `x` is 0 for realistic and 1 for cartoon.
    #[must_use]
    pub fn for_shaders(self) -> Vec4 {
        Vec4::new(self.choose(0.0, 1.0), 0.0, 0.0, 0.0)
    }
}

/// Marks what shows a part of the open world and goes when the world is closed or drawn again.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Drawn;

/// Adds a resource that starts afresh whenever the world is closed or drawn again.
pub fn renewed<Kept: Resource + Component<Mutability = Mutable> + Default>(app: &mut App) {
    let renew = |mut kept: ResMut<Kept>| *kept = Kept::default();
    app.init_resource::<Kept>();
    app.add_systems(OnEnter(Stage::Title), renew);
    app.add_systems(OnEnter(Stage::Growing), renew);
}

pub fn build(app: &mut App) {
    app.init_resource::<Look>();
    app.add_systems(OnEnter(Stage::Title), clear);
    app.add_systems(OnEnter(Stage::Growing), clear);
    app.add_systems(Update, draw_again.run_if(resource_changed::<Look>));
}

fn clear(drawn: Query<Entity, With<Drawn>>, mut commands: Commands) {
    drawn.iter().for_each(|entity| commands.entity(entity).despawn());
}

/// Nearly every shape and colour depends on the look, so the whole world is drawn again.
fn draw_again(stage: Res<State<Stage>>, mut next: ResMut<NextState<Stage>>) {
    if stage.get().goes_on() || *stage.get() == Stage::Paused {
        next.set(Stage::Growing);
    }
}
