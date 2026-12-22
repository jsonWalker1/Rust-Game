use bevy::prelude::*;
use super::config::{MAP_SIZE, GRID_CELL_SIZE, GRID_SIZE, GRID_LINE_COLOR};

// Marks a grid cell
#[derive(Component)]
pub struct GridCell {
    pub x: i32,
    pub z: i32,
}

// Grid data
#[derive(Resource)]
pub struct GridData {
    pub cells: Vec<Vec<Option<Entity>>>,  // Entity in each cell (None = empty)
}

impl Default for GridData {
    fn default() -> Self {
        Self::new()
    }
}

impl GridData {
    pub fn new() -> Self {
        Self {
            cells: vec![vec![None; GRID_SIZE]; GRID_SIZE],
        }
    }
    
    // World coordinates -> grid coordinates
    pub fn world_to_grid(world_pos: Vec3) -> (i32, i32) {
        let offset = MAP_SIZE / 2.0;
        let grid_x = ((world_pos.x + offset) / GRID_CELL_SIZE) as i32;
        let grid_z = ((world_pos.z + offset) / GRID_CELL_SIZE) as i32;
        (grid_x, grid_z)
    }
    
    // Grid coordinates -> world coordinates
    pub fn grid_to_world(grid_x: i32, grid_z: i32) -> Vec3 {
        let offset = MAP_SIZE / 2.0;
        let world_x = (grid_x as f32 * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
        let world_z = (grid_z as f32 * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
        Vec3::new(world_x, 0.0, world_z)
    }
    
    // Are the grid coordinates valid?
    pub fn is_valid(grid_x: i32, grid_z: i32) -> bool {
        grid_x >= 0 && grid_x < GRID_SIZE as i32 && grid_z >= 0 && grid_z < GRID_SIZE as i32
    }
}

// Draws the grid (optional, for debugging)
pub fn spawn_grid_visualization(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Grid lines
    let line_material = materials.add(GRID_LINE_COLOR.into());
    
    // Vertical lines (along the Z axis)
    for i in 0..=GRID_SIZE {
        let x = (i as f32 * GRID_CELL_SIZE) - (MAP_SIZE / 2.0);
        let line_mesh = meshes.add(Mesh::from(shape::Box::new(0.02, 0.01, MAP_SIZE)));
        commands.spawn(PbrBundle {
            mesh: line_mesh,
            material: line_material.clone(),
            transform: Transform::from_xyz(x, 0.01, 0.0),
            ..default()
        });
    }
    
    // Horizontal lines (along the X axis)
    for i in 0..=GRID_SIZE {
        let z = (i as f32 * GRID_CELL_SIZE) - (MAP_SIZE / 2.0);
        let line_mesh = meshes.add(Mesh::from(shape::Box::new(MAP_SIZE, 0.01, 0.02)));
        commands.spawn(PbrBundle {
            mesh: line_mesh,
            material: line_material.clone(),
            transform: Transform::from_xyz(0.0, 0.01, z),
            ..default()
        });
    }
}

// Prepares the grid data
pub fn init_grid(mut commands: Commands) {
    commands.insert_resource(GridData::new());
}

