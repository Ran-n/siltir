//! The tools as things in the hand.

use crate::Step;
use crate::camera::Eye;
use crate::farmer::Grip;
use crate::work::Stroke;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use siltir_ui_shared::shape::{Limb, Shape, Stuff};
use siltir_ui_shared::worked::WorkedMaterial;
use siltir_ui_shared::{Hand, Me, Tool, View, Worked, paint};

const WOOD: u32 = 0x00A8_7A48;
const STEEL: u32 = 0x00A4_AAB0;
const CLOTH: u32 = 0x00C8_A874;

/// The tool seen in the hand. There is one for each view.
#[derive(Component)]
struct Held(View);

#[derive(Resource)]
struct Shed {
    meshes: HashMap<Tool, Handle<Mesh>>,
    material: Handle<WorkedMaterial>,
}

pub fn build(app: &mut App) {
    app.add_systems(Startup, stock_shed);
    app.add_systems(PostStartup, take_in_hand);
    app.add_systems(Update, (change_tool, swing).after(Step::Work).run_if(resource_exists::<Me>));
}

fn stock_shed(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    worked: Res<Worked>,
) {
    let meshes = Tool::ALL.map(|tool| (tool, meshes.add(shape_of(tool).worked())));
    commands.insert_resource(Shed { meshes: meshes.into(), material: worked.0.clone() });
}

fn take_in_hand(
    mut commands: Commands,
    shed: Res<Shed>,
    eye: Single<Entity, With<Eye>>,
    grip: Single<Entity, With<Grip>>,
) {
    for (view, parent) in [(View::ThroughTheEyes, *eye), (View::FromBehind, *grip)] {
        let look = (MeshMaterial3d(shed.material.clone()), Mesh3d::default());
        let held = commands.spawn((Held(view), look, Transform::default(), ChildOf(parent))).id();
        if view == View::ThroughTheEyes {
            commands.entity(held).insert(NotShadowCaster);
        }
    }
}

fn change_tool(hand: Res<Hand>, shed: Res<Shed>, mut held: Query<&mut Mesh3d, With<Held>>) {
    for mut mesh in &mut held {
        if let Some(wanted) = shed.meshes.get(&hand.tool) {
            mesh.set_if_neq(Mesh3d(wanted.clone()));
        }
    }
}

fn swing(
    time: Res<Time>,
    me: Res<Me>,
    using: (Res<Stroke>, Res<Hand>),
    mut held: Query<(&Held, &mut Transform, &mut Visibility)>,
) {
    let (stroke, hand) = using;
    let push = (stroke.swing * std::f32::consts::PI).sin();
    let pace = me.body.velocity.xz().length().min(8.0) / 8.0;
    let beat = time.elapsed_secs() * 9.0;
    for (view, mut place, mut sight) in &mut held {
        *sight = if view.0 == me.view { Visibility::Inherited } else { Visibility::Hidden };
        if view.0 == View::FromBehind {
            *place = Transform::from_rotation(Quat::from_rotation_x(-0.35 + push * 0.5));
            continue;
        }
        let bob = Vec3::new((beat * 0.5).cos() * 0.014, beat.sin().abs() * -0.018, 0.0) * pace;
        let small = matches!(hand.tool, Tool::Seeds(_) | Tool::WateringCan);
        let rest = if small { Vec3::new(0.30, -0.34, -0.62) } else { Vec3::new(0.34, -0.38, -0.62) };
        place.translation = rest + bob + Vec3::new(-0.05, -0.02, -0.16) * push;
        place.rotation = if small {
            Quat::from_euler(EulerRot::YXZ, 0.35, -push * 0.8, push * 0.4)
        } else {
            Quat::from_euler(EulerRot::YXZ, 0.25, -0.95 - push * 0.55, 0.1)
        };
        place.scale = Vec3::splat(if small { 0.75 } else { 0.62 });
    }
}

