use bevy::prelude::*;
use super::building_types::SelectedBuildingType;
use super::assets::BuildingAssetLoader;

// Resource pro uložení vybrané barvy budovy
#[derive(Resource)]
pub struct SelectedBuildingColor {
    pub color: Color,
}

impl Default for SelectedBuildingColor {
    fn default() -> Self {
        Self {
            color: Color::rgb(0.6, 0.4, 0.2), // Výchozí hnědá
        }
    }
}

// Dostupné barvy pro budovy
const COLOR_OPTIONS: [Color; 3] = [
    Color::rgb(0.6, 0.4, 0.2),  // Hnědá
    Color::rgb(0.8, 0.2, 0.2),  // Červená
    Color::rgb(0.2, 0.4, 0.8),  // Modrá
];

// Komponenta pro tlačítko výběru barvy
#[derive(Component)]
pub struct ColorButton {
    pub color: Color,
    pub index: usize,
}

// Komponenta pro tlačítko výběru kategorie (složky)
#[derive(Component)]
pub struct CategoryButton {
    pub category: String,
}

// Komponenta pro kontejner se seznamem kategorií
#[derive(Component)]
pub struct CategoryListContainer;

// Typ objektu k umístění
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementType {
    Building,
    Road,
}

// Resource pro uložení vybraného typu objektu
#[derive(Resource)]
pub struct SelectedPlacementType {
    pub placement_type: PlacementType,
}

impl Default for SelectedPlacementType {
    fn default() -> Self {
        Self {
            placement_type: PlacementType::Building,
        }
    }
}

// Komponenta pro tlačítko výběru typu objektu
#[derive(Component)]
pub struct PlacementTypeButton {
    pub placement_type: PlacementType,
}

// Komponenta pro tlačítko výběru modelu budovy
#[derive(Component)]
pub struct ModelButton {
    pub model_path: String,
}

