use bevy::prelude::*;
use super::bounds::clamp_camera_position;
use super::config::{MOVE_SPEED, EDGE_SCROLL_THRESHOLD};

// Moves the camera when the cursor is at the screen edge
pub fn camera_edge_scroll(
    windows: Query<&Window>,
    mut camera_query: Query<&mut Transform, With<Camera>>,
    time: Res<Time>,
) {
    let window = windows.single();
    
    // Cursor position
    if let Some(cursor_pos) = window.cursor_position() {
        let window_width = window.width();
        let window_height = window.height();
        
        // Direction of movement, relative to the screen
        let mut screen_direction = Vec2::ZERO;
        
        // Left edge
        if cursor_pos.x < EDGE_SCROLL_THRESHOLD {
            screen_direction.x -= 1.0;
        }
        // Right edge
        if cursor_pos.x > window_width - EDGE_SCROLL_THRESHOLD {
            screen_direction.x += 1.0;
        }
        // Top edge
        if cursor_pos.y < EDGE_SCROLL_THRESHOLD {
            screen_direction.y += 1.0; // Y is inverted in Bevy
        }
        // Bottom edge
        if cursor_pos.y > window_height - EDGE_SCROLL_THRESHOLD {
            screen_direction.y -= 1.0;
        }
        
        // At an edge, move relative to where the camera looks
        if screen_direction.length() > 0.0 {
            screen_direction = screen_direction.normalize();
            
            if let Ok(mut transform) = camera_query.get_single_mut() {
                // Local directions of the camera
                let forward = transform.forward();
                let right = transform.right();
                
                // Horizontal movement only (no Y component)
                let mut move_direction = Vec3::ZERO;
                
                // Turn the screen direction into a world direction
                // screen_direction.x = -1 means left on the screen
                // screen_direction.y = 1 means up on the screen
                let right_horizontal = Vec3::new(right.x, 0.0, right.z).normalize();
                let forward_horizontal = Vec3::new(forward.x, 0.0, forward.z).normalize();
                
                // Combine the directions based on the cursor position
                move_direction += right_horizontal * screen_direction.x;
                move_direction += forward_horizontal * screen_direction.y;
                
                // Normalize and apply the speed
                if move_direction.length() > 0.0 {
                    move_direction = move_direction.normalize();
                    let move_amount = move_direction * MOVE_SPEED * time.delta_seconds();
                    
                    // Apply the movement
                    transform.translation += move_amount;
                    
                    // Keep the camera inside the height and map limits
                    clamp_camera_position(&mut transform);
                }
            }
        }
    }
}

// Moves the camera with the WASD keys
pub fn camera_wasd_movement(
    keyboard_input: Res<Input<KeyCode>>,
    mut camera_query: Query<&mut Transform, With<Camera>>,
    time: Res<Time>,
) {
    // Is any key pressed?
    let mut is_moving = false;
    
    if let Ok(mut transform) = camera_query.get_single_mut() {
        // Local directions of the camera
        let forward = transform.forward();
        let right = transform.right();
        
        // Horizontal movement only (no Y component)
        let mut move_direction = Vec3::ZERO;
        
        if keyboard_input.pressed(KeyCode::W) {
            // Forward: where the camera looks
            let forward_horizontal = Vec3::new(forward.x, 0.0, forward.z).normalize();
            move_direction += forward_horizontal;
            is_moving = true;
        }
        if keyboard_input.pressed(KeyCode::S) {
            // Back: the opposite direction
            let forward_horizontal = Vec3::new(forward.x, 0.0, forward.z).normalize();
            move_direction -= forward_horizontal;
            is_moving = true;
        }
        if keyboard_input.pressed(KeyCode::A) {
            // Left, relative to the camera
            let right_horizontal = Vec3::new(right.x, 0.0, right.z).normalize();
            move_direction -= right_horizontal;
            is_moving = true;
        }
        if keyboard_input.pressed(KeyCode::D) {
            // Right, relative to the camera
            let right_horizontal = Vec3::new(right.x, 0.0, right.z).normalize();
            move_direction += right_horizontal;
            is_moving = true;
        }
        
        // Move if any key is pressed
        if is_moving && move_direction.length() > 0.0 {
            move_direction = move_direction.normalize();
            let move_amount = move_direction * MOVE_SPEED * time.delta_seconds();
            
            // Apply the movement
            transform.translation += move_amount;
            
            // Keep the camera inside the height and map limits
            clamp_camera_position(&mut transform);
        }
    }
}

