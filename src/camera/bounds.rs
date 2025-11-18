use bevy::prelude::*;
use super::config::{MIN_HEIGHT, MAX_HEIGHT, MAP_MIN_X, MAP_MAX_X, MAP_MIN_Z, MAP_MAX_Z};

// Pomocná funkce pro omezení pozice kamery
pub fn clamp_camera_position(transform: &mut Transform) {
    // Omezení výšky (zoom)
    transform.translation.y = transform.translation.y.clamp(MIN_HEIGHT, MAX_HEIGHT);
    
    // Omezení horizontální pozice (hranice mapy)
    transform.translation.x = transform.translation.x.clamp(MAP_MIN_X, MAP_MAX_X);
    transform.translation.z = transform.translation.z.clamp(MAP_MIN_Z, MAP_MAX_Z);
}

// Systém pro kontinuální kontrolu hranic kamery
pub fn camera_bounds_clamp(
    mut camera_query: Query<&mut Transform, With<Camera>>,
) {
    if let Ok(mut transform) = camera_query.get_single_mut() {
        clamp_camera_position(&mut transform);
    }
}

