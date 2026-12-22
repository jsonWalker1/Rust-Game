// World settings
use bevy::prelude::*;

// Map size
pub const MAP_SIZE: f32 = 30.0;  // Map size in units

// Grid settings
pub const GRID_CELL_SIZE: f32 = 1.0;  // Size of one grid cell
pub const GRID_SIZE: usize = 30;     // Number of cells on one side (30x30 grid)

// Building placeholders
pub const BUILDING_HEIGHT: f32 = 2.0;
pub const BUILDING_WIDTH: f32 = 0.8;
pub const BUILDING_DEPTH: f32 = 0.8;

// Colours
pub const FLOOR_COLOR: Color = Color::rgb(0.0, 0.4, 0.0);  // Dark green
pub const GRID_LINE_COLOR: Color = Color::rgb(0.3, 0.3, 0.3);  // Grey
pub const BUILDING_COLOR: Color = Color::rgb(0.6, 0.4, 0.2);  // Brown (wood or brick)
pub const ROAD_COLOR: Color = Color::rgb(0.4, 0.4, 0.4);  // Grey for roads

// Roads
pub const ROAD_HEIGHT: f32 = 0.05;  // Roads are almost flat

// Lighting
pub const LIGHT_INTENSITY: f32 = 2000.0;
pub const LIGHT_POSITION: (f32, f32, f32) = (0.0, 5.0, 0.0);

