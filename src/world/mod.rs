use bevy::prelude::*;

// Modules
mod config;
mod grid;
mod buildings;
mod roads;
mod terrain;
mod lighting;
mod ui;
mod placement;
mod building_types;
mod people;
mod time;
mod assets;
mod model_config;
mod preview;
mod rotation;
mod citizen_memory;

// Re-exports, only what is needed outside
pub use time::{GameTime, Season};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        // Prepare the resources first
        app.init_resource::<grid::GridData>();
        app.init_resource::<citizen_memory::CitizenWorldMap>();
        app.init_resource::<ui::SelectedPlacementType>();
        app.init_resource::<building_types::BuildingIdManager>();
        app.init_resource::<building_types::SelectedBuildingType>();
        app.init_resource::<people::PersonIdManager>();
        app.init_resource::<time::GameTime>();
        app.init_resource::<assets::BuildingAssetLoader>();
        app.init_resource::<model_config::ModelConfigManager>();
        
        app.add_systems(Startup, (
            // Load the GLB models (has to be first, so the categories are available)
            assets::load_building_assets,
            
            // Create the terrain
            terrain::spawn_floor,
            
            // Create the sky (before the lighting)
            lighting::spawn_sky,
            
            // Create the lighting
            lighting::spawn_light,
            
            // Draw the grid (optional, for debugging)
            grid::spawn_grid_visualization,
            
            // Create the category menu
            ui::spawn_building_ui,
            
            // Create the clock in the UI
            time::spawn_time_ui,
        ));
        
        // Fill in the categories (after the assets and the UI exist)
        app.add_systems(Update, ui::init_categories);
        
        app.add_systems(Update, (
            // Create buildings once their models are loaded
            buildings::spawn_pending_buildings,
            // Create people once their models are loaded
            people::spawn_pending_people,
            
            // Sync the citizens' map with the grid data (after buildings are created)
            citizen_memory::sync_citizen_map,
            
            time::update_game_time,
            time::update_time_display,
            lighting::update_sun_light, // Sunlight by time of day
            lighting::update_sky, // Sky colour by time of day
            rotation::handle_building_rotation, // Rotates the model before it is placed
            preview::update_building_preview, // Updates the preview and marks the grid cells
            ui::handle_category_button_clicks,
            ui::update_category_button_styles,
            ui::handle_model_button_clicks,
            ui::update_model_button_styles,
            ui::handle_placement_type_button_clicks,
            ui::update_placement_type_button_styles,
            people::move_people,
        ).chain()); // chain() keeps the order

        // The placement system has to run after the UI systems
        app.add_systems(Update, placement::handle_building_placement.after(ui::handle_category_button_clicks));
    }
}

