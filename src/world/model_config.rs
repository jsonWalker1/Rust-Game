use bevy::prelude::*;
use std::collections::HashMap;
use super::config::GRID_CELL_SIZE;

// Settings for one building model
#[derive(Debug, Clone)]
pub struct ModelConfig {
    // Y offset: how high above the terrain the model is placed
    pub y_offset: f32,
    // Grid cells covered in each direction (1 = 1x1, 4 = 4x4, and so on)
    pub grid_size: u32,
    // Height multiplier (1.0 = normal, 2.0 = double, and so on)
    pub height_scale: f32,
}

impl ModelConfig {
    pub fn new(y_offset: f32, grid_size: u32, height_scale: f32) -> Self {
        Self {
            y_offset,
            grid_size,
            height_scale,
        }
    }
    
    // Scale factor for the X and Z axes, based on the grid size
    pub fn get_scale_factor(&self) -> f32 {
        // Scale factor = grid size * cell size / average model size
        // The average model size is assumed to be about 0.33 units,
        // so one cell needs a scale of about 3.0
        // For a 4x4 grid the scale is 4 * 1.0 * 3.0 = 12.0
        self.grid_size as f32 * GRID_CELL_SIZE * 3.0
    }
    
    // Scale vector with the model's own height
    pub fn get_scale_vector(&self) -> Vec3 {
        let base_scale = self.get_scale_factor();
        Vec3::new(base_scale, base_scale * self.height_scale, base_scale)
    }
    
    // Number of cells in each direction
    pub fn get_grid_size(&self) -> u32 {
        self.grid_size
    }
}

// Settings of all models
#[derive(Resource)]
pub struct ModelConfigManager {
    // Model path -> its settings
    pub configs: HashMap<String, ModelConfig>,
}

impl Default for ModelConfigManager {
    fn default() -> Self {
        let mut manager = Self {
            configs: HashMap::new(),
        };

        // Castles
        manager.configs.insert(
            "castle/2ce64edde332_low_poly_renaissance_chateau_0_glb.glb".to_string(),
            ModelConfig::new(1.3, 3, 2.0), // y_offset: 1.3, grid_size: 3x3, height_scale: 2.0
        );
        
        // Churches
        manager.configs.insert(
            "church/5cb3f10e6fea_low_poly_renaissance_church__0_glb.glb".to_string(),
            ModelConfig::new(1.0, 2, 0.8), // y_offset: 0.5, grid_size: 1x1, height_scale: 1.0
        );
        manager.configs.insert(
            "church/8e94f3c8c0d9_low_poly_renaissance_church__0_glb.glb".to_string(),
            ModelConfig::new(1.0, 2, 0.8), // y_offset: 0.5, grid_size: 1x1, height_scale: 1.0
        );
        manager.configs.insert(
            "church/a3ff4ce9cad7_low_poly_renaissance_church__0_glb.glb".to_string(),
            ModelConfig::new(1.0, 2, 0.8), // y_offset: 0.5, grid_size: 1x1, height_scale: 1.0
        );
        manager.configs.insert(
            "church/a7e5d31d26f3_low_poly_renaissance_church__0_glb.glb".to_string(),
            ModelConfig::new(1.0, 2, 0.8), // y_offset: 0.5, grid_size: 1x1, height_scale: 1.0
        );
        
        // Houses
        manager.configs.insert(
            "citizen_house/55c15e72442c_low_poly_medieval_house__sim_0_glb.glb".to_string(),
            ModelConfig::new(0.5, 1, 0.7), // y_offset: 0.7, grid_size: 1x1, height_scale: 1.0
        );
        manager.configs.insert(
            "citizen_house/665e222636c5_low_poly_medieval_house__sim_0_glb.glb".to_string(),
            ModelConfig::new(0.5, 1, 0.7), // y_offset: 0.7, grid_size: 1x1, height_scale: 1.0
        );
        manager.configs.insert(
            "citizen_house/c6f9022efc1d_low_poly_medieval_house__sim_0_glb.glb".to_string(),
            ModelConfig::new(0.5, 1, 0.7), // y_offset: 0.7, grid_size: 1x1, height_scale: 1.0
        );
        
        // Default settings for all models
        // Settings for a single model can be added here
        // ModelConfig::new(y_offset, grid_size, height_scale)
        //
        // Examples:
        // manager.configs.insert(
        //     "citizen_house/55c15e72442c_low_poly_medieval_house__sim_0_glb.glb".to_string(),
        //     ModelConfig::new(0.2, 1, 1.0), // y_offset: 0.2, grid_size: 1x1, height_scale: 1.0
        // );
        // manager.configs.insert(
        //     "castle/2ce64edde332_low_poly_renaissance_chateau_0_glb.glb".to_string(),
        //     ModelConfig::new(0.7, 3, 1.5), // y_offset: 0.7, grid_size: 3x3, height_scale: 1.5
        // );
        
        // Default settings,
        // used for every model that has none of its own
        manager
    }
}

impl ModelConfigManager {
    // Settings for a model, or the default
    pub fn get_config(&self, model_path: &str) -> ModelConfig {
        self.configs.get(model_path)
            .cloned()
            .unwrap_or_else(|| {
                // Default settings
                ModelConfig::new(0.2, 1, 1.0) // y_offset: 0.2, grid_size: 1x1, height_scale: 1.0
            })
    }
    
    // Adds or updates the settings of a model
    pub fn set_config(&mut self, model_path: String, config: ModelConfig) {
        self.configs.insert(model_path, config);
    }
}

