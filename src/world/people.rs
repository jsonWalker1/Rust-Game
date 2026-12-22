use bevy::prelude::*;
use bevy::gltf::Gltf;
use rand::Rng;
use super::config::{MAP_SIZE, BUILDING_WIDTH, BUILDING_DEPTH};
use super::grid::{GridData, GridCell};
use super::buildings::Building;
use super::roads::Road;
use super::assets::BuildingAssetLoader;

// Gender
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub enum Gender {
    Male,
    Female,
}

// Marks a person
#[derive(Component)]
pub struct Person {
    pub id: u32,
    pub first_name: String,
    pub last_name: String,
    pub building_id: u32,  // ID of the building where the person lives
    pub gender: Gender,
}

// Movement of a person
#[derive(Component)]
pub struct PersonMovement {
    pub target_pos: Vec3,  // Where the person is going
    pub speed: f32,        // Walking speed
    pub change_target_timer: f32,  // Time until the next target
}

// A person that waits for the model to load
#[derive(Component)]
pub struct PendingPerson {
    pub person_id: u32,
    pub first_name: String,
    pub last_name: String,
    pub building_id: u32,
    pub gender: Gender,
    pub model_path: String,
    pub person_pos: Vec3,
    pub target_pos: Vec3,
    pub speed: f32,
    pub change_target_timer: f32,
}

impl Default for PersonMovement {
    fn default() -> Self {
        Self {
            target_pos: Vec3::ZERO,
            speed: 1.5,  // Walking speed
            change_target_timer: 0.0,
        }
    }
}

// Hands out person IDs
#[derive(Resource)]
pub struct PersonIdManager {
    next_id: u32,
}

impl Default for PersonIdManager {
    fn default() -> Self {
        Self { next_id: 1 }
    }
}

