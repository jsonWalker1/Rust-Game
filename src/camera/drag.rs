use bevy::prelude::*;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonState;
use super::resources::CameraDragState;
use super::bounds::clamp_camera_position;
use super::config::DRAG_SENSITIVITY;

// Listener: Začátek tažení myší
pub fn camera_drag_start(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut drag_state: ResMut<CameraDragState>,
    windows: Query<&Window>,
) {
    for event in mouse_button_events.iter() {
        // Začátek tažení při stisknutí levého tlačítka myši
        if event.button == MouseButton::Left && event.state.is_pressed() {
            let window = windows.single();
            if let Some(cursor_pos) = window.cursor_position() {
                drag_state.is_dragging = true;
                drag_state.last_cursor_pos = Some(cursor_pos);
            }
        }
    }
}

// Controller: Aktualizace pozice kamery při tažení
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
            // Vypočítání rozdílu pozice myši
            let delta = current_cursor_pos - last_pos;
            
            // Aplikace pohybu na kameru
            if let Ok(mut transform) = camera_query.get_single_mut() {
                // Pohyb v rovině XZ (horizontálně)
                // Invertovaný směr - když táhneme doprava, kamera se pohybuje doleva
                transform.translation.x -= delta.x * DRAG_SENSITIVITY;
                transform.translation.z -= delta.y * DRAG_SENSITIVITY; // Y je v Bevy obráceně
                
                // Omezení pozice kamery (výška a hranice mapy)
                clamp_camera_position(&mut transform);
            }
            
            // Aktualizace poslední pozice
            drag_state.last_cursor_pos = Some(current_cursor_pos);
        }
    }
}

// Listener: Konec tažení myší
pub fn camera_drag_end(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut drag_state: ResMut<CameraDragState>,
) {
    for event in mouse_button_events.iter() {
        // Konec tažení při uvolnění levého tlačítka myši
        if event.button == MouseButton::Left && event.state == ButtonState::Released {
            drag_state.is_dragging = false;
            drag_state.last_cursor_pos = None;
        }
    }
}

