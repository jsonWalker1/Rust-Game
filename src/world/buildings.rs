use bevy::prelude::*;
use bevy::gltf::Gltf;
use super::grid::{GridData, GridCell};
use super::config::{BUILDING_HEIGHT, BUILDING_WIDTH, BUILDING_DEPTH, GRID_CELL_SIZE};
use super::people::{PersonIdManager, generate_random_name, spawn_person_placeholder};
use super::roads::Road;
use super::assets::BuildingAssetLoader;
use super::model_config::ModelConfigManager;

// Komponenta pro označení budovy
#[derive(Component)]
pub struct Building {
    pub id: u32,
    pub name: String,
    pub category: Option<String>,  // Název složky (kategorie)
    pub grid_x: i32,
    pub grid_z: i32,
}

// Komponenta pro budovy, které čekají na načtení modelu
#[derive(Component)]
pub struct PendingBuilding {
    pub building_id: u32,
    pub building_name: String,
    pub building_category: Option<String>,
    pub model_path: String,
    pub grid_x: i32,
    pub grid_z: i32,
    pub building_pos: Vec3,
    pub rotation: f32,  // Rotace modelu v radiánech
}

// Veřejná funkce pro vytvoření budovy na grid pozici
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
    building_category: Option<String>,  // Název složky (kategorie)
    model_path: Option<String>,
    grid_x: i32,
    grid_z: i32,
    rotation: f32,  // Rotace modelu v radiánech
) {
    // Získej konfiguraci pro model (pokud existuje) nebo použij výchozí
    let config = if let Some(ref path) = model_path {
        model_config.get_config(path)
    } else {
        // Výchozí konfigurace pro placeholder
        super::model_config::ModelConfig::new(0.2, 1, 1.0)
    };
    
    let grid_size = config.get_grid_size() as i32;
    let y_offset = config.y_offset;
    let scale_vector = config.get_scale_vector();
    
    // Pro modely větší než 1x1, umístíme je na střed oblasti
    // Pro modely 1x1 použijeme normální pozici (střed jedné buňky)
    let building_pos = if grid_size > 1 {
        // Pro větší modely: grid_x a grid_z jsou levý horní roh oblasti
        // Střed oblasti je na pozici: grid_x + (grid_size - 1) / 2
        // Např. pro grid_size=3: pokud grid_x=5, střed je na 5 + 1 = 6
        // To znamená, že model zabere buňky 5, 6, 7 (3 buňky)
        let center_grid_x = grid_x as f32 + (grid_size - 1) as f32 / 2.0;
        let center_grid_z = grid_z as f32 + (grid_size - 1) as f32 / 2.0;
        
        // Převod středu oblasti na světové souřadnice (střed buňky)
        let offset = super::config::MAP_SIZE / 2.0;
        let world_x = (center_grid_x * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
        let world_z = (center_grid_z * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
        
        Vec3::new(world_x, y_offset, world_z)
    } else {
        // Pro 1x1 modely: použijeme normální pozici (střed buňky)
        let world_pos = GridData::grid_to_world(grid_x, grid_z);
        Vec3::new(world_pos.x, y_offset, world_pos.z)
    };
    
    // Zkus použít GLB model, pokud je vybrán a načten
    let entity = if let Some(path) = model_path {
        println!("🔍 Pokus o načtení GLB modelu: {}", path);
        
        // Získej konfiguraci pro tento model
        let config = model_config.get_config(&path);
        let model_y_offset = config.y_offset;
        let model_scale_vector = config.get_scale_vector();
        // Použij building_pos, který už má správnou pozici (střed oblasti)
        let model_building_pos = Vec3::new(building_pos.x, model_y_offset, building_pos.z);
        
        if let Some(gltf_handle) = asset_loader.get_gltf_handle(&path) {
            if let Some(gltf) = gltf_assets.get(gltf_handle) {
                if let Some(scene_handle) = gltf.scenes.first() {
                    println!("✅ Použití GLB modelu: {} (y_offset: {}, grid_size: {}x{}, scale: {:?}, height_scale: {})", 
                             path, model_y_offset, config.grid_size, config.grid_size, model_scale_vector, config.height_scale);
                    // Použij GLB model s individuální konfigurací (včetně individuální výšky)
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
                    println!("⚠️ GLB model nemá scény, vytváříme pending building");
                    // Vytvoř pending building, které čeká na načtení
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
                println!("⏳ GLB model ještě není načten, vytváříme pending building");
                // Vytvoř pending building, které čeká na načtení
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
            println!("⚠️ Handle pro GLB model neexistuje: {}, použijeme placeholder", path);
            spawn_placeholder_building(commands, meshes, material, building_pos, building_id, building_name.clone(), building_category.clone(), grid_x, grid_z)
        }
    } else {
        println!("⚠️ Není vybrán model (model_path je None), použijeme placeholder");
        spawn_placeholder_building(commands, meshes, material, building_pos, building_id, building_name.clone(), building_category.clone(), grid_x, grid_z)
    };
    
    // Uložení entity do grid dat - označíme všechny buňky, které model zabírá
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
    
    // Aktualizace globální mapy občanů - označíme všechny buňky jako obsazené touto budovou
    citizen_map.mark_area_occupied(grid_x, grid_z, grid_size, building_id);
    
    // Spawn dvou lidí pro tuto budovu (muž a žena)
    // Muž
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
        -0.4,  // Offset doleva
    );
    
    // Žena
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
        0.4,  // Offset doprava
    );
    
    let category_str = building_category.as_ref().map(|c| c.as_str()).unwrap_or("Neznámá");
    println!("✅ Budova spawnuta: ID={}, Název='{}', Kategorie='{}', Grid=({}, {})", 
             building_id, building_name, category_str, grid_x, grid_z);
}

// Pomocná funkce pro spawn placeholder budovy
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
    
    // Placeholder budovy také potřebují offset, aby nebyly zapuštěné
    let placeholder_pos = Vec3::new(building_pos.x, building_pos.y + BUILDING_HEIGHT / 2.0, building_pos.z);
    
    commands.spawn((
        PbrBundle {
            mesh: building_mesh,
            material,
            transform: Transform {
                translation: placeholder_pos,
                rotation: Quat::from_rotation_y(0.0), // Placeholder nemá rotaci (nebo můžeme přidat parametr)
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

// Systém pro získání budovy na grid pozici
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

// Systém pro kontrolu, zda je buňka volná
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

// Systém pro spawnování budov, když se jejich modely načtou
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
                    // Získej konfiguraci pro tento model
                    let config = model_config.get_config(&pending.model_path);
                    let scale_vector = config.get_scale_vector();
                    
                    println!("✅ Model načten, spawnuji budovu: {} (y_offset: {}, grid_size: {}x{}, scale: {:?}, height_scale: {})", 
                             pending.model_path, config.y_offset, config.grid_size, config.grid_size, scale_vector, config.height_scale);
                    
                    // Spawn skutečné budovy s individuální konfigurací (včetně individuální výšky)
                    let model_scale = scale_vector;
                    
                    // Pro pending buildings musíme přepočítat pozici
                    let grid_size = config.get_grid_size() as i32;
                    let building_pos = if grid_size > 1 {
                        // Pro větší modely: grid_x a grid_z jsou levý horní roh oblasti
                        // Střed oblasti je na pozici: grid_x + (grid_size - 1) / 2
                        let center_grid_x = pending.grid_x as f32 + (grid_size - 1) as f32 / 2.0;
                        let center_grid_z = pending.grid_z as f32 + (grid_size - 1) as f32 / 2.0;
                        
                        // Převod středu oblasti na světové souřadnice (střed buňky)
                        let offset = super::config::MAP_SIZE / 2.0;
                        let world_x = (center_grid_x * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
                        let world_z = (center_grid_z * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
                        
                        Vec3::new(world_x, config.y_offset, world_z)
                    } else {
                        // Pro 1x1 modely: použijeme normální pozici (střed buňky)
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
                    
                    // Aktualizuj grid data - označíme všechny buňky, které model zabírá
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
                    
                    // Aktualizace globální mapy občanů - označíme všechny buňky jako obsazené touto budovou
                    citizen_map.mark_area_occupied(pending.grid_x, pending.grid_z, grid_size, pending.building_id);
                    
                    // Odstraň pending building
                    commands.entity(entity).despawn();
                }
            }
        }
    }
}

