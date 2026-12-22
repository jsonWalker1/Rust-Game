use bevy::prelude::*;
use super::time::GameTime;

// Marks the sunlight
#[derive(Component)]
pub struct SunLight;

// Marks the sky
#[derive(Component)]
pub struct Sky;

// Creates the sun
pub fn spawn_light(mut commands: Commands) {
    // DirectionalLight = the sun (parallel rays)
    commands.spawn((
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                color: Color::rgb(1.0, 0.95, 0.8), // Warm sunlight
                illuminance: 10000.0, // Light intensity (lux)
                shadows_enabled: true,
                ..default()
            },
            transform: Transform::from_rotation(Quat::from_euler(
                EulerRot::XYZ,
                -0.5, // Sun angle (negative = above the horizon)
                0.0,  // Rotation around the Y axis (east to west)
                0.0,
            )),
            ..default()
        },
        SunLight,
    ));
    
    // Ambient light for the whole scene, even when the sun is not visible
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 0.3, // Low intensity for the night
    });
}

// Creates the sky (skybox)
pub fn spawn_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // A large sphere around the scene, inverted so it is visible from inside
    // It has to be larger than MAP_SIZE
    let sky_radius = 100.0;
    
    // Create the sphere and turn it inside out (invert normals)
    let mut sky_mesh = Mesh::from(shape::UVSphere {
        radius: sky_radius,
        sectors: 64,
        stacks: 64,
    });
    
    // Invert the normals so the sphere is visible from inside
    if let Some(vertex_attributes) = sky_mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
        if let bevy::render::mesh::VertexAttributeValues::Float32x3(normals) = vertex_attributes {
            let inverted: Vec<[f32; 3]> = normals.iter()
                .map(|n| [-n[0], -n[1], -n[2]])
                .collect();
            *vertex_attributes = bevy::render::mesh::VertexAttributeValues::Float32x3(inverted);
        }
    }
    
    // Sky material (starts blue)
    let sky_material = materials.add(StandardMaterial {
        base_color: Color::rgb(0.5, 0.7, 1.0), // Blue sky
        unlit: true, // Not affected by light
        cull_mode: None, // No culling (visible from inside and outside)
        ..default()
    });
    
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(sky_mesh),
            material: sky_material,
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
        Sky,
    ));
}

// Changes the sky colour during the day
pub fn update_sky(
    game_time: Res<GameTime>,
    sky_query: Query<&Handle<StandardMaterial>, With<Sky>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Normalized time (0.0 = midnight, 0.5 = noon, 1.0 = next midnight)
    let time_normalized = game_time.normalized();
    let time_of_day = (time_normalized * 24.0) % 24.0;
    
    // Sky colour by time of day
    let sky_color = if time_of_day >= 6.0 && time_of_day < 8.0 {
        // Sunrise (6:00 - 8:00): orange and red
        let factor = (time_of_day - 6.0) / 2.0; // 0.0 -> 1.0
        Color::rgb(
            0.8 + factor * 0.2, // Red: 0.8 -> 1.0
            0.5 + factor * 0.3,  // Green: 0.5 -> 0.8
            0.3 + factor * 0.5,  // Blue: 0.3 -> 0.8
        )
    } else if time_of_day >= 8.0 && time_of_day < 18.0 {
        // Day (8:00 - 18:00): blue sky
        let factor = if time_of_day < 13.0 {
            // Morning -> noon: lighter
            (time_of_day - 8.0) / 5.0
        } else {
            // Noon -> evening: darker
            1.0 - (time_of_day - 13.0) / 5.0
        };
        let brightness = 0.5 + factor * 0.3; // 0.5 -> 0.8 -> 0.5
        Color::rgb(
            0.3 * brightness,  // Red
            0.5 * brightness, // Green
            0.9 * brightness, // Blue (the brightest)
        )
    } else if time_of_day >= 18.0 && time_of_day < 20.0 {
        // Sunset (18:00 - 20:00): orange and red
        let factor = (time_of_day - 18.0) / 2.0; // 0.0 -> 1.0
        Color::rgb(
            1.0 - factor * 0.2, // Red: 1.0 -> 0.8
            0.8 - factor * 0.3, // Green: 0.8 -> 0.5
            0.8 - factor * 0.5, // Blue: 0.8 -> 0.3
        )
    } else {
        // Night (20:00 - 6:00): dark blue to black
        let factor = if time_of_day >= 20.0 {
            // Evening -> midnight: darker
            (time_of_day - 20.0) / 4.0
        } else {
            // Midnight -> morning: lighter
            1.0 - (time_of_day + 4.0) / 4.0
        };
        let brightness = 0.05 + factor * 0.15; // 0.05 -> 0.2 -> 0.05
        Color::rgb(
            0.1 * brightness,  // Red
            0.15 * brightness, // Green
            0.3 * brightness,  // Blue (the brightest)
        )
    };
    
    // Update the sky colour
    for material_handle in sky_query.iter() {
        if let Some(material) = materials.get_mut(material_handle) {
            material.base_color = sky_color;
        }
    }
}

