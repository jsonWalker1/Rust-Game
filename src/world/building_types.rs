use bevy::prelude::*;

// Definice skupin budov
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingGroup {
    Residential,  // Bydlení
    Commercial,   // Obchodní
    Industrial,   // Průmyslové
    Public,       // Veřejné
}

impl BuildingGroup {
    pub fn name(&self) -> &'static str {
        match self {
            BuildingGroup::Residential => "Bydlení",
            BuildingGroup::Commercial => "Obchodní",
            BuildingGroup::Industrial => "Průmyslové",
            BuildingGroup::Public => "Veřejné",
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

// Resource pro správu ID budov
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

// Resource pro uložení vybrané kategorie a názvu budovy
#[derive(Resource)]
pub struct SelectedBuildingType {
    pub category: Option<String>,  // Název složky (kategorie)
    pub name: String,
    pub model_path: Option<String>,  // Cesta k vybranému GLB modelu
    pub rotation: f32,  // Rotace modelu v radiánech (0, 90, 180, 270 stupňů)
}

impl Default for SelectedBuildingType {
    fn default() -> Self {
        Self {
            category: None,
            name: "Dům".to_string(),
            model_path: None,
            rotation: 0.0,  // Výchozí rotace: 0 stupňů
        }
    }
}

