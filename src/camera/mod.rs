use bevy::prelude::*;

// Moduly
mod config;
mod resources;
mod bounds;
mod movement;
mod drag;
mod rotation;
mod zoom;

// Re-exporty pro snadný přístup (pouze to, co je potřeba externě)
pub use resources::*;
pub use bounds::*;
pub use movement::*;
pub use drag::*;
pub use rotation::*;
pub use zoom::*;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraDragState>()
           .init_resource::<CameraRotateState>()
           .add_systems(Startup, spawn_camera)
           .add_systems(Update, (
               // Controllers - pohyb kamery
               camera_edge_scroll,
               camera_wasd_movement,
               camera_drag,
               camera_rotate,
               camera_zoom,
               
               // Listeners - event handling
               camera_drag_start,
               camera_drag_end,
               camera_rotate_start,
               camera_rotate_end,
               
               // Bounds checking
               camera_bounds_clamp,
           ));
    }
}

fn spawn_camera(mut commands: Commands) {
    let camera = Camera3dBundle {
        transform: Transform::from_xyz(-2.0, 5.5, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()   
    };
    commands.spawn(camera);
}