// Changes the position and colour of the sun during the day
pub fn update_sun_light(
    game_time: Res<GameTime>,
    mut sun_query: Query<&mut Transform, With<SunLight>>,
    mut light_query: Query<&mut DirectionalLight, With<SunLight>>,
    mut ambient: ResMut<AmbientLight>,
) {
    // Normalized time (0.0 = midnight, 0.5 = noon, 1.0 = next midnight)
    let time_normalized = game_time.normalized();
    
    // Sun angle: 0.0 = midnight (below the horizon), 0.5 = noon (overhead)
    // The sun rises around 0.25 (6:00) and sets around 0.75 (18:00)
    let sun_angle = (time_normalized * 2.0 * std::f32::consts::PI) - std::f32::consts::PI / 2.0;
    
    // Height above the horizon (-1.0 = below, 1.0 = overhead)
    let sun_height = sun_angle.sin();
    
    // Sun rotation: east (morning) -> west (evening)
    // 0.0 = east, 0.5 = noon (south), 1.0 = west
    let sun_rotation_y = (time_normalized * 2.0 * std::f32::consts::PI) - std::f32::consts::PI;
    
    // Update the sun position
    for mut transform in sun_query.iter_mut() {
        // Sun direction: around the Y axis (east to west) and the X axis (height)
        transform.rotation = Quat::from_euler(
            EulerRot::XYZ,
            -sun_angle, // Sun height (negative = above the horizon)
            sun_rotation_y, // East to west
            0.0,
        );
    }
    
    // Light colour by sun position (colour temperature)
    let (color, illuminance, ambient_brightness) = if sun_height > 0.0 {
        // Day: the sun is above the horizon
        let height_factor = sun_height.min(1.0);
        
        // Morning and evening are warmer (redder), noon is cooler (whiter)
        let time_of_day = (time_normalized * 24.0) % 24.0;
        let warmth = if time_of_day < 6.0 || time_of_day > 18.0 {
            // Night: cool light
            0.0
        } else if time_of_day < 8.0 || time_of_day > 16.0 {
            // Morning and evening: very warm (orange and red)
            0.8
        } else if time_of_day < 10.0 || time_of_day > 14.0 {
            // Early morning and late afternoon: warm (yellow)
            0.5
        } else {
            // Noon: cooler (white)
            0.2
        };
        
        // Mix of warm (red, yellow) and cool (white)
        let color = Color::rgb(
            1.0, // Red: always high
            0.9 - warmth * 0.3, // Green: less in warm light
            0.7 - warmth * 0.5, // Blue: less in warm light
        );
        
        // Intensity by sun height
        let illuminance = 10000.0 * height_factor;
        
        // Ambient light: brighter during the day
        let ambient_brightness = 0.3 + height_factor * 0.2;
        
        (color, illuminance, ambient_brightness)
    } else {
        // Night: the sun is below the horizon
        // Cool blue light (moon and stars)
        let color = Color::rgb(0.3, 0.4, 0.6);
        let illuminance = 500.0; // Very low intensity
        let ambient_brightness = 0.1; // Very dark night
        
        (color, illuminance, ambient_brightness)
    };
    
    // Update the colour and intensity of the sunlight
    for mut light in light_query.iter_mut() {
        light.color = color;
        light.illuminance = illuminance;
    }
    
    // Update the ambient light
    ambient.brightness = ambient_brightness;
    ambient.color = color;
}

