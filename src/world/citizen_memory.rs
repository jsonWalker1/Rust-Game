use bevy::prelude::*;
use super::grid::GridData;
use super::config::GRID_SIZE;

// Resource pro globální paměť občanů - mapuje okolí a ví, kde mohou vstoupit
#[derive(Resource)]
pub struct CitizenWorldMap {
    // Mapování grid buňky na ID budovy, která ji obsazuje (None = volná)
    // cells[z][x] = Some(building_id) nebo None
    cells: Vec<Vec<Option<u32>>>,
}

impl Default for CitizenWorldMap {
    fn default() -> Self {
        Self {
            cells: vec![vec![None; GRID_SIZE]; GRID_SIZE],
        }
    }
}

impl CitizenWorldMap {
    pub fn new() -> Self {
        Self::default()
    }
    
    // Zkontroluj, zda může osoba vstoupit na danou grid buňku
    // Vrací true, pokud buňka je volná nebo obsazená budovou, kde osoba bydlí
    pub fn can_enter_cell(&self, grid_x: i32, grid_z: i32, person_building_id: u32) -> bool {
        if !super::grid::GridData::is_valid(grid_x, grid_z) {
            return false;
        }
        
        if let Some(building_id) = self.cells[grid_z as usize][grid_x as usize] {
            // Buňka je obsazená - osoba může vstoupit pouze na svou budovu
            building_id == person_building_id
        } else {
            // Buňka je volná - osoba může vstoupit
            true
        }
    }
    
    // Označ buňku jako obsazenou budovou
    pub fn mark_cell_occupied(&mut self, grid_x: i32, grid_z: i32, building_id: u32) {
        if super::grid::GridData::is_valid(grid_x, grid_z) {
            self.cells[grid_z as usize][grid_x as usize] = Some(building_id);
        }
    }
    
    // Označ oblast jako obsazenou budovou
    pub fn mark_area_occupied(&mut self, grid_x: i32, grid_z: i32, grid_size: i32, building_id: u32) {
        for dz in 0..grid_size {
            for dx in 0..grid_size {
                let cell_x = grid_x + dx;
                let cell_z = grid_z + dz;
                self.mark_cell_occupied(cell_x, cell_z, building_id);
            }
        }
    }
    
    // Uvolni buňku (když se budova odstraní)
    pub fn free_cell(&mut self, grid_x: i32, grid_z: i32) {
        if super::grid::GridData::is_valid(grid_x, grid_z) {
            self.cells[grid_z as usize][grid_x as usize] = None;
        }
    }
    
    // Uvolni oblast (když se budova odstraní)
    pub fn free_area(&mut self, grid_x: i32, grid_z: i32, grid_size: i32) {
        for dz in 0..grid_size {
            for dx in 0..grid_size {
                let cell_x = grid_x + dx;
                let cell_z = grid_z + dz;
                self.free_cell(cell_x, cell_z);
            }
        }
    }
    
    // Získej ID budovy na dané buňce (pokud existuje)
    pub fn get_building_id(&self, grid_x: i32, grid_z: i32) -> Option<u32> {
        if !super::grid::GridData::is_valid(grid_x, grid_z) {
            return None;
        }
        self.cells[grid_z as usize][grid_x as usize]
    }
    
    // Synchronizuj s GridData (aktualizuj mapu podle aktuálního stavu grid dat)
    pub fn sync_with_grid_data(&mut self, grid_data: &GridData, building_query: &Query<&super::buildings::Building>) {
        // Vymaž všechno
        self.cells = vec![vec![None; GRID_SIZE]; GRID_SIZE];
        
        // Projdi všechny buňky v GridData a naplň mapu
        for z in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                if let Some(entity) = grid_data.cells[z][x] {
                    // Buňka je obsazená - zkus najít budovu
                    if let Ok(building) = building_query.get(entity) {
                        self.cells[z][x] = Some(building.id);
                    }
                }
            }
        }
    }
}

// Systém pro synchronizaci globální mapy občanů s grid daty
pub fn sync_citizen_map(
    mut citizen_map: ResMut<CitizenWorldMap>,
    grid_data: Res<GridData>,
    building_query: Query<&super::buildings::Building>,
) {
    // Synchronizuj mapu pouze pokud se grid data změnila
    if grid_data.is_changed() {
        citizen_map.sync_with_grid_data(&grid_data, &building_query);
    }
}

