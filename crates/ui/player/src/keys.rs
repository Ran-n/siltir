/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:21.020333
+ Revised: 	2026/12/27 21:36:43.381242
*/

//! What each key and the mouse mean. They are the ones players know from Minecraft.

use crate::Step;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, WindowFocused};
use siltir_player::Intent;
use siltir_ui_shared::{Hand, Me, Stage, Tool, View};
use siltir_world::Ground;

/// Radians turned for each dot the mouse moves.
const TURNING: f32 = 0.0021;

const NUMBERS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

/// The longest time between two presses that count as one double press, in seconds.
const DOUBLE: f32 = 0.3;

/// Which way the player wants to go.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Wish(pub Intent);

pub fn build(app: &mut App) {
    app.init_resource::<Wish>();
    app.add_systems(OnEnter(Stage::Playing), hold_cursor);
    app.add_systems(OnExit(Stage::Playing), free_cursor);
    app.add_systems(Update, (pause, pause_when_left));
    app.add_systems(
        Update,
        (turn, wish, choose_tool, switch_view).in_set(Step::Look).run_if(in_state(Stage::Playing)),
    );
}

fn hold_cursor(mut cursors: Query<&mut CursorOptions>) {
    for mut cursor in &mut cursors {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}

fn free_cursor(mut cursors: Query<&mut CursorOptions>, mut wish: ResMut<Wish>) {
    wish.0 = Intent::default();
    for mut cursor in &mut cursors {
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }
}

fn pause(
    keys: Res<ButtonInput<KeyCode>>,
    stage: Res<State<Stage>>,
    mut next: ResMut<NextState<Stage>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        match stage.get() {
            Stage::Playing => next.set(Stage::Paused),
            Stage::Paused => next.set(Stage::Playing),
            Stage::Title | Stage::Growing => {}
        }
    }
}

/// Someone who switches to another window should not come back to a changed world.
fn pause_when_left(
    mut focus: MessageReader<WindowFocused>,
    stage: Res<State<Stage>>,
    mut next: ResMut<NextState<Stage>>,
) {
    if focus.read().any(|change| !change.focused) && *stage.get() == Stage::Playing {
        next.set(Stage::Paused);
    }
}

fn turn(mouse: Res<AccumulatedMouseMotion>, mut me: ResMut<Me>) {
    if mouse.delta != Vec2::ZERO {
        me.gaze.turn(-mouse.delta.x * TURNING, -mouse.delta.y * TURNING);
    }
}

/// Running, once begun, goes on until the player stops walking forward.
#[derive(Default)]
struct Run {
    on: bool,
    /// Seconds since the forward key was last pressed, if it ever was.
    since: Option<f32>,
}

fn wish(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut wish: ResMut<Wish>,
    mut run: Local<Run>,
) {
    let push = |forth: [KeyCode; 2], back: [KeyCode; 2]| {
        f32::from(u8::from(keys.any_pressed(forth))) - f32::from(u8::from(keys.any_pressed(back)))
    };
    let walk = Vec2::new(
        push([KeyCode::KeyD, KeyCode::ArrowRight], [KeyCode::KeyA, KeyCode::ArrowLeft]),
        push([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]),
    );
    run.since = run.since.map(|since| since + time.delta_secs());
    if keys.just_pressed(KeyCode::KeyW) {
        run.on = run.since.is_some_and(|since| since < DOUBLE);
        run.since = Some(0.0);
    }
    run.on |= keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    run.on &= walk.y > 0.0;
    wish.0 = Intent {
        walk,
        jump: keys.pressed(KeyCode::Space),
        run: run.on,
        sneak: keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]),
    };
}

fn choose_tool(
    keys: Res<ButtonInput<KeyCode>>,
    wheel: Res<AccumulatedMouseScroll>,
    mut hand: ResMut<Hand>,
) {
    let number = NUMBERS.iter().position(|key| keys.just_pressed(*key));
    if let Some(tool) = number.and_then(|number| Tool::ALL.get(number)) {
        hand.tool = *tool;
    }
    if wheel.delta.y != 0.0 {
        hand.tool = hand.tool.step(if wheel.delta.y > 0.0 { -1 } else { 1 });
    }
}

/// The next kind of ground with a whole earth in the bag, or the same one if there is no other.
#[must_use]
pub fn next_ground(me: &Me, now: Ground) -> Ground {
    let kinds = Ground::ALL.iter().cycle().skip_while(|kind| **kind != now).skip(1);
    kinds
        .take(Ground::ALL.len())
        .find(|kind| kind.once_dug() == **kind && me.belongings.bag.earths(**kind) > 0)
        .copied()
        .unwrap_or(now)
}

fn switch_view(keys: Res<ButtonInput<KeyCode>>, mut me: ResMut<Me>) {
    if keys.just_pressed(KeyCode::F5) {
        me.view = match me.view {
            View::ThroughTheEyes => View::FromBehind,
            View::FromBehind => View::ThroughTheEyes,
        };
    }
}
