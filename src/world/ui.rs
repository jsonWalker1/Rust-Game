use bevy::prelude::*;
use super::building_types::SelectedBuildingType;
use super::assets::BuildingAssetLoader;

// Selected building colour
#[derive(Resource)]
pub struct SelectedBuildingColor {
    pub color: Color,
}

impl Default for SelectedBuildingColor {
    fn default() -> Self {
        Self {
            color: Color::rgb(0.6, 0.4, 0.2), // Default brown
        }
    }
}

// Available building colours
const COLOR_OPTIONS: [Color; 3] = [
    Color::rgb(0.6, 0.4, 0.2),  // Brown
    Color::rgb(0.8, 0.2, 0.2),  // Red
    Color::rgb(0.2, 0.4, 0.8),  // Blue
];

// Button for a colour
#[derive(Component)]
pub struct ColorButton {
    pub color: Color,
    pub index: usize,
}

// Button for a category (folder)
#[derive(Component)]
pub struct CategoryButton {
    pub category: String,
}

// Container for the list of categories
#[derive(Component)]
pub struct CategoryListContainer;

// Type of object to place
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementType {
    Building,
    Road,
}

// Selected object type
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

// Button for an object type
#[derive(Component)]
pub struct PlacementTypeButton {
    pub placement_type: PlacementType,
}

// Button for a building model
#[derive(Component)]
pub struct ModelButton {
    pub model_path: String,
}

// Creates the menu
pub fn spawn_building_ui(
    mut commands: Commands,
) {
    
    // Panel with buttons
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
        // Heading for the object type
        parent.spawn(TextBundle::from_section(
            "Object type:",
            TextStyle {
                font_size: 18.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        // Buttons for the object type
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
                "Building",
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
                "Road",
                TextStyle {
                    font_size: 12.0,
                    color: Color::WHITE,
                    ..default()
                },
            ));
        });
        
        // Separator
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
        
        // Heading for the categories (folders)
        parent.spawn(TextBundle::from_section(
            "Choose a category:",
            TextStyle {
                font_size: 18.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        // Buttons for the categories (filled in from the available folders)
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
        
        // Separator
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
        
        // Heading for the models
        parent.spawn(TextBundle::from_section(
            "Choose a model:",
            TextStyle {
                font_size: 18.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        // Scrollable container for the models (filled in from the selected category)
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

// Container for the list of models
#[derive(Component)]
pub struct ModelListContainer;

// Creates the category buttons at startup (only once)
pub fn init_categories(
    asset_loader: Res<BuildingAssetLoader>,
    mut commands: Commands,
    category_list_query: Query<Entity, With<CategoryListContainer>>,
    category_button_query: Query<Entity, With<CategoryButton>>,
) {
    // Only if the buttons do not exist yet
    if category_button_query.is_empty() {
        if let Ok(container_entity) = category_list_query.get_single() {
            let categories = asset_loader.get_categories();
            println!("📁 Loaded {} categories: {:?}", categories.len(), categories);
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

// Handles clicks on the category buttons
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
            selected_type.model_path = None;  // Changing the category resets the model
            
            // Update the list of models
            if let Ok(container_entity) = model_list_query.get_single() {
                // Remove the old buttons
                commands.entity(container_entity).despawn_descendants();
                
                // Add buttons for the models in this category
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
            
            println!("🏢 Selected category: {}", category_button.category);
        }
    }
}

// Handles clicks on the model buttons
pub fn handle_model_button_clicks(
    mut interaction_query: Query<(&Interaction, &ModelButton), (Changed<Interaction>, With<Button>)>,
    mut selected_type: ResMut<SelectedBuildingType>,
) {
    for (interaction, model_button) in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            selected_type.model_path = Some(model_button.model_path.clone());
            selected_type.name = model_button.model_path.split('/').last().unwrap_or(&model_button.model_path).to_string();
            println!("🏗️ Selected model: {} (path: {})", selected_type.name, model_button.model_path);
        }
    }
}

// Updates the look of the model buttons
pub fn update_model_button_styles(
    mut button_query: Query<(&ModelButton, &mut BackgroundColor), With<Button>>,
    selected_type: Res<SelectedBuildingType>,
) {
    for (model_button, mut background_color) in button_query.iter_mut() {
        // Highlight the selected model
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

// Updates the look of the category buttons
pub fn update_category_button_styles(
    mut button_query: Query<(&CategoryButton, &mut BackgroundColor), With<Button>>,
    selected_type: Res<SelectedBuildingType>,
) {
    for (category_button, mut background_color) in button_query.iter_mut() {
        // Highlight the selected category (lighter)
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

// Handles clicks on the object type buttons
pub fn handle_placement_type_button_clicks(
    mut interaction_query: Query<(&Interaction, &PlacementTypeButton), (Changed<Interaction>, With<Button>)>,
    mut selected_placement_type: ResMut<SelectedPlacementType>,
) {
    for (interaction, type_button) in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            selected_placement_type.placement_type = type_button.placement_type;
            let type_name = match type_button.placement_type {
                PlacementType::Building => "Building",
                PlacementType::Road => "Road",
            };
            println!("📦 Selected type: {}", type_name);
        }
    }
}

// Updates the look of the object type buttons
pub fn update_placement_type_button_styles(
    mut button_query: Query<(&PlacementTypeButton, &mut BackgroundColor), With<Button>>,
    selected_placement_type: Res<SelectedPlacementType>,
) {
    for (type_button, mut background_color) in button_query.iter_mut() {
        // Highlight the selected type (lighter)
        if type_button.placement_type == selected_placement_type.placement_type {
            *background_color = BackgroundColor(Color::rgb(0.5, 0.5, 0.5));
        } else {
            *background_color = BackgroundColor(Color::rgb(0.3, 0.3, 0.3));
        }
    }
}


