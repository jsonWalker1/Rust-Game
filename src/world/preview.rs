use bevy::prelude::*;
use bevy::gltf::Gltf;
use bevy::window::PrimaryWindow;
use super::grid::{GridData, GridCell};
use super::config::{MAP_SIZE, GRID_CELL_SIZE};
use super::building_types::SelectedBuildingType;
use super::assets::BuildingAssetLoader;
use super::model_config::ModelConfigManager;
use super::ui::SelectedPlacementType;
use super::ui::PlacementType;

// Komponenta pro označení preview entity
#[derive(Component)]
pub struct BuildingPreview;

// Komponenta pro označení zvýrazněných grid buněk
#[derive(Component)]
pub struct GridHighlight {
    pub grid_x: i32,
    pub grid_z: i32,
}

// Systém pro aktualizaci preview modelu a označení grid buněk
pub fn update_building_preview(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<Camera>>,
    selected_type: Res<SelectedBuildingType>,
    selected_placement_type: Res<SelectedPlacementType>,
    asset_loader: Res<BuildingAssetLoader>,
    gltf_assets: Res<Assets<Gltf>>,
    model_config: Res<ModelConfigManager>,
    grid_data: Res<GridData>,
    preview_query: Query<Entity, With<BuildingPreview>>,
    highlight_query: Query<Entity, With<GridHighlight>>,
) {
    // Zobrazujeme preview pouze pro budovy
    if selected_placement_type.placement_type != PlacementType::Building {
        // Odstraníme preview, pokud není vybrán typ Building
        for entity in preview_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        for entity in highlight_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        return;
    }
    
    // Pokud není vybrán model, nezobrazujeme preview
    let Some(ref model_path) = selected_type.model_path else {
        for entity in preview_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        for entity in highlight_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        return;
    };
    
    // Získání pozice kurzoru
    let window = windows.single();
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };
    
    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };
    
    // Raycast z kamery přes kurzor na rovinu y=0
    let Some(ray) = camera.viewport_to_world(camera_transform, cursor_pos) else {
        return;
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
            
            // Získání konfigurace modelu
            let config = model_config.get_config(model_path);
            let grid_size = config.get_grid_size() as i32;
            let y_offset = config.y_offset;
            let scale_vector = config.get_scale_vector();
            
            // Kontrola, zda je celá oblast volná
            let mut area_free = true;
            for dz in 0..grid_size {
                for dx in 0..grid_size {
                    let check_x = grid_x + dx;
                    let check_z = grid_z + dz;
                    if !GridData::is_valid(check_x, check_z) ||
                       grid_data.cells[check_z as usize][check_x as usize].is_some() {
                        area_free = false;
                        break;
                    }
                }
                if !area_free {
                    break;
                }
            }
            
            // Barva pro zvýraznění grid buněk (zelená = volné, červená = obsazené)
            let highlight_color = if area_free {
                Color::rgba(0.0, 1.0, 0.0, 0.3) // Zelená, poloprůhledná
            } else {
                Color::rgba(1.0, 0.0, 0.0, 0.3) // Červená, poloprůhledná
            };
            
            // Odstranění starých zvýraznění
            for entity in highlight_query.iter() {
                commands.entity(entity).despawn_recursive();
            }
            
            // Vytvoření zvýraznění grid buněk
            for dz in 0..grid_size {
                for dx in 0..grid_size {
                    let cell_x = grid_x + dx;
                    let cell_z = grid_z + dz;
                    if GridData::is_valid(cell_x, cell_z) {
                        let world_pos = GridData::grid_to_world(cell_x, cell_z);
                        let highlight_mesh = meshes.add(Mesh::from(shape::Plane::from_size(GRID_CELL_SIZE * 0.9)));
                        let highlight_material = materials.add(StandardMaterial {
                            base_color: highlight_color,
                            alpha_mode: AlphaMode::Blend,
                            unlit: true,
                            ..default()
                        });
                        
                        commands.spawn((
                            PbrBundle {
                                mesh: highlight_mesh,
                                material: highlight_material,
                                transform: Transform::from_xyz(world_pos.x, 0.02, world_pos.z),
                                ..default()
                            },
                            GridHighlight {
                                grid_x: cell_x,
                                grid_z: cell_z,
                            },
                        ));
                    }
                }
            }
            
            // Výpočet pozice pro preview modelu
            let preview_pos = if grid_size > 1 {
                // Pro větší modely: grid_x a grid_z jsou levý horní roh oblasti
                // Střed oblasti je na pozici: grid_x + (grid_size - 1) / 2
                let center_grid_x = grid_x as f32 + (grid_size - 1) as f32 / 2.0;
                let center_grid_z = grid_z as f32 + (grid_size - 1) as f32 / 2.0;
                
                // Převod středu oblasti na světové souřadnice (střed buňky)
                let offset = MAP_SIZE / 2.0;
                let world_x = (center_grid_x * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
                let world_z = (center_grid_z * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
                
                Vec3::new(world_x, y_offset, world_z)
            } else {
                // Pro 1x1 modely: střed buňky
                let world_pos = GridData::grid_to_world(grid_x, grid_z);
                Vec3::new(world_pos.x, y_offset, world_pos.z)
            };
            
            // Odstranění starého preview
            for entity in preview_query.iter() {
                commands.entity(entity).despawn_recursive();
            }
            
            // Vytvoření nového preview
            if let Some(gltf_handle) = asset_loader.get_gltf_handle(model_path) {
                if let Some(gltf) = gltf_assets.get(gltf_handle) {
                    if let Some(scene_handle) = gltf.scenes.first() {
                        // Použijeme skutečný model s poloprůhledností
                        commands.spawn((
                            SceneBundle {
                                scene: scene_handle.clone(),
                                transform: Transform {
                                    translation: preview_pos,
                                    rotation: Quat::from_rotation_y(selected_type.rotation),
                                    scale: scale_vector,
                                    ..default()
                                },
                                ..default()
                            },
                            BuildingPreview,
                        ));
                        return;
                    }
                }
            }
            
            // Pokud model není načten, použijeme placeholder
            let placeholder_mesh = meshes.add(Mesh::from(shape::Box::new(
                GRID_CELL_SIZE * grid_size as f32 * 0.8,
                2.0,
                GRID_CELL_SIZE * grid_size as f32 * 0.8,
            )));
            let placeholder_material = materials.add(StandardMaterial {
                base_color: if area_free {
                    Color::rgba(0.6, 0.4, 0.2, 0.5) // Hnědá, poloprůhledná
                } else {
                    Color::rgba(1.0, 0.0, 0.0, 0.5) // Červená, poloprůhledná
                },
                alpha_mode: AlphaMode::Blend,
                ..default()
            });
            
            commands.spawn((
                PbrBundle {
                    mesh: placeholder_mesh,
                    material: placeholder_material,
                    transform: Transform::from_xyz(preview_pos.x, preview_pos.y + 1.0, preview_pos.z),
                    ..default()
                },
                BuildingPreview,
            ));
        }
    }
}

