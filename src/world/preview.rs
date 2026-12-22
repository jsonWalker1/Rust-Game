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

// Marks the preview entity
#[derive(Component)]
pub struct BuildingPreview;

// Marks the highlighted grid cells
#[derive(Component)]
pub struct GridHighlight {
    pub grid_x: i32,
    pub grid_z: i32,
}

// Updates the preview and marks the grid cells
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
    // The preview is for buildings only
    if selected_placement_type.placement_type != PlacementType::Building {
        // Remove the preview if the selected type is not Building
        for entity in preview_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        for entity in highlight_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        return;
    }
    
    // No preview without a selected model
    let Some(ref model_path) = selected_type.model_path else {
        for entity in preview_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        for entity in highlight_query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        return;
    };
    
    // Cursor position
    let window = windows.single();
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };
    
    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };
    
    // Raycast from the camera through the cursor to the plane y=0
    let Some(ray) = camera.viewport_to_world(camera_transform, cursor_pos) else {
        return;
    };
    
    let camera_pos = camera_transform.translation();
    let ray_dir = (ray.origin - camera_pos).normalize();
    
    // If the camera looks down (ray_dir.y < 0), find where the ray hits y=0
    if ray_dir.y < -0.01 {
        let t = -camera_pos.y / ray_dir.y;
        let hit_point = camera_pos + ray_dir * t;
        
        // Is the hit point on the map?
        let half_size = MAP_SIZE / 2.0;
        if hit_point.x.abs() <= half_size && hit_point.z.abs() <= half_size {
            // Turn it into grid coordinates
            let (grid_x, grid_z) = GridData::world_to_grid(hit_point);
            
            // Settings of the model
            let config = model_config.get_config(model_path);
            let grid_size = config.get_grid_size() as i32;
            let y_offset = config.y_offset;
            let scale_vector = config.get_scale_vector();
            
            // Is the whole area free?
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
            
            // Highlight colour (green = free, red = occupied)
            let highlight_color = if area_free {
                Color::rgba(0.0, 1.0, 0.0, 0.3) // Green, semi-transparent
            } else {
                Color::rgba(1.0, 0.0, 0.0, 0.3) // Red, semi-transparent
            };
            
            // Remove the old highlight
            for entity in highlight_query.iter() {
                commands.entity(entity).despawn_recursive();
            }
            
            // Highlight the grid cells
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
            
            // Position of the preview
            let preview_pos = if grid_size > 1 {
                // For larger models grid_x and grid_z are the top left corner of the area
                // The middle is at grid_x + (grid_size - 1) / 2
                let center_grid_x = grid_x as f32 + (grid_size - 1) as f32 / 2.0;
                let center_grid_z = grid_z as f32 + (grid_size - 1) as f32 / 2.0;
                
                // Middle of the area in world coordinates (middle of a cell)
                let offset = MAP_SIZE / 2.0;
                let world_x = (center_grid_x * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
                let world_z = (center_grid_z * GRID_CELL_SIZE) - offset + (GRID_CELL_SIZE / 2.0);
                
                Vec3::new(world_x, y_offset, world_z)
            } else {
                // 1x1 models: the middle of the cell
                let world_pos = GridData::grid_to_world(grid_x, grid_z);
                Vec3::new(world_pos.x, y_offset, world_pos.z)
            };
            
            // Remove the old preview
            for entity in preview_query.iter() {
                commands.entity(entity).despawn_recursive();
            }
            
            // Create the new preview
            if let Some(gltf_handle) = asset_loader.get_gltf_handle(model_path) {
                if let Some(gltf) = gltf_assets.get(gltf_handle) {
                    if let Some(scene_handle) = gltf.scenes.first() {
                        // Use the real model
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
            
            // Use a placeholder if the model is not loaded
            let placeholder_mesh = meshes.add(Mesh::from(shape::Box::new(
                GRID_CELL_SIZE * grid_size as f32 * 0.8,
                2.0,
                GRID_CELL_SIZE * grid_size as f32 * 0.8,
            )));
            let placeholder_material = materials.add(StandardMaterial {
                base_color: if area_free {
                    Color::rgba(0.6, 0.4, 0.2, 0.5) // Brown, semi-transparent
                } else {
                    Color::rgba(1.0, 0.0, 0.0, 0.5) // Red, semi-transparent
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

