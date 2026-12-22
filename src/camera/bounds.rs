use bevy::prelude::*;
use super::config::{MIN_HEIGHT, MAX_HEIGHT, MAP_MIN_X, MAP_MAX_X, MAP_MIN_Z, MAP_MAX_Z};

// Keeps the camera position inside the limits
pub fn clamp_camera_position(transform: &mut Transform) {
    // Height limit (zoom)
    transform.translation.y = transform.translation.y.clamp(MIN_HEIGHT, MAX_HEIGHT);
    
    // Horizontal limit (map edges)
    transform.translation.x = transform.translation.x.clamp(MAP_MIN_X, MAP_MAX_X);
    transform.translation.z = transform.translation.z.clamp(MAP_MIN_Z, MAP_MAX_Z);
}

// Checks the camera limits every frame
pub fn camera_bounds_clamp(
    mut camera_query: Query<&mut Transform, With<Camera>>,
) {
    if let Ok(mut transform) = camera_query.get_single_mut() {
        clamp_camera_position(&mut transform);
    }
}

