/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:17.312629
+ Revised: 	2026/12/27 19:49:17.312629
*/

//! Keeps the plots and plants on the screen in step with the fields.

use crate::crops::{Form, crop_shape};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use siltir_farming::{Crop, Plant, Plot, PlotPos};
use siltir_heredity::Trait;
use siltir_ui_shared::shape::{Corner, Shape};
use siltir_ui_shared::style::renewed;
use siltir_ui_shared::{
    Drawn as OnScreen, FieldChanged, Homeland, LandChanged, Look, paint, world_is_open,
};
use siltir_world::Land;

/// Seconds between looks at how the plants have grown.
const LOOK: f32 = 1.0;
/// How many shades each crop comes in.
const SHADES: u8 = 6;

/// Which mesh a plant uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Costume {
    crop: Crop,
    form: Form,
    shade: u8,
}

/// One plot on the screen.
struct Drawn {
    soil: Entity,
    wet: bool,
    plant: Option<(Entity, Costume)>,
}

#[derive(Resource, Default)]
struct Rows {
    plots: HashMap<PlotPos, Drawn>,
    costumes: HashMap<Costume, Handle<Mesh>>,
    until_look: f32,
}

#[derive(Resource)]
struct Looks {
    dry: Handle<StandardMaterial>,
    wet: Handle<StandardMaterial>,
    plant: Handle<StandardMaterial>,
}

pub fn build(app: &mut App) {
    renewed::<Rows>(app);
    app.add_systems(Startup, make_looks);
    app.add_systems(Update, tend_rows.run_if(world_is_open));
}

fn make_looks(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut plain = |tint: Color, rough: f32| {
        materials.add(StandardMaterial {
            base_color: tint,
            perceptual_roughness: rough,
            reflectance: 0.25,
            cull_mode: None,
            ..StandardMaterial::default()
        })
    };
    commands.insert_resource(Looks {
        dry: plain(Color::WHITE, 0.95),
        wet: plain(Color::srgb(0.66, 0.62, 0.62), 0.6),
        plant: plain(Color::WHITE, 0.75),
    });
}

/// The means to draw a field.
#[derive(bevy::ecs::system::SystemParam)]
struct Easel<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    looks: Res<'w, Looks>,
    look: Res<'w, Look>,
}

fn tend_rows(
    time: Res<Time>,
    homeland: Res<Homeland>,
    mut rows: ResMut<Rows>,
    painting: (Easel, MessageReader<FieldChanged>, MessageReader<LandChanged>),
) {
    let (mut easel, mut field_changes, mut land_changes) = painting;
    rows.until_look -= time.delta_secs();
    let changed = field_changes.read().count() + land_changes.read().count() > 0;
    if !changed && rows.until_look > 0.0 {
        return;
    }
    rows.until_look = LOOK;
    let field = &homeland.0.field;
    rows.plots.retain(|pos, drawn| {
        let keep = field.plot(*pos).is_some();
        if !keep {
            easel.commands.entity(drawn.soil).despawn();
        }
        keep
    });
    for (pos, plot) in field.plots() {
        let Rows { plots, costumes, .. } = &mut *rows;
        let drawn = plots.entry(pos).or_insert_with(|| Drawn {
            soil: easel.spawn_soil(&homeland.0.land, pos, plot),
            wet: false,
            plant: None,
        });
        easel.wet(drawn, plot.moisture);
        easel.dress(drawn, costumes, (pos, plot.plant));
    }
}

impl Easel<'_, '_> {
    fn spawn_soil(&mut self, land: &Land, pos: PlotPos, plot: &Plot) -> Entity {
        let mesh = Mesh3d(self.meshes.add(soil(land, pos, plot.height)));
        let look = MeshMaterial3d(self.looks.dry.clone());
        let place = Transform::from_translation(pos.centre(plot.height));
        self.commands.spawn((OnScreen, mesh, look, place)).id()
    }

