use bevy::prelude::*;
use bevy::gltf::Gltf;
use std::collections::HashMap;

// Resource pro správu načtených GLB modelů budov
#[derive(Resource)]
pub struct BuildingAssetLoader {
    // Mapování názvu složky na seznam cest k GLB modelům budov
    pub building_models: HashMap<String, Vec<String>>,
    // Mapování názvu složky na seznam cest k GLB modelům lidí
    pub people_models: HashMap<String, Vec<String>>,
    // Mapování cesty na Handle<Gltf>
    pub gltf_handles: HashMap<String, Handle<Gltf>>,
}

impl Default for BuildingAssetLoader {
    fn default() -> Self {
        let mut loader = Self {
            building_models: HashMap::new(),
            people_models: HashMap::new(),
            gltf_handles: HashMap::new(),
        };
        
        // Mapování názvů složek na modely budov a lidí
        // citizen_house
        loader.building_models.insert(
            "citizen_house".to_string(),
            vec![
                "citizen_house/55c15e72442c_low_poly_medieval_house__sim_0_glb.glb".to_string(),
                "citizen_house/665e222636c5_low_poly_medieval_house__sim_0_glb.glb".to_string(),
                "citizen_house/c6f9022efc1d_low_poly_medieval_house__sim_0_glb.glb".to_string(),
            ],
        );
        loader.people_models.insert(
            "citizen_house".to_string(),
            vec![
                "citizen_house/average people/3d6aa8166a6d_low_poly_16th_century_Prague_0_glb.glb".to_string(),
                "citizen_house/average people/628be05564e8_low_poly_16th_century_Prague_0_glb.glb".to_string(),
                "citizen_house/average people/b3ce6e401a18_low_poly_16th_century_Prague_0_glb.glb".to_string(),
                "citizen_house/average people/b6e4a1253170_low_poly_16th_century_Prague_0_glb.glb".to_string(),
            ],
        );
        
        // church
        loader.building_models.insert(
            "church".to_string(),
            vec![
                "church/5cb3f10e6fea_low_poly_renaissance_church__0_glb.glb".to_string(),
                "church/8e94f3c8c0d9_low_poly_renaissance_church__0_glb.glb".to_string(),
                "church/a3ff4ce9cad7_low_poly_renaissance_church__0_glb.glb".to_string(),
                "church/a7e5d31d26f3_low_poly_renaissance_church__0_glb.glb".to_string(),
            ],
        );
        loader.people_models.insert(
            "church".to_string(),
            vec![
                "church/priest/db79461cf3e8_low_poly_16th_century_Prague_0_glb.glb".to_string(),
            ],
        );
        
        // castle
        loader.building_models.insert(
            "castle".to_string(),
            vec![
                "castle/2ce64edde332_low_poly_renaissance_chateau_0_glb.glb".to_string(),
                "castle/381ff8b2f44e_low_poly_renaissance_chateau_0_glb.glb".to_string(),
                "castle/49199ae8df10_low_poly_renaissance_chateau_0_glb.glb".to_string(),
                "castle/896a9a73a8d4_low_poly_renaissance_chateau_0_glb.glb".to_string(),
                "castle/913461fa9874_low_poly_renaissance_chateau_0_glb.glb".to_string(),
                "castle/56dbbd4712f8_low_poly_renaissance_chateau_wit.glb".to_string(),
            ],
        );
        loader.people_models.insert(
            "castle".to_string(),
            vec![
                "castle/dvořan/357bb461363f_low_poly_renaissance_noblema_0_glb.glb".to_string(),
                "castle/dvořan/a027f735f88f_low_poly_renaissance_noblema_0_glb.glb".to_string(),
                "castle/dvořan/e2dfb5c4605b_low_poly_renaissance_noblema_0_glb.glb".to_string(),
            ],
        );
        
        loader
    }
}

impl BuildingAssetLoader {
    // Získání seznamu dostupných modelů pro danou složku
    pub fn get_building_models(&self, folder_name: &str) -> &[String] {
        self.building_models.get(folder_name)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
    
    // Získání seznamu dostupných modelů lidí pro danou složku
    pub fn get_people_models(&self, folder_name: &str) -> &[String] {
        self.people_models.get(folder_name)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
    
    // Získání seznamu všech dostupných složek (kategorií)
    pub fn get_categories(&self) -> Vec<String> {
        self.building_models.keys().cloned().collect()
    }
    
    // Získání Handle pro danou cestu
    pub fn get_gltf_handle(&self, path: &str) -> Option<&Handle<Gltf>> {
        self.gltf_handles.get(path)
    }
    
    // Přidání Handle pro danou cestu
    pub fn add_gltf_handle(&mut self, path: String, handle: Handle<Gltf>) {
        self.gltf_handles.insert(path, handle);
    }
}

// Systém pro načtení všech GLB modelů při startu
pub fn load_building_assets(
    mut asset_loader: ResMut<BuildingAssetLoader>,
    asset_server: Res<AssetServer>,
) {
    // Načteme všechny modely budov
    let building_paths: Vec<String> = asset_loader.building_models.values()
        .flat_map(|models| models.iter().cloned())
        .collect();
    
    for model_path in building_paths.iter() {
        let handle: Handle<Gltf> = asset_server.load(model_path);
        asset_loader.add_gltf_handle(model_path.clone(), handle);
    }
    
    // Načteme všechny modely lidí
    let people_paths: Vec<String> = asset_loader.people_models.values()
        .flat_map(|models| models.iter().cloned())
        .collect();
    
    for model_path in people_paths.iter() {
        let handle: Handle<Gltf> = asset_server.load(model_path);
        asset_loader.add_gltf_handle(model_path.clone(), handle);
    }
    
    println!("📦 Načítání GLB modelů dokončeno");
}

