use bevy::prelude::*;
use std::collections::HashMap;
use super::config::GRID_CELL_SIZE;

// Konfigurace pro jednotlivé modely budov
#[derive(Debug, Clone)]
pub struct ModelConfig {
    // Y offset (výška) - jak vysoko nad terénem je model umístěn
    pub y_offset: f32,
    // Počet grid buněk, které model zabere v každém směru (1 = 1x1, 4 = 4x4, atd.)
    pub grid_size: u32,
    // Multiplikátor výšky modelu (1.0 = normální výška, 2.0 = dvojnásobná výška, atd.)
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
    
    // Vypočítá scale faktor na základě velikosti gridu (pro X a Z osu)
    pub fn get_scale_factor(&self) -> f32 {
        // Scale faktor = velikost gridu * velikost buňky / průměrná velikost modelu
        // Předpokládáme, že modely mají průměrnou velikost kolem 0.33 jednotek
        // Takže pro 1 buňku (1) potřebujeme scale cca 3.0
        // Pro 4x4 grid: model se roztáhne na 4 buňky, takže scale = 4 * 1.0 * 3.0 = 12.0
        self.grid_size as f32 * GRID_CELL_SIZE * 3.0
    }
    
    // Vypočítá scale vektor s individuální výškou
    pub fn get_scale_vector(&self) -> Vec3 {
        let base_scale = self.get_scale_factor();
        Vec3::new(base_scale, base_scale * self.height_scale, base_scale)
    }
    
    // Vrátí počet buněk v každém směru
    pub fn get_grid_size(&self) -> u32 {
        self.grid_size
    }
}

// Resource pro správu konfigurací modelů
#[derive(Resource)]
pub struct ModelConfigManager {
    // Mapování cesty k modelu na jeho konfiguraci
    pub configs: HashMap<String, ModelConfig>,
}

impl Default for ModelConfigManager {
    fn default() -> Self {
        let mut manager = Self {
            configs: HashMap::new(),
        };

        // Konfigurace pro modely zámků
        manager.configs.insert(
            "castle/2ce64edde332_low_poly_renaissance_chateau_0_glb.glb".to_string(),
            ModelConfig::new(1.3, 3, 2.0), // y_offset: 1.3, grid_size: 3x3, height_scale: 2.0
        );
        
        // Konfigurace pro modely church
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
        
        // Konfigurace pro modely citizen_house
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
        
        // Výchozí konfigurace pro všechny modely
        // Můžete zde přidat individuální konfigurace pro každý model
        // ModelConfig::new(y_offset, grid_size, height_scale)
        // wwwwwwwwwwwwwwwww
        // Příklady:
        // manager.configs.insert(
        //     "citizen_house/55c15e72442c_low_poly_medieval_house__sim_0_glb.glb".to_string(),
        //     ModelConfig::new(0.2, 1, 1.0), // y_offset: 0.2, grid_size: 1x1, height_scale: 1.0
        // );
        // manager.configs.insert(
        //     "castle/2ce64edde332_low_poly_renaissance_chateau_0_glb.glb".to_string(),
        //     ModelConfig::new(0.7, 3, 1.5), // y_offset: 0.7, grid_size: 3x3, height_scale: 1.5
        // );
        
        // Výchozí konfigurace (použije se, pokud není specifikována individuální)
        // Tato se použije pro všechny modely, které nemají vlastní konfiguraci
        manager
    }
}

impl ModelConfigManager {
    // Získá konfiguraci pro daný model, nebo vrátí výchozí
    pub fn get_config(&self, model_path: &str) -> ModelConfig {
        self.configs.get(model_path)
            .cloned()
            .unwrap_or_else(|| {
                // Výchozí konfigurace
                ModelConfig::new(0.2, 1, 1.0) // y_offset: 0.2, grid_size: 1x1, height_scale: 1.0
            })
    }
    
    // Přidá nebo aktualizuje konfiguraci pro model
    pub fn set_config(&mut self, model_path: String, config: ModelConfig) {
        self.configs.insert(model_path, config);
    }
}

