use bevy::prelude::*;
use super::bounds::clamp_camera_position;
use super::config::{MOVE_SPEED, EDGE_SCROLL_THRESHOLD};

// Systém pro pohyb kamery pomocí okrajů obrazovky
pub fn camera_edge_scroll(
    windows: Query<&Window>,
    mut camera_query: Query<&mut Transform, With<Camera>>,
    time: Res<Time>,
) {
    let window = windows.single();
    
    // Získání pozice kurzoru
    if let Some(cursor_pos) = window.cursor_position() {
        let window_width = window.width();
        let window_height = window.height();
        
        // Vypočítání směru pohybu na základě pozice kurzoru (relativně k obrazovce)
        let mut screen_direction = Vec2::ZERO;
        
        // Levý okraj
        if cursor_pos.x < EDGE_SCROLL_THRESHOLD {
            screen_direction.x -= 1.0;
        }
        // Pravý okraj
        if cursor_pos.x > window_width - EDGE_SCROLL_THRESHOLD {
            screen_direction.x += 1.0;
        }
        // Horní okraj
        if cursor_pos.y < EDGE_SCROLL_THRESHOLD {
            screen_direction.y += 1.0; // Y je v Bevy obráceně
        }
        // Dolní okraj
        if cursor_pos.y > window_height - EDGE_SCROLL_THRESHOLD {
            screen_direction.y -= 1.0;
        }
        
        // Pokud je kurzor u okraje, aplikuj pohyb ve směru, kam se kamera dívá
        if screen_direction.length() > 0.0 {
            screen_direction = screen_direction.normalize();
            
            if let Ok(mut transform) = camera_query.get_single_mut() {
                // Získání lokálních směrů kamery
                let forward = transform.forward();
                let right = transform.right();
                
                // Vypočítání pohybu v horizontální rovině (bez Y komponenty)
                let mut move_direction = Vec3::ZERO;
                
                // Převod směru z obrazovky na směr ve světě kamery
                // screen_direction.x = -1 znamená pohyb doleva (relativně k obrazovce)
                // screen_direction.y = 1 znamená pohyb nahoru (relativně k obrazovce)
                let right_horizontal = Vec3::new(right.x, 0.0, right.z).normalize();
                let forward_horizontal = Vec3::new(forward.x, 0.0, forward.z).normalize();
                
                // Kombinace směrů podle pozice kurzoru
                move_direction += right_horizontal * screen_direction.x;
                move_direction += forward_horizontal * screen_direction.y;
                
                // Normalizace a aplikace rychlosti
                if move_direction.length() > 0.0 {
                    move_direction = move_direction.normalize();
                    let move_amount = move_direction * MOVE_SPEED * time.delta_seconds();
                    
                    // Aplikace pohybu
                    transform.translation += move_amount;
                    
                    // Omezení pozice kamery (výška a hranice mapy)
                    clamp_camera_position(&mut transform);
                }
            }
        }
    }
}

// Systém pro pohyb kamery pomocí kláves WSAD
pub fn camera_wasd_movement(
    keyboard_input: Res<Input<KeyCode>>,
    mut camera_query: Query<&mut Transform, With<Camera>>,
    time: Res<Time>,
) {
    // Kontrola, zda je stisknutá nějaká klávesa
    let mut is_moving = false;
    
    if let Ok(mut transform) = camera_query.get_single_mut() {
        // Získání lokálních směrů kamery
        let forward = transform.forward();
        let right = transform.right();
        
        // Vypočítání pohybu v horizontální rovině (bez Y komponenty)
        let mut move_direction = Vec3::ZERO;
        
        if keyboard_input.pressed(KeyCode::W) {
            // Dopředu - ve směru, kam se kamera dívá
            let forward_horizontal = Vec3::new(forward.x, 0.0, forward.z).normalize();
            move_direction += forward_horizontal;
            is_moving = true;
        }
        if keyboard_input.pressed(KeyCode::S) {
            // Dozadu - opačný směr, kam se kamera dívá
            let forward_horizontal = Vec3::new(forward.x, 0.0, forward.z).normalize();
            move_direction -= forward_horizontal;
            is_moving = true;
        }
        if keyboard_input.pressed(KeyCode::A) {
            // Doleva - relativně k pohledu kamery
            let right_horizontal = Vec3::new(right.x, 0.0, right.z).normalize();
            move_direction -= right_horizontal;
            is_moving = true;
        }
        if keyboard_input.pressed(KeyCode::D) {
            // Doprava - relativně k pohledu kamery
            let right_horizontal = Vec3::new(right.x, 0.0, right.z).normalize();
            move_direction += right_horizontal;
            is_moving = true;
        }
        
        // Pokud je stisknutá nějaká klávesa, aplikuj pohyb
        if is_moving && move_direction.length() > 0.0 {
            move_direction = move_direction.normalize();
            let move_amount = move_direction * MOVE_SPEED * time.delta_seconds();
            
            // Aplikace pohybu
            transform.translation += move_amount;
            
            // Omezení pozice kamery (výška a hranice mapy)
            clamp_camera_position(&mut transform);
        }
    }
}