impl PersonIdManager {
    pub fn get_next_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

// Male first names
const MALE_FIRST_NAMES: &[&str] = &[
    "Jan", "Petr", "Tomáš", "Martin", "Lukáš", "Jakub", "Filip", "David",
    "Pavel", "Michal", "Ondřej", "Matěj", "Vojtěch", "Adam", "Daniel",
];

// Female first names
const FEMALE_FIRST_NAMES: &[&str] = &[
    "Anna", "Marie", "Eva", "Jana", "Hana", "Lenka", "Kateřina", "Lucie",
    "Markéta", "Tereza", "Veronika", "Barbora", "Kristýna", "Nikola", "Karolína",
];

// Surnames
const LAST_NAMES: &[&str] = &[
    "Novák", "Svoboda", "Novotný", "Dvořák", "Černý", "Procházka", "Veselý",
    "Horák", "Němec", "Pospíšil", "Hájek", "Jelínek", "Král", "Růžička",
    "Beneš", "Fiala", "Sedláček", "Doležal", "Zeman", "Kolář", "Navrátil",
    "Čermák", "Urban", "Vaněk", "Krejčí", "Kovář", "Šimek", "Pokorný",
];

// Random name by gender
pub fn generate_random_name(gender: Gender) -> (String, String) {
    let mut rng = rand::thread_rng();
    let first_name = match gender {
        Gender::Male => MALE_FIRST_NAMES[rng.gen_range(0..MALE_FIRST_NAMES.len())].to_string(),
        Gender::Female => FEMALE_FIRST_NAMES[rng.gen_range(0..FEMALE_FIRST_NAMES.len())].to_string(),
    };
    let last_name = LAST_NAMES[rng.gen_range(0..LAST_NAMES.len())].to_string();
    (first_name, last_name)
}

// Finds the road closest to a building, using grid coordinates
fn find_nearest_road_grid(
    building_grid_x: i32,
    building_grid_z: i32,
    grid_data: &GridData,
    road_query: &Query<(&Road, &GridCell), (Without<Building>, Without<Person>)>,
    max_search_radius: i32,
) -> Option<Vec3> {
    let person_height = 0.6;
    
    // Search around the building, closest cells first
    for radius in 1..=max_search_radius {
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                // Only check cells on the edge of the current radius
                if dx.abs() == radius || dz.abs() == radius {
                    let check_x = building_grid_x + dx;
                    let check_z = building_grid_z + dz;
                    
                    if GridData::is_valid(check_x, check_z) {
                        // Is there a road on this cell?
                        for (_, grid_cell) in road_query.iter() {
                            if grid_cell.x == check_x && grid_cell.z == check_z {
                                let road_pos = GridData::grid_to_world(check_x, check_z);
                                return Some(Vec3::new(road_pos.x, person_height / 2.0, road_pos.z));
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

// Creates a person
pub fn spawn_person_placeholder(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    grid_data: &GridData,
    road_query: &Query<(&Road, &GridCell), (Without<Building>, Without<Person>)>,
    asset_loader: &BuildingAssetLoader,
    gltf_assets: &Res<Assets<Gltf>>,
    building_grid_x: i32,
    building_grid_z: i32,
    person_id: u32,
    first_name: String,
    last_name: String,
    building_id: u32,
    building_pos: Vec3,
    building_category: Option<String>,  // Folder name (category)
    gender: Gender,
    offset: f32,  // Offset, so people stand next to each other
) {
    // Small block as a placeholder (smaller than a building)
    let person_size = 0.3;
    let person_height = 0.6;
    
    // Try to find the closest road
    let base_pos = if let Some(road_pos) = find_nearest_road_grid(
        building_grid_x,
        building_grid_z,
        grid_data,
        road_query,
        5,
    ) {
        // Start on the closest road
        road_pos
    } else {
        // Without a road, start next to the building
        Vec3::new(
            building_pos.x + BUILDING_WIDTH / 2.0 + person_size + 0.2,
            person_height / 2.0,
            building_pos.z,
        )
    };
    
    // Add the offset, so people do not start on top of each other
    let person_pos = Vec3::new(
        base_pos.x + offset,
        base_pos.y,
        base_pos.z,
    );
    
    // Random target on the map
    let mut rng = rand::thread_rng();
    let half_size = MAP_SIZE / 2.0;
    let target_pos = Vec3::new(
        rng.gen_range(-half_size..half_size),
        person_height / 2.0,
        rng.gen_range(-half_size..half_size),
    );
    
    // Try to use a random GLB model for the person
    let people_models = if let Some(ref category) = building_category {
        asset_loader.get_people_models(category)
    } else {
        &[]
    };
    
    let speed = rng.gen_range(1.0..2.5);
    let change_target_timer = rng.gen_range(2.0..5.0);
    
    if !people_models.is_empty() {
        let random_model_path = &people_models[rng.gen_range(0..people_models.len())];
        if let Some(gltf_handle) = asset_loader.get_gltf_handle(random_model_path) {
            if let Some(gltf) = gltf_assets.get(gltf_handle) {
                if let Some(scene_handle) = gltf.scenes.first() {
                    // Use the GLB model
                    println!("✅ Using the GLB model for a person: {}", random_model_path);
                    commands.spawn((
                        SceneBundle {
                            scene: scene_handle.clone(),
                            transform: Transform::from_translation(person_pos),
                            ..default()
                        },
                        Person {
                            id: person_id,
                            first_name: first_name.clone(),
                            last_name: last_name.clone(),
                            building_id,
                            gender,
                        },
                        gender,
                        PersonMovement {
                            target_pos,
                            speed,
                            change_target_timer,
                        },
                    ));
                    
                    let gender_str = match gender {
                        Gender::Male => "Man",
                        Gender::Female => "Woman",
                    };
                    println!("👤 {} created: ID={}, Name='{} {}', Building ID={}", 
                             gender_str, person_id, first_name, last_name, building_id);
                    return;
                } else {
                    // The model has no scenes, create a pending person
                    println!("⏳ The GLB model for a person has no scenes, creating a pending person: {}", random_model_path);
                    commands.spawn((
                        PendingPerson {
                            person_id,
                            first_name: first_name.clone(),
                            last_name: last_name.clone(),
                            building_id,
                            gender,
                            model_path: random_model_path.clone(),
                            person_pos,
                            target_pos,
                            speed,
                            change_target_timer,
                        },
                        gender,
                    ));
                    return;
                }
            } else {
                // The model is not loaded yet, create a pending person
                println!("⏳ The GLB model for a person is not loaded yet, creating a pending person: {}", random_model_path);
                commands.spawn((
                    PendingPerson {
                        person_id,
                        first_name: first_name.clone(),
                        last_name: last_name.clone(),
                        building_id,
                        gender,
                        model_path: random_model_path.clone(),
                        person_pos,
                        target_pos,
                        speed,
                        change_target_timer,
                    },
                    gender,
                ));
                return;
            }
        } else {
            // There is no handle, use the placeholder
            println!("⚠️ No handle for the GLB model of a person: {}, using a placeholder", random_model_path);
        }
    }
    
    // Fallback to a placeholder block (no models or no handle)
    let person_mesh = meshes.add(Mesh::from(shape::Box::new(
        person_size,
        person_height,
        person_size,
    )));
    
    // Colour by gender (man = blue, woman = red)
    let person_color = match gender {
        Gender::Male => Color::rgb(0.2, 0.4, 0.8),  // Blue
        Gender::Female => Color::rgb(0.8, 0.2, 0.4),  // Red
    };
    let person_material = materials.add(person_color.into());
    
    // Create the person with movement
    commands.spawn((
        PbrBundle {
            mesh: person_mesh,
            material: person_material,
            transform: Transform::from_translation(person_pos),
            ..default()
        },
        Person {
            id: person_id,
            first_name: first_name.clone(),
            last_name: last_name.clone(),
            building_id,
            gender,
        },
        gender,
        PersonMovement {
            target_pos,
            speed: rng.gen_range(1.0..2.5),
            change_target_timer: rng.gen_range(2.0..5.0),
        },
    ));
    
    let gender_str = match gender {
        Gender::Male => "Man",
        Gender::Female => "Woman",
    };
    println!("👤 {} created (placeholder): ID={}, Name='{} {}', Building ID={}", 
             gender_str, person_id, first_name, last_name, building_id);
}

// Creates people once their models are loaded
pub fn spawn_pending_people(
    mut commands: Commands,
    mut pending_query: Query<(Entity, &PendingPerson), Without<Person>>,
    asset_loader: Res<BuildingAssetLoader>,
    gltf_assets: Res<Assets<Gltf>>,
) {
    for (entity, pending) in pending_query.iter() {
        if let Some(gltf_handle) = asset_loader.get_gltf_handle(&pending.model_path) {
            if let Some(gltf) = gltf_assets.get(gltf_handle) {
                if let Some(scene_handle) = gltf.scenes.first() {
                    println!("✅ Model loaded, creating the person: {}", pending.model_path);
                    
                    // Create the real person
                    commands.spawn((
                        SceneBundle {
                            scene: scene_handle.clone(),
                            transform: Transform::from_translation(pending.person_pos),
                            ..default()
                        },
                        Person {
                            id: pending.person_id,
                            first_name: pending.first_name.clone(),
                            last_name: pending.last_name.clone(),
                            building_id: pending.building_id,
                            gender: pending.gender,
                        },
                        pending.gender,
                        PersonMovement {
                            target_pos: pending.target_pos,
                            speed: pending.speed,
                            change_target_timer: pending.change_target_timer,
                        },
                    ));
                    
                    let gender_str = match pending.gender {
                        Gender::Male => "Man",
                        Gender::Female => "Woman",
                    };
                    println!("👤 {} created: ID={}, Name='{} {}', Building ID={}", 
                             gender_str, pending.person_id, pending.first_name, pending.last_name, pending.building_id);
                    
                    // Remove the pending person
                    commands.entity(entity).despawn();
                }
            }
        }
    }
}

// Does the person collide with a building?
fn check_building_collision(
    person_pos: Vec3,
    building_pos: Vec3,
    person_radius: f32,
) -> bool {
    // Horizontal distance (Y is ignored)
    let dx = person_pos.x - building_pos.x;
    let dz = person_pos.z - building_pos.z;
    let distance = (dx * dx + dz * dz).sqrt();
    
    // Building radius (half of the longer side)
    let building_radius = (BUILDING_WIDTH.max(BUILDING_DEPTH) / 2.0) + person_radius;
    
    // It is a collision if the distance is smaller than both radii together
    distance < building_radius
}

// Is the position on a road?
fn is_on_road(
    pos: Vec3,
    roads: &Query<&Transform, (With<Road>, Without<Person>)>,
    road_check_radius: f32,
) -> bool {
    for road_transform in roads.iter() {
        let road_pos = road_transform.translation;
        let dx = pos.x - road_pos.x;
        let dz = pos.z - road_pos.z;
        let distance = (dx * dx + dz * dz).sqrt();
        
        // Close to a road means within one grid cell
        if distance < road_check_radius {
            return true;
        }
    }
    false
}

// Moves people around the map with collision detection
pub fn move_people(
    mut person_query: Query<(&mut Transform, &mut PersonMovement, &Person), With<Person>>,
    building_query: Query<(&Transform, &Building), Without<Person>>,
    road_query: Query<&Transform, (With<Road>, Without<Person>)>,
    citizen_map: Res<super::citizen_memory::CitizenWorldMap>,
    time: Res<Time>,
) {
    let mut rng = rand::thread_rng();
    let half_size = MAP_SIZE / 2.0;
    let person_radius = 0.15;  // Radius of a person (half of 0.3)
    let road_check_radius = 0.6;  // Distance for detecting a road
    
    for (mut transform, mut movement, person) in person_query.iter_mut() {
        // Update the timer
        movement.change_target_timer -= time.delta_seconds();
        
        // Pick a new target when the timer ends or the target is reached
        let current_pos = transform.translation;
        let distance_to_target = current_pos.distance(movement.target_pos);
        
        if movement.change_target_timer <= 0.0 || distance_to_target < 0.5 {
            // New random target, roads are preferred
            let mut attempts = 0;
            let mut new_target = Vec3::new(
                rng.gen_range(-half_size..half_size),
                current_pos.y,
                rng.gen_range(-half_size..half_size),
            );
            
            // Try to find a position on a road (up to 5 times)
            while attempts < 5 && !is_on_road(new_target, &road_query, road_check_radius) {
                new_target = Vec3::new(
                    rng.gen_range(-half_size..half_size),
                    current_pos.y,
                    rng.gen_range(-half_size..half_size),
                );
                attempts += 1;
            }
            
            movement.target_pos = new_target;
            movement.change_target_timer = rng.gen_range(3.0..8.0);
        }
        
        // Move towards the target
        let direction = (movement.target_pos - current_pos).normalize();
        let move_distance = movement.speed * time.delta_seconds();
        
        // New position
        let new_pos = current_pos + direction * move_distance;
        
        // Check collisions with buildings in the citizens' map
        let (new_grid_x, new_grid_z) = GridData::world_to_grid(new_pos);
        let mut has_collision = false;
        let mut blocking_building_pos: Option<Vec3> = None;
        
        // Can the person enter this cell?
        if !citizen_map.can_enter_cell(new_grid_x, new_grid_z, person.building_id) {
            has_collision = true;
            
            // Find the building, so the person can walk around it
            if let Some(building_id) = citizen_map.get_building_id(new_grid_x, new_grid_z) {
                // Find the transform of the building
                for (building_transform, building) in building_query.iter() {
                    if building.id == building_id {
                        blocking_building_pos = Some(building_transform.translation);
                        break;
                    }
                }
            }
        }
        
        // On a collision, try another direction
        let final_pos = if has_collision {
            // On a collision, try to walk along the building
            if let Some(building_pos) = blocking_building_pos {
                // Direction away from the building
                let away_from_building = (current_pos - building_pos).normalize();
                
                // Move at a right angle to that direction (along the building)
                let perpendicular = Vec3::new(-away_from_building.z, 0.0, away_from_building.x);
                let alternative_pos = current_pos + perpendicular * move_distance;
                
                // Check that the other position is free as well
                let mut alt_has_collision = false;
                for (building_transform, building) in building_query.iter() {
                    // Ignore the person's own building
                    if building.id == person.building_id {
                        continue;
                    }
                    let building_pos = building_transform.translation;
                    if check_building_collision(alternative_pos, building_pos, person_radius) {
                        alt_has_collision = true;
                        break;
                    }
                }
                
                if !alt_has_collision {
                    alternative_pos
                } else {
                    // If that does not work either, stay and pick a new target
                    movement.change_target_timer = 0.0;
                    current_pos
                }
            } else {
                // No information about the building, stay
                movement.change_target_timer = 0.0;
                current_pos
            }
        } else {
            new_pos
        };
        
        // Map limits
        let clamped_pos = Vec3::new(
            final_pos.x.clamp(-half_size, half_size),
            final_pos.y,
            final_pos.z.clamp(-half_size, half_size),
        );
        
        transform.translation = clamped_pos;
        
        // Turn the person in the direction of movement
        if !has_collision && direction.length() > 0.01 {
            let look_at = current_pos + direction;
            transform.look_at(look_at, Vec3::Y);
        }
    }
}

