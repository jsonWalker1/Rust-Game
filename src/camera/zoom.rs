use bevy::prelude::*;
use bevy::input::mouse::MouseWheel;
use super::bounds::clamp_camera_position;
use super::config::{MIN_HEIGHT, MAX_HEIGHT, ZOOM_SPEED};

// Listener and controller: zoom with the mouse wheel
pub fn camera_zoom(
    mut mouse_wheel_events: EventReader<MouseWheel>,
    mut camera_query: Query<&mut Transform, With<Camera>>,
) {
    // Sum of all scroll events in this frame
    let mut total_scroll = 0.0;
    for event in mouse_wheel_events.read() {
        // Vertical scroll only (y)
        total_scroll += event.y;
    }
    
    // Zoom if there was any scrolling
    if total_scroll != 0.0 {
        if let Ok(mut transform) = camera_query.get_single_mut() {
            let current_height = transform.translation.y;
            
            // At the lowest height, ignore further zooming in
            // total_scroll > 0 means zoom in
            if current_height <= MIN_HEIGHT + 0.01 && total_scroll > 0.0 {
                // Block both the zoom and the horizontal movement
                return;
            }
            
            // Forward direction of the camera
            let forward = transform.forward();
            // Position after the zoom
            let new_position = transform.translation + forward * total_scroll * ZOOM_SPEED;
            
            // Is the new height allowed?
            if new_position.y >= MIN_HEIGHT && new_position.y <= MAX_HEIGHT {
                // Normal zoom, the height is in range
                transform.translation = new_position;
            } else if new_position.y < MIN_HEIGHT {
                // A zoom below the lowest height is not allowed at all,
                // including the horizontal movement
            } else {
                // Above the highest height, allow the horizontal movement only
                let horizontal_forward = Vec3::new(forward.x, 0.0, forward.z).normalize();
                if horizontal_forward.length() > 0.01 {
                    transform.translation += horizontal_forward * total_scroll * ZOOM_SPEED;
                }
            }
            
            // Keep the camera inside the height and map limits
            clamp_camera_position(&mut transform);
        }
    }
}

