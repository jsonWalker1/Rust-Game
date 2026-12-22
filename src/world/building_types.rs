use bevy::prelude::*;

// Building groups
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingGroup {
    Residential,  // Houses
    Commercial,   // Shops
    Industrial,   // Industry
    Public,       // Public buildings
}

impl BuildingGroup {
    pub fn name(&self) -> &'static str {
        match self {
            BuildingGroup::Residential => "Residential",
            BuildingGroup::Commercial => "Commercial",
            BuildingGroup::Industrial => "Industrial",
            BuildingGroup::Public => "Public",
        }
    }
    
    pub fn all() -> Vec<BuildingGroup> {
        vec![
            BuildingGroup::Residential,
            BuildingGroup::Commercial,
            BuildingGroup::Industrial,
            BuildingGroup::Public,
        ]
    }
}

// Hands out building IDs
#[derive(Resource)]
pub struct BuildingIdManager {
    next_id: u32,
}

impl Default for BuildingIdManager {
    fn default() -> Self {
        Self { next_id: 1 }
    }
}

impl BuildingIdManager {
    pub fn get_next_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

// Selected category and building name
#[derive(Resource)]
pub struct SelectedBuildingType {
    pub category: Option<String>,  // Folder name (category)
    pub name: String,
    pub model_path: Option<String>,  // Path to the selected GLB model
    pub rotation: f32,  // Model rotation in radians (0, 90, 180 or 270 degrees)
}

impl Default for SelectedBuildingType {
    fn default() -> Self {
        Self {
            category: None,
            name: "House".to_string(),
            model_path: None,
            rotation: 0.0,  // Default rotation: 0 degrees
        }
    }
}

