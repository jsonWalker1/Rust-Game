use bevy::prelude::*;
use super::grid::GridData;
use super::config::GRID_SIZE;

// Shared map for all citizens: where they can and cannot walk
#[derive(Resource)]
pub struct CitizenWorldMap {
    // Grid cell -> ID of the building on it (None = free)
    // cells[z][x] = Some(building_id) or None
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
    
    // Can a person enter this grid cell?
    // True if the cell is free or belongs to the person's own building
    pub fn can_enter_cell(&self, grid_x: i32, grid_z: i32, person_building_id: u32) -> bool {
        if !super::grid::GridData::is_valid(grid_x, grid_z) {
            return false;
        }
        
        if let Some(building_id) = self.cells[grid_z as usize][grid_x as usize] {
            // Occupied: people can only enter their own building
            building_id == person_building_id
        } else {
            // Free: anyone can enter
            true
        }
    }
    
    // Marks a cell as occupied by a building
    pub fn mark_cell_occupied(&mut self, grid_x: i32, grid_z: i32, building_id: u32) {
        if super::grid::GridData::is_valid(grid_x, grid_z) {
            self.cells[grid_z as usize][grid_x as usize] = Some(building_id);
        }
    }
    
    // Marks an area as occupied by a building
    pub fn mark_area_occupied(&mut self, grid_x: i32, grid_z: i32, grid_size: i32, building_id: u32) {
        for dz in 0..grid_size {
            for dx in 0..grid_size {
                let cell_x = grid_x + dx;
                let cell_z = grid_z + dz;
                self.mark_cell_occupied(cell_x, cell_z, building_id);
            }
        }
    }
    
    // Frees a cell when its building is removed
    pub fn free_cell(&mut self, grid_x: i32, grid_z: i32) {
        if super::grid::GridData::is_valid(grid_x, grid_z) {
            self.cells[grid_z as usize][grid_x as usize] = None;
        }
    }
    
    // Frees an area when its building is removed
    pub fn free_area(&mut self, grid_x: i32, grid_z: i32, grid_size: i32) {
        for dz in 0..grid_size {
            for dx in 0..grid_size {
                let cell_x = grid_x + dx;
                let cell_z = grid_z + dz;
                self.free_cell(cell_x, cell_z);
            }
        }
    }
    
    // ID of the building on a cell, if there is one
    pub fn get_building_id(&self, grid_x: i32, grid_z: i32) -> Option<u32> {
        if !super::grid::GridData::is_valid(grid_x, grid_z) {
            return None;
        }
        self.cells[grid_z as usize][grid_x as usize]
    }
    
    // Updates the map from the current GridData
    pub fn sync_with_grid_data(&mut self, grid_data: &GridData, building_query: &Query<&super::buildings::Building>) {
        // Clear everything
        self.cells = vec![vec![None; GRID_SIZE]; GRID_SIZE];
        
        // Go through all cells in GridData and fill the map
        for z in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                if let Some(entity) = grid_data.cells[z][x] {
                    // Occupied cell: try to find the building
                    if let Ok(building) = building_query.get(entity) {
                        self.cells[z][x] = Some(building.id);
                    }
                }
            }
        }
    }
}

// Keeps the citizens' map in sync with the grid data
pub fn sync_citizen_map(
    mut citizen_map: ResMut<CitizenWorldMap>,
    grid_data: Res<GridData>,
    building_query: Query<&super::buildings::Building>,
) {
    // Only when the grid data changed
    if grid_data.is_changed() {
        citizen_map.sync_with_grid_data(&grid_data, &building_query);
    }
}