// Systém pro vytvoření GUI s výběrem barev, skupin a názvu
pub fn spawn_building_ui(
    mut commands: Commands,
) {
    
    // Vytvoření UI node pro panel s tlačítky
    commands.spawn(NodeBundle {
        style: Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        background_color: BackgroundColor(Color::rgba(0.1, 0.1, 0.1, 0.8)),
        ..default()
    }).with_children(|parent| {
        // Nadpis pro typ objektu
        parent.spawn(TextBundle::from_section(
            "Typ objektu:",
            TextStyle {
                font_size: 18.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        // Tlačítka pro výběr typu objektu
        parent.spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(120.0),
                    height: Val::Px(35.0),
                    margin: UiRect::top(Val::Px(5.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                background_color: BackgroundColor(Color::rgb(0.4, 0.4, 0.4)),
                ..default()
            },
            PlacementTypeButton {
                placement_type: PlacementType::Building,
            },
        )).with_children(|button_parent| {
            button_parent.spawn(TextBundle::from_section(
                "Budova",
                TextStyle {
                    font_size: 12.0,
                    color: Color::WHITE,
                    ..default()
                },
            ));
        });
        
        parent.spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(120.0),
                    height: Val::Px(35.0),
                    margin: UiRect::top(Val::Px(5.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                background_color: BackgroundColor(Color::rgb(0.3, 0.3, 0.3)),
                ..default()
            },
            PlacementTypeButton {
                placement_type: PlacementType::Road,
            },
        )).with_children(|button_parent| {
            button_parent.spawn(TextBundle::from_section(
                "Cesta",
                TextStyle {
                    font_size: 12.0,
                    color: Color::WHITE,
                    ..default()
                },
            ));
        });
        
        // Oddělovač
        parent.spawn(NodeBundle {
            style: Style {
                width: Val::Px(120.0),
                height: Val::Px(2.0),
                margin: UiRect::vertical(Val::Px(10.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::rgba(1.0, 1.0, 1.0, 0.3)),
            ..default()
        });
        
        // Nadpis pro kategorie (složky)
        parent.spawn(TextBundle::from_section(
            "Vyber kategorii:",
            TextStyle {
                font_size: 18.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        // Tlačítka pro výběr kategorií (bude se aktualizovat podle dostupných složek)
        parent.spawn((
            NodeBundle {
                style: Style {
                    width: Val::Px(120.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                ..default()
            },
            CategoryListContainer,
        ));
        
        // Oddělovač
        parent.spawn(NodeBundle {
            style: Style {
                width: Val::Px(120.0),
                height: Val::Px(2.0),
                margin: UiRect::vertical(Val::Px(10.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::rgba(1.0, 1.0, 1.0, 0.3)),
            ..default()
        });
        
        // Nadpis pro modely
        parent.spawn(TextBundle::from_section(
            "Vyber model:",
            TextStyle {
                font_size: 18.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        // Scrollable container pro modely (bude se aktualizovat podle vybrané skupiny)
        parent.spawn((
            NodeBundle {
                style: Style {
                    width: Val::Px(120.0),
                    max_height: Val::Px(200.0),
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::clip(),
                    ..default()
                },
                ..default()
            },
            ModelListContainer,
        ));
    });
}

// Komponenta pro kontejner se seznamem modelů
#[derive(Component)]
pub struct ModelListContainer;

// Systém pro inicializaci kategorií při startu (pouze jednou)
pub fn init_categories(
    asset_loader: Res<BuildingAssetLoader>,
    mut commands: Commands,
    category_list_query: Query<Entity, With<CategoryListContainer>>,
    category_button_query: Query<Entity, With<CategoryButton>>,
) {
    // Inicializuj pouze pokud ještě nejsou vytvořeny tlačítka
    if category_button_query.is_empty() {
        if let Ok(container_entity) = category_list_query.get_single() {
            let categories = asset_loader.get_categories();
            println!("📁 Načteno {} kategorií: {:?}", categories.len(), categories);
            for category in categories.iter() {
                let category_clone = category.clone();
                commands.entity(container_entity).with_children(|parent| {
                    parent.spawn((
                        ButtonBundle {
                            style: Style {
                                width: Val::Px(120.0),
                                height: Val::Px(35.0),
                                margin: UiRect::top(Val::Px(5.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            background_color: BackgroundColor(Color::rgb(0.3, 0.3, 0.3)),
                            ..default()
                        },
                        CategoryButton {
                            category: category_clone.clone(),
                        },
                    )).with_children(|button_parent| {
                        button_parent.spawn(TextBundle::from_section(
                            category.clone(),
                            TextStyle {
                                font_size: 12.0,
                                color: Color::WHITE,
                                ..default()
                            },
                        ));
                    });
                });
            }
        }
    }
}

// Systém pro zpracování kliknutí na tlačítka kategorií
pub fn handle_category_button_clicks(
    mut interaction_query: Query<(&Interaction, &CategoryButton), (Changed<Interaction>, With<Button>)>,
    mut selected_type: ResMut<SelectedBuildingType>,
    asset_loader: Res<BuildingAssetLoader>,
    mut commands: Commands,
    model_list_query: Query<Entity, With<ModelListContainer>>,
) {
    for (interaction, category_button) in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            selected_type.category = Some(category_button.category.clone());
            selected_type.model_path = None;  // Reset výběru modelu při změně kategorie
            
            // Aktualizace seznamu modelů
            if let Ok(container_entity) = model_list_query.get_single() {
                // Smazání starých tlačítek
                commands.entity(container_entity).despawn_descendants();
                
                // Přidání nových tlačítek pro modely v této kategorii
                let models: Vec<String> = asset_loader.get_building_models(&category_button.category)
                    .iter()
                    .cloned()
                    .collect();
                
                for model_path in models.iter() {
                    let file_name = model_path.split('/').last().unwrap_or(model_path);
                    let display_name = if file_name.len() > 20 {
                        format!("{}...", &file_name[..20])
                    } else {
                        file_name.to_string()
                    };
                    
                    let model_path_clone = model_path.clone();
                    commands.entity(container_entity).with_children(|parent| {
                        parent.spawn((
                            ButtonBundle {
                                style: Style {
                                    width: Val::Px(115.0),
                                    height: Val::Px(30.0),
                                    margin: UiRect::top(Val::Px(3.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                background_color: BackgroundColor(Color::rgb(0.25, 0.25, 0.25)),
                                ..default()
                            },
                            ModelButton {
                                model_path: model_path_clone,
                            },
                        )).with_children(|button_parent| {
                            button_parent.spawn(TextBundle::from_section(
                                display_name,
                                TextStyle {
                                    font_size: 10.0,
                                    color: Color::WHITE,
                                    ..default()
                                },
                            ));
                        });
                    });
                }
            }
            
            println!("🏢 Vybraná kategorie: {}", category_button.category);
        }
    }
}

// Systém pro zpracování kliknutí na tlačítka modelů
pub fn handle_model_button_clicks(
    mut interaction_query: Query<(&Interaction, &ModelButton), (Changed<Interaction>, With<Button>)>,
    mut selected_type: ResMut<SelectedBuildingType>,
) {
    for (interaction, model_button) in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            selected_type.model_path = Some(model_button.model_path.clone());
            selected_type.name = model_button.model_path.split('/').last().unwrap_or(&model_button.model_path).to_string();
            println!("🏗️ Vybraný model: {} (cesta: {})", selected_type.name, model_button.model_path);
        }
    }
}

// Systém pro aktualizaci vzhledu tlačítka modelu
pub fn update_model_button_styles(
    mut button_query: Query<(&ModelButton, &mut BackgroundColor), With<Button>>,
    selected_type: Res<SelectedBuildingType>,
) {
    for (model_button, mut background_color) in button_query.iter_mut() {
        // Zvýraznění vybraného modelu
        if let Some(ref selected_path) = selected_type.model_path {
            if model_button.model_path == *selected_path {
                *background_color = BackgroundColor(Color::rgb(0.4, 0.6, 0.4));
            } else {
                *background_color = BackgroundColor(Color::rgb(0.25, 0.25, 0.25));
            }
        } else {
            *background_color = BackgroundColor(Color::rgb(0.25, 0.25, 0.25));
        }
    }
}

// Systém pro aktualizaci vzhledu tlačítka kategorie (zvýraznění vybrané kategorie)
pub fn update_category_button_styles(
    mut button_query: Query<(&CategoryButton, &mut BackgroundColor), With<Button>>,
    selected_type: Res<SelectedBuildingType>,
) {
    for (category_button, mut background_color) in button_query.iter_mut() {
        // Zvýraznění vybrané kategorie (světlejší)
        if let Some(ref selected_category) = selected_type.category {
            if category_button.category == *selected_category {
                *background_color = BackgroundColor(Color::rgb(0.5, 0.5, 0.5));
            } else {
                *background_color = BackgroundColor(Color::rgb(0.3, 0.3, 0.3));
            }
        } else {
            *background_color = BackgroundColor(Color::rgb(0.3, 0.3, 0.3));
        }
    }
}

// Systém pro zpracování kliknutí na tlačítka typu objektu
pub fn handle_placement_type_button_clicks(
    mut interaction_query: Query<(&Interaction, &PlacementTypeButton), (Changed<Interaction>, With<Button>)>,
    mut selected_placement_type: ResMut<SelectedPlacementType>,
) {
    for (interaction, type_button) in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            selected_placement_type.placement_type = type_button.placement_type;
            let type_name = match type_button.placement_type {
                PlacementType::Building => "Budova",
                PlacementType::Road => "Cesta",
            };
            println!("📦 Vybraný typ: {}", type_name);
        }
    }
}

// Systém pro aktualizaci vzhledu tlačítka typu objektu (zvýraznění vybraného typu)
pub fn update_placement_type_button_styles(
    mut button_query: Query<(&PlacementTypeButton, &mut BackgroundColor), With<Button>>,
    selected_placement_type: Res<SelectedPlacementType>,
) {
    for (type_button, mut background_color) in button_query.iter_mut() {
        // Zvýraznění vybraného typu (světlejší)
        if type_button.placement_type == selected_placement_type.placement_type {
            *background_color = BackgroundColor(Color::rgb(0.5, 0.5, 0.5));
        } else {
            *background_color = BackgroundColor(Color::rgb(0.3, 0.3, 0.3));
        }
    }
}


