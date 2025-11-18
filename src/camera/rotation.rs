use bevy::prelude::*;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonState;
use super::resources::CameraRotateState;
use super::config::ROTATION_SENSITIVITY;

// Listener: Začátek rotace kamery
pub fn camera_rotate_start(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut rotate_state: ResMut<CameraRotateState>,
    windows: Query<&Window>,
) {
    for event in mouse_button_events.iter() {
        // Začátek rotace při stisknutí prostředního tlačítka myši
        if event.button == MouseButton::Middle && event.state.is_pressed() {
            let window = windows.single();
            if let Some(cursor_pos) = window.cursor_position() {
                rotate_state.is_rotating = true;
                rotate_state.last_cursor_pos = Some(cursor_pos);
            }
        }
    }
}

// Controller: Aktualizace rotace kamery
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
            // Vypočítání rozdílu pozice myši
            let delta = current_cursor_pos - last_pos;
            
            // Aplikace rotace na kameru
            if let Ok(mut transform) = camera_query.get_single_mut() {
                // Rotace kolem osy Y (yaw) - horizontální rotace
                let yaw_delta = -delta.x * ROTATION_SENSITIVITY;
                transform.rotate_y(yaw_delta);
                
                // Rotace kolem lokální osy X (pitch) - vertikální rotace
                let pitch_delta = -delta.y * ROTATION_SENSITIVITY;
                transform.rotate_local_x(pitch_delta);
            }
            
            // Aktualizace poslední pozice
            rotate_state.last_cursor_pos = Some(current_cursor_pos);
        }
    }
}

// Listener: Konec rotace kamery
pub fn camera_rotate_end(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut rotate_state: ResMut<CameraRotateState>,
) {
    for event in mouse_button_events.iter() {
        // Konec rotace při uvolnění prostředního tlačítka myši
        if event.button == MouseButton::Middle && event.state == ButtonState::Released {
            rotate_state.is_rotating = false;
            rotate_state.last_cursor_pos = None;
        }
    }
}

