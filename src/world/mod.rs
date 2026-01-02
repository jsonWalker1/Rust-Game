use bevy::prelude::*;

// Moduly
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

// Re-exporty (pouze to, co je potřeba externě)
pub use time::{GameTime, Season};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        // Inicializace resources předem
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
            // Načtení GLB modelů (musí být první, aby byly kategorie dostupné)
            assets::load_building_assets,
            
            // Vytvoření terénu
            terrain::spawn_floor,
            
            // Vytvoření oblohy (před osvětlením)
            lighting::spawn_sky,
            
            // Vytvoření osvětlení
            lighting::spawn_light,
            
            // Vytvoření grid vizualizace (volitelné - pro debug)
            grid::spawn_grid_visualization,
            
            // Vytvoření GUI s výběrem kategorií
            ui::spawn_building_ui,
            
            // Vytvoření UI pro zobrazení času
            time::spawn_time_ui,
        ));
        
        // Inicializace kategorií v UI (po načtení assetů a vytvoření UI)
        app.add_systems(Update, ui::init_categories);
        
        app.add_systems(Update, (
            // Spawnování budov, když se jejich modely načtou
            buildings::spawn_pending_buildings,
            // Spawnování lidí, když se jejich modely načtou
            people::spawn_pending_people,
            
            // Synchronizace globální mapy občanů s grid daty (po spawnování budov)
            citizen_memory::sync_citizen_map,
            
            time::update_game_time,
            time::update_time_display,
            lighting::update_sun_light, // Aktualizace slunečního světla podle času
            lighting::update_sky, // Aktualizace barvy oblohy podle času
            rotation::handle_building_rotation, // Rotace modelu pomocí klávesy R
            preview::update_building_preview, // Aktualizace preview modelu a označení grid buněk
            ui::handle_category_button_clicks,
            ui::update_category_button_styles,
            ui::handle_model_button_clicks,
            ui::update_model_button_styles,
            ui::handle_placement_type_button_clicks,
            ui::update_placement_type_button_styles,
            people::move_people,
        ).chain()); // chain() zajistí pořadí

        // Placement systém musí běžet po UI systémech
        app.add_systems(Update, placement::handle_building_placement.after(ui::handle_category_button_clicks));
    }
}

