use bevy::prelude::*;
use super::grid::{GridData, GridCell};
use super::config::{GRID_CELL_SIZE, ROAD_HEIGHT, ROAD_COLOR};

// Komponenta pro označení cesty
#[derive(Component)]
pub struct Road {
    pub id: u32,
    pub grid_x: i32,
    pub grid_z: i32,
}

// Veřejná funkce pro vytvoření cesty na grid pozici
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
    // Cesta je na zemi, mírně nad terénem
    let road_pos = Vec3::new(world_pos.x, ROAD_HEIGHT / 2.0, world_pos.z);
    
    // Vytvoření mesh pro cestu (plochá kostka pokrývající celou grid buňku)
    let road_mesh = meshes.add(Mesh::from(shape::Box::new(
        GRID_CELL_SIZE * 0.95,  // Mírně menší, aby nebyly vidět mezery
        ROAD_HEIGHT,
        GRID_CELL_SIZE * 0.95,
    )));
    
    // Material pro cestu
    let road_material = materials.add(ROAD_COLOR.into());
    
    // Spawn cesty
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
    
    // Uložení entity do grid dat
    if GridData::is_valid(grid_x, grid_z) {
        grid_data.cells[grid_z as usize][grid_x as usize] = Some(entity);
    }
    
    println!("🛣️ Cesta spawnuta: ID={}, Grid=({}, {})", road_id, grid_x, grid_z);
}

