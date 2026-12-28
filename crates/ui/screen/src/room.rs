/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 02:18:21.102922
+ Revised: 	2026/12/28 02:18:21.102922
*/

//! Keeps menus whole on small screens, and clear of whatever lies at the foot of the screen.

use bevy::prelude::*;

/// The height that everything is laid out for. On lower screens everything is drawn smaller.
const HEIGHT: f32 = 860.0;

/// How much of the foot of the screen is taken, in the units of the layout.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct FootTaken(pub f32);

/// A layer over the whole screen whose content stays clear of the foot.
#[derive(Component)]
pub struct AboveFoot;

pub fn build(app: &mut App) {
    app.init_resource::<FootTaken>();
    app.add_systems(PostUpdate, (fit, make_room).before(bevy::ui::UiSystems::Prepare));
}

fn fit(cameras: Query<&Camera>, mut scale: ResMut<UiScale>) {
    let heights = cameras.iter().filter_map(Camera::logical_target_size).map(|size| size.y);
    let Some(height) = heights.reduce(f32::max) else { return };
    let wanted = (height / HEIGHT).clamp(0.6, 1.0);
    if (scale.0 - wanted).abs() > 0.001 {
        scale.0 = wanted;
    }
}

fn make_room(taken: Res<FootTaken>, mut layers: Query<Mut<Node>, With<AboveFoot>>) {
    let wanted = px(taken.0);
    for mut layer in &mut layers {
        if layer.padding.bottom != wanted {
            layer.padding.bottom = wanted;
        }
    }
}