    fn wet(&mut self, drawn: &mut Drawn, moisture: f32) {
        let wet = moisture > 0.0;
        if drawn.wet != wet {
            drawn.wet = wet;
            let look = if wet { &self.looks.wet } else { &self.looks.dry };
            self.commands.entity(drawn.soil).insert(MeshMaterial3d(look.clone()));
        }
    }

    fn dress(
        &mut self,
        drawn: &mut Drawn,
        costumes: &mut HashMap<Costume, Handle<Mesh>>,
        (pos, plant): (PlotPos, Option<Plant>),
    ) {
        let Some(plant) = plant else {
            if let Some((old, _)) = drawn.plant.take() {
                self.commands.entity(old).despawn();
            }
            return;
        };
        let costume = Costume::of(&plant);
        let turn = f32::from(u8::try_from((pos.x * 7 + pos.z * 13).rem_euclid(4)).unwrap_or(0));
        let place = Transform::from_xyz(0.0, 0.05, 0.0)
            .with_rotation(Quat::from_rotation_y(turn * std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::splat(costume.form.scale(plant.growth)));
        let mesh = costumes.entry(costume).or_insert_with(|| {
            let hue = f32::from(costume.shade) / f32::from(SHADES - 1);
            self.meshes.add(crop_shape(*self.look, (costume.crop, costume.form, hue)).mesh())
        });
        if let Some((entity, old)) = &mut drawn.plant {
            self.commands.entity(*entity).insert(place);
            if *old != costume {
                *old = costume;
                self.commands.entity(*entity).insert(Mesh3d(mesh.clone()));
            }
        } else {
            let look = MeshMaterial3d(self.looks.plant.clone());
            let parts = (Mesh3d(mesh.clone()), look, place, ChildOf(drawn.soil));
            drawn.plant = Some((self.commands.spawn(parts).id(), costume));
        }
    }
}

impl Costume {
    fn of(plant: &Plant) -> Self {
        let hue = plant.heritage.part(Trait::Hue) * f32::from(SHADES);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "0 to 6")]
        let shade = (hue as u8).min(SHADES - 1);
        Self { crop: plant.crop, form: Form::at(plant.growth), shade }
    }
}

/// Turned soil with furrows, lying on the ground as it is.
fn soil(land: &Land, pos: PlotPos, height: f32) -> Mesh {
    const STEPS: u8 = 12;
    let mut shape = Shape::default();
    let middle = pos.centre(height);
    let line = f32::from(STEPS);
    let floor = |x: f32, z: f32| {
        let from = middle + Vec3::new(x, 0.7, z);
        land.floor_below(from, 1.4).map_or(0.0, |y| (y - height).clamp(-0.4, 0.4))
    };
    for row in 0..=STEPS {
        for column in 0..=STEPS {
            let at = Vec2::new(f32::from(column), f32::from(row)) / line - 0.5;
            let edge = (0.5 - at.abs().max_element()) * 2.0;
            let ridge = (at.x * std::f32::consts::TAU * 3.0).cos() * 0.5 + 0.5;
            let clod = siltir_world::noise::plane(7, (middle.xz() + at) * 5.0) * 0.028;
            let rise = if edge <= 0.0 { 0.02 } else { 0.05 + ridge * 0.055 + clod };
            let colour = paint(0x005E_3B24) * (0.6 + ridge * 0.45 + clod * 6.0);
            shape.corner(Corner {
                at: Vec3::new(at.x * 1.04, floor(at.x, at.y) + rise, at.y * 1.04),
                normal: Vec3::Y,
                uv: Vec2::ZERO,
                colour,
            });
        }
    }
    let wide = u32::from(STEPS) + 1;
    for row in 0..u32::from(STEPS) {
        for column in 0..u32::from(STEPS) {
            let first = row * wide + column;
            shape.quad([first, first + wide, first + wide + 1, first + 1]);
        }
    }
    shape.mesh().with_computed_normals()
}
