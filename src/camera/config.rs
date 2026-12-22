// Camera settings

pub const MIN_HEIGHT: f32 = 1.0;      // Lowest camera height (zoom in limit)
pub const MAX_HEIGHT: f32 = 50.0;     // Highest camera height (zoom out limit)

// The camera can go past the map edge for a better view
// MAP_SIZE = 30.0, so the map goes from -15.0 to 15.0
// An offset of 15.0 units is added on every side
pub const CAMERA_BOUNDS_OFFSET: f32 = 15.0;  // Distance past the map edge
pub const MAP_MIN_X: f32 = -15.0 - CAMERA_BOUNDS_OFFSET;  // Left edge + offset
pub const MAP_MAX_X: f32 = 15.0 + CAMERA_BOUNDS_OFFSET;   // Right edge + offset
pub const MAP_MIN_Z: f32 = -15.0 - CAMERA_BOUNDS_OFFSET;  // Back edge + offset
pub const MAP_MAX_Z: f32 = 15.0 + CAMERA_BOUNDS_OFFSET;   // Front edge + offset

// Movement speed
pub const MOVE_SPEED: f32 = 5.0;
pub const EDGE_SCROLL_THRESHOLD: f32 = 50.0;
pub const DRAG_SENSITIVITY: f32 = 0.01;
pub const ROTATION_SENSITIVITY: f32 = 0.005;
pub const ZOOM_SPEED: f32 = 2.0;

