use bevy::prelude::*;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonState;
use super::resources::CameraRotateState;
use super::config::ROTATION_SENSITIVITY;

// Listener: camera rotation starts
pub fn camera_rotate_start(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut rotate_state: ResMut<CameraRotateState>,
    windows: Query<&Window>,
) {
    for event in mouse_button_events.iter() {
        // Start when the middle mouse button is pressed
        if event.button == MouseButton::Middle && event.state.is_pressed() {
            let window = windows.single();
            if let Some(cursor_pos) = window.cursor_position() {
                rotate_state.is_rotating = true;
                rotate_state.last_cursor_pos = Some(cursor_pos);
            }
        }
    }
}

// Controller: rotates the camera
pub fn camera_rotate(
    mut rotate_state: ResMut<CameraRotateState>,
    mut camera_query: Query<&mut Transform, With<Camera>>,
    windows: Query<&Window>,
) {
    if !rotate_state.is_rotating {
        return;
    }
    
    let window = windows.single();
    if let Some(current_cursor_pos) = window.cursor_position() {
        if let Some(last_pos) = rotate_state.last_cursor_pos {
            // How far the mouse moved
            let delta = current_cursor_pos - last_pos;
            
            // Apply the rotation to the camera
            if let Ok(mut transform) = camera_query.get_single_mut() {
                // Around the Y axis (yaw), horizontal
                let yaw_delta = -delta.x * ROTATION_SENSITIVITY;
                transform.rotate_y(yaw_delta);
                
                // Around the local X axis (pitch), vertical
                let pitch_delta = -delta.y * ROTATION_SENSITIVITY;
                transform.rotate_local_x(pitch_delta);
            }
            
            // Remember the last position
            rotate_state.last_cursor_pos = Some(current_cursor_pos);
        }
    }
}

// Listener: camera rotation ends
pub fn camera_rotate_end(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut rotate_state: ResMut<CameraRotateState>,
) {
    for event in mouse_button_events.iter() {
        // Stop when the middle mouse button is released
        if event.button == MouseButton::Middle && event.state == ButtonState::Released {
            rotate_state.is_rotating = false;
            rotate_state.last_cursor_pos = None;
        }
    }
}

