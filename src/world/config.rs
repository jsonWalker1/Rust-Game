// Konfigurace světa
use bevy::prelude::*;

// Velikost mapy
pub const MAP_SIZE: f32 = 30.0;  // Velikost mapy v jednotkách

// Grid konfigurace
pub const GRID_CELL_SIZE: f32 = 1.0;  // Velikost jedné buňky gridu
pub const GRID_SIZE: usize = 30;     // Počet buněk na jedné straně (15x15 grid)

// Building placeholdery
pub const BUILDING_HEIGHT: f32 = 2.0;
pub const BUILDING_WIDTH: f32 = 0.8;
pub const BUILDING_DEPTH: f32 = 0.8;

// Barvy
pub const FLOOR_COLOR: Color = Color::rgb(0.0, 0.4, 0.0);  // Tmavě zelená
pub const GRID_LINE_COLOR: Color = Color::rgb(0.3, 0.3, 0.3);  // Šedá
pub const BUILDING_COLOR: Color = Color::rgb(0.6, 0.4, 0.2);  // Hnědá (dřevo/cihla)
pub const ROAD_COLOR: Color = Color::rgb(0.4, 0.4, 0.4);  // Šedá pro cesty

// Cesty
pub const ROAD_HEIGHT: f32 = 0.05;  // Velmi nízká výška pro cestu

// Osvětlení
pub const LIGHT_INTENSITY: f32 = 2000.0;
pub const LIGHT_POSITION: (f32, f32, f32) = (0.0, 5.0, 0.0);

