use bevy::prelude::*;
use bevy::input::mouse::MouseWheel;
use super::bounds::clamp_camera_position;
use super::config::{MIN_HEIGHT, MAX_HEIGHT, ZOOM_SPEED};

// Listener a Controller: Zoomování kamery pomocí kolečka myši
pub fn camera_zoom(
    mut mouse_wheel_events: EventReader<MouseWheel>,
    mut camera_query: Query<&mut Transform, With<Camera>>,
) {
    // Součet všech scroll eventů v tomto frame
    let mut total_scroll = 0.0;
    for event in mouse_wheel_events.read() {
        // Použijeme vertikální scroll (y komponenta)
        total_scroll += event.y;
    }
    
    // Pokud došlo k scrollování, aplikuj zoom
    if total_scroll != 0.0 {
        if let Ok(mut transform) = camera_query.get_single_mut() {
            let current_height = transform.translation.y;
            
            // Pokud je kamera na minimální výšce a scrollujeme dolů (zoom in), nedělej nic
            // total_scroll > 0 znamená scroll dolů (zoom in)
            if current_height <= MIN_HEIGHT + 0.01 && total_scroll > 0.0 {
                // Kamera je na minimální výšce a uživatel scrolluje dolů - nedovolíme další zoom in ani horizontální pohyb
                return;
            }
            
            // Získání směru dopředu kamery
            let forward = transform.forward();
            // Nová pozice po zoomování
            let new_position = transform.translation + forward * total_scroll * ZOOM_SPEED;
            
            // Kontrola, zda nová výška je v povoleném rozsahu
            if new_position.y >= MIN_HEIGHT && new_position.y <= MAX_HEIGHT {
                // Normální zoom - výška je v povoleném rozsahu
                transform.translation = new_position;
            } else if new_position.y < MIN_HEIGHT {
                // Pokud by zoom vedl pod minimální výšku, nedovolíme to vůbec
                // (ani horizontální pohyb)
            } else {
                // Pokud by zoom vedl nad maximální výšku, povolíme pouze horizontální pohyb
                let horizontal_forward = Vec3::new(forward.x, 0.0, forward.z).normalize();
                if horizontal_forward.length() > 0.01 {
                    transform.translation += horizontal_forward * total_scroll * ZOOM_SPEED;
                }
            }
            
            // Omezení pozice kamery (výška a hranice mapy)
            clamp_camera_position(&mut transform);
        }
    }
}

