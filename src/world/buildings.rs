use bevy::prelude::*;
use bevy::gltf::Gltf;
use super::grid::{GridData, GridCell};
use super::config::{BUILDING_HEIGHT, BUILDING_WIDTH, BUILDING_DEPTH, GRID_CELL_SIZE};
use super::people::{PersonIdManager, generate_random_name, spawn_person_placeholder};
use super::roads::Road;
use super::assets::BuildingAssetLoader;
use super::model_config::ModelConfigManager;

// Marks a building
#[derive(Component)]
pub struct Building {
    pub id: u32,
    pub name: String,
    pub category: Option<String>,  // Folder name (category)
    pub grid_x: i32,
    pub grid_z: i32,
}

// A building that waits for its model to load
#[derive(Component)]
pub struct PendingBuilding {
    pub building_id: u32,
    pub building_name: String,
    pub building_category: Option<String>,
    pub model_path: String,
    pub grid_x: i32,
    pub grid_z: i32,
    pub building_pos: Vec3,
    pub rotation: f32,  // Model rotation in radians
}

// Creates a building at a grid position
pub fn spawn_building_at_grid(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    material: Handle<StandardMaterial>,
    grid_data: &mut ResMut<GridData>,
    citizen_map: &mut ResMut<super::citizen_memory::CitizenWorldMap>,
    person_id_manager: &mut ResMut<PersonIdManager>,
    road_query: &Query<(&Road, &GridCell), (Without<Building>, Without<super::people::Person>)>,
    asset_loader: &BuildingAssetLoader,
    gltf_assets: &Res<Assets<Gltf>>,
    model_config: &ModelConfigManager,
    building_id: u32,
    building_name: String,
    building_category: Option<String>,  // Folder name (category)
    model_path: Option<String>,
    grid_x: i32,
    grid_z: i32,
    rotation: f32,  // Model rotation in radians
) {
    // Use the settings of this model, or the default
    let config = if let Some(ref path) = model_path {
        model_config.get_config(path)
    } else {
        // Default settings for the placeholder
        super::model_config::ModelConfig::new(0.2, 1, 1.0)
    };
    
    let grid_size = config.get_grid_size() as i32;
    let y_offset = config.y_offset;
    let scale_vector = config.get_scale_vector();
    
    // Models larger than 1x1 are placed in the middle of their area
    // 1x1 models use the middle of one cell
    let building_pos = if grid_size > 1 {
        // For larger models grid_x and grid_z are the top left corner of the area
        // The middle is at grid_x + (grid_size - 1) / 2
        // Example for grid_size=3: if grid_x=5, the middle is 5 + 1 = 6
        // The model then covers cells 5, 6 and 7
        let center_grid_x = grid_x as f32 + (grid_size - 1) as f32 / 2.0;
        let center_grid_z = grid_z as f32 + (grid_size - 1) as f32 / 2.0;
        
        // Middle of the area in world coordinates (middle of a cell)
        let offset = super::config::MAP_SIZE / 2.0;
        let world_x = (center_grid_x * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
        let world_z = (center_grid_z * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
        
        Vec3::new(world_x, y_offset, world_z)
    } else {
        // 1x1 models: the middle of the cell
        let world_pos = GridData::grid_to_world(grid_x, grid_z);
        Vec3::new(world_pos.x, y_offset, world_pos.z)
    };
    
    // Use the GLB model if it is selected and loaded
    let entity = if let Some(path) = model_path {
        println!("🔍 Trying to load the GLB model: {}", path);
        
        // Settings for this model
        let config = model_config.get_config(&path);
        let model_y_offset = config.y_offset;
        let model_scale_vector = config.get_scale_vector();
        // building_pos already holds the right position (middle of the area)
        let model_building_pos = Vec3::new(building_pos.x, model_y_offset, building_pos.z);
        
        if let Some(gltf_handle) = asset_loader.get_gltf_handle(&path) {
            if let Some(gltf) = gltf_assets.get(gltf_handle) {
                if let Some(scene_handle) = gltf.scenes.first() {
                    println!("✅ Using the GLB model: {} (y_offset: {}, grid_size: {}x{}, scale: {:?}, height_scale: {})", 
                             path, model_y_offset, config.grid_size, config.grid_size, model_scale_vector, config.height_scale);
                    // GLB model with its own settings, including the height
                    let model_scale = model_scale_vector;
                    
                    commands.spawn((
                        SceneBundle {
                            scene: scene_handle.clone(),
                            transform: Transform {
                                translation: model_building_pos,
                                rotation: Quat::from_rotation_y(rotation),
                                scale: model_scale,
                                ..default()
                            },
                            ..default()
                        },
                        Building {
                            id: building_id,
                            name: building_name.clone(),
                            category: building_category.clone(),
                            grid_x,
                            grid_z,
                        },
                        GridCell {
                            x: grid_x,
                            z: grid_z,
                        },
                    )).id()
                } else {
                    println!("⚠️ The GLB model has no scenes, creating a pending building");
                    // Create a pending building that waits for the model
                    commands.spawn((
                        PendingBuilding {
                            building_id,
                            building_name: building_name.clone(),
                            building_category: building_category.clone(),
                            model_path: path.clone(),
                            grid_x,
                            grid_z,
                            building_pos: model_building_pos,
                            rotation: rotation,
                        },
                        GridCell {
                            x: grid_x,
                            z: grid_z,
                        },
                    )).id()
                }
            } else {
                println!("⏳ The GLB model is not loaded yet, creating a pending building");
                // Create a pending building that waits for the model
                commands.spawn((
                    PendingBuilding {
                        building_id,
                        building_name: building_name.clone(),
                        building_category: building_category.clone(),
                        model_path: path.clone(),
                        grid_x,
                        grid_z,
                        building_pos: model_building_pos,
                        rotation: rotation,
                    },
                    GridCell {
                        x: grid_x,
                        z: grid_z,
                    },
                )).id()
            }
        } else {
            println!("⚠️ No handle for the GLB model: {}, using a placeholder", path);
            spawn_placeholder_building(commands, meshes, material, building_pos, building_id, building_name.clone(), building_category.clone(), grid_x, grid_z)
        }
    } else {
        println!("⚠️ No model selected (model_path is None), using a placeholder");
        spawn_placeholder_building(commands, meshes, material, building_pos, building_id, building_name.clone(), building_category.clone(), grid_x, grid_z)
    };
    
    // Mark all cells covered by the model in the grid data
    let grid_size = config.get_grid_size() as i32;
    for dz in 0..grid_size {
        for dx in 0..grid_size {
            let cell_x = grid_x + dx;
            let cell_z = grid_z + dz;
            if GridData::is_valid(cell_x, cell_z) {
                grid_data.cells[cell_z as usize][cell_x as usize] = Some(entity);
            }
        }
    }
    
    // Mark the same cells as occupied in the citizens' map
    citizen_map.mark_area_occupied(grid_x, grid_z, grid_size, building_id);
    
    // Two people live in each building, a man and a woman
    // Man
    let person_id_male = person_id_manager.get_next_id();
    let (first_name_male, last_name_male) = generate_random_name(super::people::Gender::Male);
    
    spawn_person_placeholder(
        commands,
        meshes,
        materials,
        grid_data,
        road_query,
        asset_loader,
        gltf_assets,
        grid_x,
        grid_z,
        person_id_male,
        first_name_male,
        last_name_male,
        building_id,
        building_pos,
        building_category.clone(),
        super::people::Gender::Male,
        -0.4,  // Offset to the left
    );
    
    // Woman
    let person_id_female = person_id_manager.get_next_id();
    let (first_name_female, last_name_female) = generate_random_name(super::people::Gender::Female);
    
    spawn_person_placeholder(
        commands,
        meshes,
        materials,
        grid_data,
        road_query,
        asset_loader,
        gltf_assets,
        grid_x,
        grid_z,
        person_id_female,
        first_name_female,
        last_name_female,
        building_id,
        building_pos,
        building_category.clone(),
        super::people::Gender::Female,
        0.4,  // Offset to the right
    );
    
    let category_str = building_category.as_ref().map(|c| c.as_str()).unwrap_or("Unknown");
    println!("✅ Building created: ID={}, Name='{}', Category='{}', Grid=({}, {})", 
             building_id, building_name, category_str, grid_x, grid_z);
}

// Creates a placeholder building
fn spawn_placeholder_building(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    material: Handle<StandardMaterial>,
    building_pos: Vec3,
    building_id: u32,
    building_name: String,
    building_category: Option<String>,
    grid_x: i32,
    grid_z: i32,
) -> Entity {
    let building_mesh = meshes.add(Mesh::from(shape::Box::new(
        BUILDING_WIDTH,
        BUILDING_HEIGHT,
        BUILDING_DEPTH,
    )));
    
    // Placeholders need an offset too, so they do not sink into the ground
    let placeholder_pos = Vec3::new(building_pos.x, building_pos.y + BUILDING_HEIGHT / 2.0, building_pos.z);
    
    commands.spawn((
        PbrBundle {
            mesh: building_mesh,
            material,
            transform: Transform {
                translation: placeholder_pos,
                rotation: Quat::from_rotation_y(0.0), // Placeholders are not rotated
                ..default()
            },
            ..default()
        },
        Building {
            id: building_id,
            name: building_name,
            category: building_category,
            grid_x,
            grid_z,
        },
        GridCell {
            x: grid_x,
            z: grid_z,
        },
    )).id()
}

// Returns the building at a grid position
pub fn get_building_at_grid(
    grid_data: &GridData,
    grid_x: i32,
    grid_z: i32,
) -> Option<Entity> {
    if !GridData::is_valid(grid_x, grid_z) {
        return None;
    }
    grid_data.cells[grid_z as usize][grid_x as usize]
}

// Is the cell free?
pub fn is_cell_empty(
    grid_data: &GridData,
    grid_x: i32,
    grid_z: i32,
) -> bool {
    if !GridData::is_valid(grid_x, grid_z) {
        return false;
    }
    grid_data.cells[grid_z as usize][grid_x as usize].is_none()
}

// Creates buildings once their models are loaded
pub fn spawn_pending_buildings(
    mut commands: Commands,
    mut pending_query: Query<(Entity, &PendingBuilding), Without<Building>>,
    asset_loader: Res<BuildingAssetLoader>,
    gltf_assets: Res<Assets<Gltf>>,
    mut grid_data: ResMut<GridData>,
    mut citizen_map: ResMut<super::citizen_memory::CitizenWorldMap>,
    model_config: Res<ModelConfigManager>,
) {
    for (entity, pending) in pending_query.iter() {
        if let Some(gltf_handle) = asset_loader.get_gltf_handle(&pending.model_path) {
            if let Some(gltf) = gltf_assets.get(gltf_handle) {
                if let Some(scene_handle) = gltf.scenes.first() {
                    // Settings for this model
                    let config = model_config.get_config(&pending.model_path);
                    let scale_vector = config.get_scale_vector();
                    
                    println!("✅ Model loaded, creating the building: {} (y_offset: {}, grid_size: {}x{}, scale: {:?}, height_scale: {})", 
                             pending.model_path, config.y_offset, config.grid_size, config.grid_size, scale_vector, config.height_scale);
                    
                    // Create the real building with its own settings, including the height
                    let model_scale = scale_vector;
                    
                    // The position of a pending building has to be calculated again
                    let grid_size = config.get_grid_size() as i32;
                    let building_pos = if grid_size > 1 {
                        // For larger models grid_x and grid_z are the top left corner of the area
                        // The middle is at grid_x + (grid_size - 1) / 2
                        let center_grid_x = pending.grid_x as f32 + (grid_size - 1) as f32 / 2.0;
                        let center_grid_z = pending.grid_z as f32 + (grid_size - 1) as f32 / 2.0;
                        
                        // Middle of the area in world coordinates (middle of a cell)
                        let offset = super::config::MAP_SIZE / 2.0;
                        let world_x = (center_grid_x * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
                        let world_z = (center_grid_z * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
                        
                        Vec3::new(world_x, config.y_offset, world_z)
                    } else {
                        // 1x1 models: the middle of the cell
                        let world_pos = GridData::grid_to_world(pending.grid_x, pending.grid_z);
                        Vec3::new(world_pos.x, config.y_offset, world_pos.z)
                    };
                    
                    let building_entity = commands.spawn((
                        SceneBundle {
                            scene: scene_handle.clone(),
                            transform: Transform {
                                translation: building_pos,
                                rotation: Quat::from_rotation_y(pending.rotation),
                                scale: model_scale,
                                ..default()
                            },
                            ..default()
                        },
                        Building {
                            id: pending.building_id,
                            name: pending.building_name.clone(),
                            category: pending.building_category.clone(),
                            grid_x: pending.grid_x,
                            grid_z: pending.grid_z,
                        },
                        GridCell {
                            x: pending.grid_x,
                            z: pending.grid_z,
                        },
                    )).id();
                    
                    // Mark all cells covered by the model in the grid data
                    let grid_size = config.get_grid_size() as i32;
                    for dz in 0..grid_size {
                        for dx in 0..grid_size {
                            let cell_x = pending.grid_x + dx;
                            let cell_z = pending.grid_z + dz;
                            if GridData::is_valid(cell_x, cell_z) {
                                grid_data.cells[cell_z as usize][cell_x as usize] = Some(building_entity);
                            }
                        }
                    }
                    
                    // Mark the same cells as occupied in the citizens' map
                    citizen_map.mark_area_occupied(pending.grid_x, pending.grid_z, grid_size, pending.building_id);
                    
                    // Remove the pending building
                    commands.entity(entity).despawn();
                }
            }
        }
    }
}

