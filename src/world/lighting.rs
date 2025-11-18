use bevy::prelude::*;
use super::time::GameTime;

// Komponenta pro označení slunečního světla
#[derive(Component)]
pub struct SunLight;

// Komponenta pro označení oblohy
#[derive(Component)]
pub struct Sky;

// Systém pro vytvoření realistického osvětlení (slunce)
pub fn spawn_light(mut commands: Commands) {
    // DirectionalLight = slunce (paralelní paprsky)
    commands.spawn((
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                color: Color::rgb(1.0, 0.95, 0.8), // Teplé sluneční světlo
                illuminance: 10000.0, // Intenzita světla (lux)
                shadows_enabled: true,
                ..default()
            },
            transform: Transform::from_rotation(Quat::from_euler(
                EulerRot::XYZ,
                -0.5, // Úhel slunce (negativní = nad horizontem)
                0.0,  // Rotace kolem Y osy (východ-západ)
                0.0,
            )),
            ..default()
        },
        SunLight,
    ));
    
    // Ambient light pro celkové osvětlení scény (i když slunce není vidět)
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 0.3, // Nízká intenzita pro noc
    });
}

// Systém pro vytvoření oblohy (skybox)
pub fn spawn_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Vytvoříme velkou sféru kolem scény (inverted, aby byla vidět zevnitř)
    // Velikost musí být větší než MAP_SIZE
    let sky_radius = 100.0;
    
    // Vytvoříme sféru a otočíme ji naruby (invert normals)
    let mut sky_mesh = Mesh::from(shape::UVSphere {
        radius: sky_radius,
        sectors: 64,
        stacks: 64,
    });
    
    // Invertujeme normály, aby byla sféra vidět zevnitř
    if let Some(vertex_attributes) = sky_mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
        if let bevy::render::mesh::VertexAttributeValues::Float32x3(normals) = vertex_attributes {
            let inverted: Vec<[f32; 3]> = normals.iter()
                .map(|n| [-n[0], -n[1], -n[2]])
                .collect();
            *vertex_attributes = bevy::render::mesh::VertexAttributeValues::Float32x3(inverted);
        }
    }
    
    // Materiál pro oblohu (začneme s modrou)
    let sky_material = materials.add(StandardMaterial {
        base_color: Color::rgb(0.5, 0.7, 1.0), // Modrá obloha
        unlit: true, // Neosvětlený materiál (svítí sám)
        cull_mode: None, // Žádné culling (vidět zevnitř i zvenku)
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

// Systém pro aktualizaci barvy oblohy podle času
pub fn update_sky(
    game_time: Res<GameTime>,
    sky_query: Query<&Handle<StandardMaterial>, With<Sky>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Normalizovaný čas (0.0 = půlnoc, 0.5 = poledne, 1.0 = další půlnoc)
    let time_normalized = game_time.normalized();
    let time_of_day = (time_normalized * 24.0) % 24.0;
    
    // Barva oblohy podle času
    let sky_color = if time_of_day >= 6.0 && time_of_day < 8.0 {
        // Východ slunce (6:00 - 8:00) - oranžová/červená
        let factor = (time_of_day - 6.0) / 2.0; // 0.0 -> 1.0
        Color::rgb(
            0.8 + factor * 0.2, // Červená: 0.8 -> 1.0
            0.5 + factor * 0.3,  // Zelená: 0.5 -> 0.8
            0.3 + factor * 0.5,  // Modrá: 0.3 -> 0.8
        )
    } else if time_of_day >= 8.0 && time_of_day < 18.0 {
        // Den (8:00 - 18:00) - modrá obloha
        let factor = if time_of_day < 13.0 {
            // Ráno -> poledne: světlejší
            (time_of_day - 8.0) / 5.0
        } else {
            // Poledne -> večer: tmavší
            1.0 - (time_of_day - 13.0) / 5.0
        };
        let brightness = 0.5 + factor * 0.3; // 0.5 -> 0.8 -> 0.5
        Color::rgb(
            0.3 * brightness,  // Červená
            0.5 * brightness, // Zelená
            0.9 * brightness, // Modrá (nejjasnější)
        )
    } else if time_of_day >= 18.0 && time_of_day < 20.0 {
        // Západ slunce (18:00 - 20:00) - oranžová/červená
        let factor = (time_of_day - 18.0) / 2.0; // 0.0 -> 1.0
        Color::rgb(
            1.0 - factor * 0.2, // Červená: 1.0 -> 0.8
            0.8 - factor * 0.3, // Zelená: 0.8 -> 0.5
            0.8 - factor * 0.5, // Modrá: 0.8 -> 0.3
        )
    } else {
        // Noc (20:00 - 6:00) - tmavě modrá/černá
        let factor = if time_of_day >= 20.0 {
            // Večer -> půlnoc: tmavší
            (time_of_day - 20.0) / 4.0
        } else {
            // Půlnoc -> ráno: světlejší
            1.0 - (time_of_day + 4.0) / 4.0
        };
        let brightness = 0.05 + factor * 0.15; // 0.05 -> 0.2 -> 0.05
        Color::rgb(
            0.1 * brightness,  // Červená
            0.15 * brightness, // Zelená
            0.3 * brightness,  // Modrá (nejjasnější)
        )
    };
    
    // Aktualizace barvy oblohy
    for material_handle in sky_query.iter() {
        if let Some(material) = materials.get_mut(material_handle) {
            material.base_color = sky_color;
        }
    }
}

// Systém pro aktualizaci pozice a barvy slunce podle času
pub fn update_sun_light(
    game_time: Res<GameTime>,
    mut sun_query: Query<&mut Transform, With<SunLight>>,
    mut light_query: Query<&mut DirectionalLight, With<SunLight>>,
    mut ambient: ResMut<AmbientLight>,
) {
    // Normalizovaný čas (0.0 = půlnoc, 0.5 = poledne, 1.0 = další půlnoc)
    let time_normalized = game_time.normalized();
    
    // Úhel slunce: 0.0 = půlnoc (slunce pod horizontem), 0.5 = poledne (slunce nad hlavou)
    // Slunce vychází kolem 0.25 (6:00) a zapadá kolem 0.75 (18:00)
    let sun_angle = (time_normalized * 2.0 * std::f32::consts::PI) - std::f32::consts::PI / 2.0;
    
    // Výška slunce nad horizontem (-1.0 = pod horizontem, 1.0 = nad hlavou)
    let sun_height = sun_angle.sin();
    
    // Rotace slunce: východ (ráno) -> západ (večer)
    // 0.0 = východ, 0.5 = poledne (jih), 1.0 = západ
    let sun_rotation_y = (time_normalized * 2.0 * std::f32::consts::PI) - std::f32::consts::PI;
    
    // Aktualizace pozice slunce
    for mut transform in sun_query.iter_mut() {
        // Směr slunce: rotace kolem Y osy (východ-západ) a kolem X osy (výška)
        transform.rotation = Quat::from_euler(
            EulerRot::XYZ,
            -sun_angle, // Výška slunce (negativní = nad horizontem)
            sun_rotation_y, // Východ-západ
            0.0,
        );
    }
    
    // Barva světla podle pozice slunce (teplota barvy)
    let (color, illuminance, ambient_brightness) = if sun_height > 0.0 {
        // Den: slunce nad horizontem
        let height_factor = sun_height.min(1.0);
        
        // Teplota barvy: ráno/večer = teplejší (červenější), poledne = chladnější (bílejší)
        let time_of_day = (time_normalized * 24.0) % 24.0;
        let warmth = if time_of_day < 6.0 || time_of_day > 18.0 {
            // Noc - chladné světlo
            0.0
        } else if time_of_day < 8.0 || time_of_day > 16.0 {
            // Ráno/večer - velmi teplé (oranžové/červené)
            0.8
        } else if time_of_day < 10.0 || time_of_day > 14.0 {
            // Brzy ráno/pozdě odpoledne - teplé (žluté)
            0.5
        } else {
            // Poledne - chladnější (bílé)
            0.2
        };
        
        // Barva: mix mezi teplým (červeným/žlutým) a chladným (bílým)
        let color = Color::rgb(
            1.0, // Červená - vždy vysoká
            0.9 - warmth * 0.3, // Zelená - méně při teplém světle
            0.7 - warmth * 0.5, // Modrá - méně při teplém světle
        );
        
        // Intenzita podle výšky slunce
        let illuminance = 10000.0 * height_factor;
        
        // Ambient light - jasnější během dne
        let ambient_brightness = 0.3 + height_factor * 0.2;
        
        (color, illuminance, ambient_brightness)
    } else {
        // Noc: slunce pod horizontem
        // Chladné modré světlo (měsíc/hvězdy)
        let color = Color::rgb(0.3, 0.4, 0.6);
        let illuminance = 500.0; // Velmi nízká intenzita
        let ambient_brightness = 0.1; // Velmi tmavá noc
        
        (color, illuminance, ambient_brightness)
    };
    
    // Aktualizace barvy a intenzity slunečního světla
    for mut light in light_query.iter_mut() {
        light.color = color;
        light.illuminance = illuminance;
    }
    
    // Aktualizace ambient light
    ambient.brightness = ambient_brightness;
    ambient.color = color;
}

