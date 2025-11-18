use bevy::prelude::*;
use super::config::{MAP_SIZE, FLOOR_COLOR};

// Komponenta pro označení terénu
#[derive(Component)]
pub struct Terrain;

// Systém pro vytvoření podlahy/terénu
pub fn spawn_floor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let floor = PbrBundle {
        mesh: meshes.add(Mesh::from(shape::Plane::from_size(MAP_SIZE))),
        material: materials.add(FLOOR_COLOR.into()),
        transform: Transform::from_xyz(0.0, 0.0, 0.0),
        ..default()
    };
    commands.spawn((floor, Terrain));
}

