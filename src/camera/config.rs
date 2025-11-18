// Konfigurační konstanty pro kameru

pub const MIN_HEIGHT: f32 = 1.0;      // Minimální výška kamery (zoom in limit)
pub const MAX_HEIGHT: f32 = 50.0;     // Maximální výška kamery (zoom out limit) - zvětšeno pro lepší přehled

// Hranice kamery - umožňují jít za mapu pro lepší přehled
// MAP_SIZE = 30.0, takže mapa je od -15.0 do 15.0
// Přidáváme offset 15.0 jednotek za každou stranu, aby kamera mohla zajet za mapu
pub const CAMERA_BOUNDS_OFFSET: f32 = 15.0;  // Offset za hranice mapy
pub const MAP_MIN_X: f32 = -15.0 - CAMERA_BOUNDS_OFFSET;  // Minimální X pozice (levý okraj + offset)
pub const MAP_MAX_X: f32 = 15.0 + CAMERA_BOUNDS_OFFSET;   // Maximální X pozice (pravý okraj + offset)
pub const MAP_MIN_Z: f32 = -15.0 - CAMERA_BOUNDS_OFFSET;  // Minimální Z pozice (zadní okraj + offset)
pub const MAP_MAX_Z: f32 = 15.0 + CAMERA_BOUNDS_OFFSET;   // Maximální Z pozice (přední okraj + offset)

// Rychlosti pohybu
pub const MOVE_SPEED: f32 = 5.0;
pub const EDGE_SCROLL_THRESHOLD: f32 = 50.0;
pub const DRAG_SENSITIVITY: f32 = 0.01;
pub const ROTATION_SENSITIVITY: f32 = 0.005;
pub const ZOOM_SPEED: f32 = 2.0;

