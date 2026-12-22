use bevy::prelude::*;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonState;
use super::resources::CameraDragState;
use super::bounds::clamp_camera_position;
use super::config::DRAG_SENSITIVITY;

// Listener: mouse drag starts
pub fn camera_drag_start(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut drag_state: ResMut<CameraDragState>,
    windows: Query<&Window>,
) {
    for event in mouse_button_events.iter() {
        // Start when the left mouse button is pressed
        if event.button == MouseButton::Left && event.state.is_pressed() {
            let window = windows.single();
            if let Some(cursor_pos) = window.cursor_position() {
                drag_state.is_dragging = true;
                drag_state.last_cursor_pos = Some(cursor_pos);
            }
        }
    }
}

// Controller: moves the camera while dragging
pub fn camera_drag(
    mut drag_state: ResMut<CameraDragState>,
    mut camera_query: Query<&mut Transform, With<Camera>>,
    windows: Query<&Window>,
) {
    if !drag_state.is_dragging {
        return;
    }
    
    let window = windows.single();
    if let Some(current_cursor_pos) = window.cursor_position() {
        if let Some(last_pos) = drag_state.last_cursor_pos {
            // How far the mouse moved
            let delta = current_cursor_pos - last_pos;
            
            // Apply the movement to the camera
            if let Ok(mut transform) = camera_query.get_single_mut() {
                // Move in the XZ plane (horizontally)
                // Inverted: dragging right moves the camera left
                transform.translation.x -= delta.x * DRAG_SENSITIVITY;
                transform.translation.z -= delta.y * DRAG_SENSITIVITY; // Y is inverted in Bevy
                
                // Keep the camera inside the height and map limits
                clamp_camera_position(&mut transform);
            }
            
            // Remember the last position
            drag_state.last_cursor_pos = Some(current_cursor_pos);
        }
    }
}

// Listener: mouse drag ends
pub fn camera_drag_end(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut drag_state: ResMut<CameraDragState>,
) {
    for event in mouse_button_events.iter() {
        // Stop when the left mouse button is released
        if event.button == MouseButton::Left && event.state == ButtonState::Released {
            drag_state.is_dragging = false;
            drag_state.last_cursor_pos = None;
        }
    }
}