/// The shape of a tool. The hand holds it at the origin and its working end points down.
fn shape_of(tool: Tool) -> Shape {
    let mut shape = Shape::default();
    match tool {
        Tool::Spade => {
            handle(&mut shape, 0.75);
            grip(&mut shape);
            blade(&mut shape);
        }
        Tool::Rake => {
            handle(&mut shape, 0.9);
            shape.stuff = Stuff::Metal;
            let bar = Limb { from: Vec3::new(-0.24, -0.9, 0.0), to: Vec3::new(0.24, -0.9, 0.0), thick: 0.018, thin: 0.018 };
            shape.limb(bar, 8, paint(STEEL));
            for tooth in 0_u8..8 {
                let from = Vec3::new(-0.22 + f32::from(tooth) * 0.063, -0.9, 0.0);
                let to = from + Vec3::new(0.0, -0.07, -0.05);
                shape.limb(Limb { from, to, thick: 0.009, thin: 0.004 }, 5, paint(STEEL));
            }
        }
        Tool::Hoe => {
            handle(&mut shape, 0.9);
            shape.stuff = Stuff::Metal;
            let neck = Limb { from: Vec3::Y * -0.88, to: Vec3::new(0.0, -0.96, -0.08), thick: 0.02, thin: 0.014 };
            shape.limb(neck, 7, paint(STEEL));
            shape.ball(Vec3::new(0.0, -1.0, -0.15), Vec3::new(0.1, 0.012, 0.1), 7, |_| paint(STEEL));
        }
        Tool::WateringCan => can(&mut shape),
        Tool::Seeds(_) => pouch(&mut shape),
    }
    shape
}

fn handle(shape: &mut Shape, long: f32) {
    shape.stuff = Stuff::Wood;
    let stick = Limb { from: Vec3::Y * 0.55, to: Vec3::Y * -long, thick: 0.019, thin: 0.021 };
    shape.limb(stick, 16, paint(WOOD));
}

fn grip(shape: &mut Shape) {
    let bar = Limb { from: Vec3::new(-0.07, 0.56, 0.0), to: Vec3::new(0.07, 0.56, 0.0), thick: 0.02, thin: 0.02 };
    shape.limb(bar, 8, paint(WOOD) * 0.8);
}

fn blade(shape: &mut Shape) {
    shape.stuff = Stuff::Metal;
    let steel = paint(STEEL);
    let socket = Limb { from: Vec3::Y * -0.62, to: Vec3::Y * -0.8, thick: 0.03, thin: 0.026 };
    shape.limb(socket, 8, steel * 0.8);
    shape.ball(Vec3::new(0.0, -0.92, 0.0), Vec3::new(0.115, 0.19, 0.016), 24, |way| {
        steel * (1.0 - 0.25 * way.y)
    });
}

fn can(shape: &mut Shape) {
    shape.stuff = Stuff::Metal;
    let tin = paint(0x0068_A090);
    let body = Limb { from: Vec3::Y * -0.28, to: Vec3::Y * -0.04, thick: 0.13, thin: 0.12 };
    shape.limb(body, 40, tin);
    shape.ball(Vec3::Y * -0.28, Vec3::new(0.13, 0.008, 0.13), 20, |_| tin * 0.7);
    shape.ball(Vec3::Y * -0.05, Vec3::new(0.12, 0.012, 0.12), 20, |_| tin * 0.45);
    let spout = Limb { from: Vec3::new(0.0, -0.23, -0.1), to: Vec3::new(0.0, -0.01, -0.34), thick: 0.026, thin: 0.016 };
    shape.limb(spout, 20, tin * 1.1);
    let rose = Limb { from: spout.to, to: Vec3::new(0.0, 0.02, -0.375), thick: 0.018, thin: 0.045 };
    shape.limb(rose, 28, paint(0x00C0_9A50));
    let bow = [
        Vec3::new(0.0, -0.05, 0.1),
        Vec3::new(0.0, 0.06, 0.08),
        Vec3::new(0.0, 0.08, 0.0),
        Vec3::new(0.0, 0.05, -0.08),
        Vec3::new(0.0, -0.05, -0.1),
    ];
    shape.cord(&bow, 0.012, tin * 0.85);
}

fn pouch(shape: &mut Shape) {
    shape.stuff = Stuff::Cloth;
    let cloth = paint(CLOTH);
    shape.ball(Vec3::Y * -0.12, Vec3::new(0.09, 0.1, 0.08), 22, |way| cloth * (0.85 + way.y * 0.15));
    let neck = Limb { from: Vec3::Y * -0.045, to: Vec3::Y * 0.01, thick: 0.04, thin: 0.065 };
    shape.limb(neck, 12, cloth * 1.05);
    let string = Limb { from: Vec3::Y * -0.045, to: Vec3::Y * -0.03, thick: 0.046, thin: 0.046 };
    shape.limb(string, 12, paint(0x0080_3A28));
}
