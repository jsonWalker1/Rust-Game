use bevy::prelude::*;
use super::grid::{GridData, GridCell};
use super::config::{GRID_CELL_SIZE, ROAD_HEIGHT, ROAD_COLOR};

// Marks a road
#[derive(Component)]
pub struct Road {
    pub id: u32,
    pub grid_x: i32,
    pub grid_z: i32,
}

// Creates a road at a grid position
pub fn spawn_road_at_grid(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    grid_data: &mut ResMut<GridData>,
    road_id: u32,
    grid_x: i32,
    grid_z: i32,
) {
    let world_pos = GridData::grid_to_world(grid_x, grid_z);
    // The road lies slightly above the terrain
    let road_pos = Vec3::new(world_pos.x, ROAD_HEIGHT / 2.0, world_pos.z);
    
    // Flat block that covers the whole grid cell
    let road_mesh = meshes.add(Mesh::from(shape::Box::new(
        GRID_CELL_SIZE * 0.95,  // Slightly smaller than the cell
        ROAD_HEIGHT,
        GRID_CELL_SIZE * 0.95,
    )));
    
    // Road material
    let road_material = materials.add(ROAD_COLOR.into());
    
    // Create the road
    let entity = commands.spawn((
        PbrBundle {
            mesh: road_mesh,
            material: road_material,
            transform: Transform::from_translation(road_pos),
            ..default()
        },
        Road {
            id: road_id,
            grid_x,
            grid_z,
        },
        GridCell {
            x: grid_x,
            z: grid_z,
        },
    )).id();
    
    // Store the entity in the grid data
    if GridData::is_valid(grid_x, grid_z) {
        grid_data.cells[grid_z as usize][grid_x as usize] = Some(entity);
    }
    
    println!("🛣️ Road created: ID={}, Grid=({}, {})", road_id, grid_x, grid_z);
}

