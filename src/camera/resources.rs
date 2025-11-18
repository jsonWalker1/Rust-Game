use bevy::prelude::*;

// Resource pro uložení stavu tažení myší
#[derive(Resource, Default)]
pub struct CameraDragState {
    pub is_dragging: bool,
    pub last_cursor_pos: Option<Vec2>,
}

// Resource pro uložení stavu rotace kamery
#[derive(Resource, Default)]
pub struct CameraRotateState {
    pub is_rotating: bool,
    pub last_cursor_pos: Option<Vec2>,
}

