use bevy::prelude::*;
use bevy::gltf::Gltf;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonState;
use bevy::window::PrimaryWindow;
use bevy::ecs::system::SystemParam;
use super::grid::GridData;
use super::config::MAP_SIZE;
use super::building_types::{BuildingIdManager, SelectedBuildingType};
use super::people::PersonIdManager;
use super::roads::Road;
use super::grid::GridCell;
use super::assets::BuildingAssetLoader;
use super::model_config::ModelConfigManager;
use crate::world::buildings::spawn_building_at_grid;
use crate::world::roads::spawn_road_at_grid;
use crate::world::ui::{SelectedPlacementType, PlacementType};
use crate::camera::CameraDragState;
use crate::camera::CameraRotateState;

#[derive(SystemParam)]
pub struct BuildingPlacementParams<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    grid_data: ResMut<'w, GridData>,
    citizen_map: ResMut<'w, super::citizen_memory::CitizenWorldMap>,
    id_manager: ResMut<'w, BuildingIdManager>,
    person_id_manager: ResMut<'w, PersonIdManager>,
    selected_type: Res<'w, SelectedBuildingType>,
    selected_placement_type: Res<'w, SelectedPlacementType>,
    asset_loader: Res<'w, BuildingAssetLoader>,
    gltf_assets: Res<'w, Assets<Gltf>>,
    model_config: Res<'w, ModelConfigManager>,
}

// Systém pro detekci kliknutí na terén a umístění budovy
pub fn handle_building_placement(
    mut params: BuildingPlacementParams,
    mut mouse_button_events: EventReader<MouseButtonInput>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<Camera>>,
    road_query: Query<(&Road, &GridCell), (Without<crate::world::buildings::Building>, Without<crate::world::people::Person>)>,
    drag_state: Res<CameraDragState>,
    rotate_state: Res<CameraRotateState>,
    interaction_query: Query<&Interaction, With<Node>>,
) {
    // Ignoruj kliknutí, pokud se právě rotuje nebo táhne kamera
    if drag_state.is_dragging || rotate_state.is_rotating {
        return;
    }
    
    for event in mouse_button_events.read() {
        // Kliknutí levým tlačítkem pro umístění budovy
        if event.button == MouseButton::Left && event.state == ButtonState::Pressed {
            // Kontrola, zda kliknutí nebylo na UI element
            // Zkontrolujeme všechny UI elementy a zjistíme, jestli má některý aktivní interakci
            let mut clicked_on_ui = false;
            for interaction in interaction_query.iter() {
                // Interaction::Hovered znamená, že kurzor je nad UI elementem
                if matches!(*interaction, Interaction::Hovered | Interaction::Pressed) {
                    clicked_on_ui = true;
                    break;
                }
            }
            
            // Pokud bylo kliknutí na UI, ignoruj ho
            if clicked_on_ui {
                continue;
            }
            
            let window = windows.single();
            let Ok((camera, camera_transform)) = camera_query.get_single() else {
                continue;
            };
            
            // Získání pozice kurzoru
            if let Some(cursor_pos) = window.cursor_position() {
                // Raycast z kamery přes kurzor na rovinu y=0
                let Some(ray) = camera.viewport_to_world(camera_transform, cursor_pos) else {
                    continue;
                };
                
                let camera_pos = camera_transform.translation();
                let ray_dir = (ray.origin - camera_pos).normalize();
                
                // Pokud kamera kouká dolů (ray_dir.y < 0), vypočítáme průsečík s rovinou y=0
                if ray_dir.y < -0.01 {
                    let t = -camera_pos.y / ray_dir.y;
                    let hit_point = camera_pos + ray_dir * t;
                    
                    // Kontrola, zda je hit point v rámci mapy
                    let half_size = MAP_SIZE / 2.0;
                    if hit_point.x.abs() <= half_size && hit_point.z.abs() <= half_size {
                        // Převod na grid souřadnice
                        let (grid_x, grid_z) = GridData::world_to_grid(hit_point);
                        
                        // Zkontroluj, zda je oblast volná - pokud je vybrán model, zkontroluj jeho velikost
                        let grid_size = if let Some(ref model_path) = params.selected_type.model_path {
                            let config = params.model_config.get_config(model_path);
                            config.get_grid_size() as i32
                        } else {
                            1 // Placeholder zabere 1x1
                        };
                        
                        // Zkontroluj, zda je celá oblast volná
                        let mut area_free = true;
                        for dz in 0..grid_size {
                            for dx in 0..grid_size {
                                let check_x = grid_x + dx;
                                let check_z = grid_z + dz;
                                if !GridData::is_valid(check_x, check_z) ||
                                   params.grid_data.cells[check_z as usize][check_x as usize].is_some() {
                                    area_free = false;
                                    break;
                                }
                            }
                            if !area_free {
                                break;
                            }
                        }
                        
                        if area_free {
                            
                            // Získání ID pro nový objekt
                            let object_id = params.id_manager.get_next_id();
                            
                            // Podle vybraného typu umístíme budovu nebo cestu
                            match params.selected_placement_type.placement_type {
                                PlacementType::Building => {
                                    // Vytvoření materiálu (výchozí barva)
                                    let material = params.materials.add(Color::rgb(0.6, 0.4, 0.2).into());
                                    
                                    // Spawn budovy s ID, názvem a kategorií (automaticky spawnuje i osobu)
                                    spawn_building_at_grid(
                                        &mut params.commands,
                                        &mut params.meshes,
                                        &mut params.materials,
                                        material,
                                        &mut params.grid_data,
                                        &mut params.citizen_map,
                                        &mut params.person_id_manager,
                                        &road_query,
                                        &params.asset_loader,
                                        &params.gltf_assets,
                                        &params.model_config,
                                        object_id,
                                        params.selected_type.name.clone(),
                                        params.selected_type.category.clone(),
                                        params.selected_type.model_path.clone(),
                                        grid_x,
                                        grid_z,
                                        params.selected_type.rotation,
                                    );
                                }
                                PlacementType::Road => {
                                    // Spawn cesty
                                    spawn_road_at_grid(
                                        &mut params.commands,
                                        &mut params.meshes,
                                        &mut params.materials,
                                        &mut params.grid_data,
                                        object_id,
                                        grid_x,
                                        grid_z,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

