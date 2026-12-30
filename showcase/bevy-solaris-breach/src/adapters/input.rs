//! Keyboard + Mouse input adapter feeding edge-buffered actions into `InputBuffer`.

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    adapters::{audio::AudioState, capture::CapturePlan},
    app::InputBuffer,
};

const KEY_TURN_SPEED: f32 = 2.35;
const MOUSE_SENSITIVITY: f32 = 0.0028;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (sample_controls, handle_cursor_grab));
    }
}

#[allow(clippy::too_many_arguments)]
fn sample_controls(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    capture: Option<Res<CapturePlan>>,
    cursor_q: Query<&CursorOptions, With<PrimaryWindow>>,
    mut input: ResMut<InputBuffer>,
    mut audio: ResMut<AudioState>,
) {
    if capture.is_some() {
        return;
    }

    let mut forward = 0.0;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        forward += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        forward -= 1.0;
    }

    let mut strafe = 0.0;
    if keys.pressed(KeyCode::KeyD) {
        strafe += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        strafe -= 1.0;
    }

    let mut yaw_delta = 0.0;
    if keys.pressed(KeyCode::KeyQ) || keys.pressed(KeyCode::ArrowLeft) {
        yaw_delta += KEY_TURN_SPEED * time.delta_secs();
    }
    if keys.pressed(KeyCode::KeyE) || keys.pressed(KeyCode::ArrowRight) {
        yaw_delta -= KEY_TURN_SPEED * time.delta_secs();
    }

    let cursor_locked = cursor_q
        .single()
        .is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
    if cursor_locked {
        yaw_delta -= mouse_motion.delta.x * MOUSE_SENSITIVITY;
    }

    input.forward = forward;
    input.strafe = strafe;
    input.yaw_delta += yaw_delta;

    let fire_just = keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::KeyJ)
        || (cursor_locked && mouse_buttons.just_pressed(MouseButton::Left));
    let fire_held = keys.pressed(KeyCode::Space)
        || keys.pressed(KeyCode::KeyJ)
        || (cursor_locked && mouse_buttons.pressed(MouseButton::Left));
    if fire_just {
        input.fire_edge = true;
    }
    input.fire_held = fire_held;

    if keys.just_pressed(KeyCode::ShiftLeft) || keys.just_pressed(KeyCode::ShiftRight) {
        input.dash_edge = true;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        input.reset_edge = true;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        audio.muted = !audio.muted;
    }
}

fn handle_cursor_grab(
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    capture: Option<Res<CapturePlan>>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if capture.is_some() {
        return;
    }
    let Ok(mut cursor) = cursor_q.single_mut() else {
        return;
    };
    if mouse_buttons.just_pressed(MouseButton::Left) && cursor.grab_mode == CursorGrabMode::None {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
    if keys.just_pressed(KeyCode::Escape) && cursor.grab_mode != CursorGrabMode::None {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}
