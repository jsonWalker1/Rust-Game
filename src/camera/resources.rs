use bevy::prelude::*;

// State of the mouse drag
#[derive(Resource, Default)]
pub struct CameraDragState {
    pub is_dragging: bool,
    pub last_cursor_pos: Option<Vec2>,
}

// State of the camera rotation
#[derive(Resource, Default)]
pub struct CameraRotateState {
    pub is_rotating: bool,
    pub last_cursor_pos: Option<Vec2>,
}

