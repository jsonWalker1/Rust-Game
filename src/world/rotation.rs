use bevy::prelude::*;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonState;
use super::building_types::SelectedBuildingType;
use crate::camera::CameraDragState;
use crate::camera::CameraRotateState;

// Systém pro rotaci modelu pomocí pravého tlačítka myši
pub fn handle_building_rotation(
    mut mouse_button_events: EventReader<MouseButtonInput>,
    mut selected_type: ResMut<SelectedBuildingType>,
    drag_state: Res<CameraDragState>,
    rotate_state: Res<CameraRotateState>,
) {
    // Ignoruj kliknutí, pokud se právě rotuje nebo táhne kamera
    if drag_state.is_dragging || rotate_state.is_rotating {
        return;
    }
    
    for event in mouse_button_events.read() {
        // Rotace o 90 stupňů při kliknutí pravým tlačítkem
        if event.button == MouseButton::Right && event.state == ButtonState::Pressed {
            // Přidáme 90 stupňů (π/2 radiánů)
            selected_type.rotation += std::f32::consts::PI / 2.0;
            
            // Normalizace na rozsah 0-2π
            if selected_type.rotation >= 2.0 * std::f32::consts::PI {
                selected_type.rotation -= 2.0 * std::f32::consts::PI;
            }
            
            let degrees = (selected_type.rotation * 180.0 / std::f32::consts::PI) as u32;
            println!("🔄 Rotace modelu: {}°", degrees);
        }
    }
}

