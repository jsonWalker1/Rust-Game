use bevy::prelude::*;

// Settings
mod config;
use config::*;

// Seasons
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub fn name(&self) -> &'static str {
        match self {
            Season::Spring => "Spring",
            Season::Summer => "Summer",
            Season::Autumn => "Autumn",
            Season::Winter => "Winter",
        }
    }
    
    pub fn emoji(&self) -> &'static str {
        match self {
            Season::Spring => "🌸",
            Season::Summer => "☀️",
            Season::Autumn => "🍂",
            Season::Winter => "❄️",
        }
    }
    
    // Index (0-3) -> season
    pub fn from_index(index: u32) -> Self {
        match index % 4 {
            0 => Season::Spring,
            1 => Season::Summer,
            2 => Season::Autumn,
            3 => Season::Winter,
            _ => Season::Spring,  // Fallback (should not happen)
        }
    }
    
    // Season -> index (0-3)
    pub fn to_index(&self) -> u32 {
        match self {
            Season::Spring => 0,
            Season::Summer => 1,
            Season::Autumn => 2,
            Season::Winter => 3,
        }
    }
}

// Game time
#[derive(Resource)]
pub struct GameTime {
    pub hour: u32,      // 0-23
    pub minute: u32,   // 0-59
    pub total_minutes: f32,  // Minutes since midnight, with decimals for accuracy
    pub day: u32,      // Day since the start of the game (0 = first day)
    pub season: Season,  // Current season
}

impl Default for GameTime {
    fn default() -> Self {
        Self {
            hour: START_HOUR,
            minute: START_MINUTE,
            total_minutes: (START_HOUR * 60 + START_MINUTE) as f32,
            day: 0,
            season: Season::from_index(START_SEASON),
        }
    }
}

impl GameTime {
    // Adds minutes to the time
    pub fn add_minutes(&mut self, minutes: f32) {
        let old_day = self.day;
        
        // Add the minutes, including the decimal part
        self.total_minutes += minutes;
        
        // Update hours and minutes
        let total_minutes_int = self.total_minutes as u32;
        self.hour = (total_minutes_int / 60) % 24;
        self.minute = total_minutes_int % 60;
        
        // Update the day (every 24 hours)
        let new_day = total_minutes_int / (24 * 60);
        self.day = new_day;
        
        // Did the season change?
        if new_day != old_day {
            self.update_season();
        }
    }
    
    // Updates the season from the day
    fn update_season(&mut self) {
        // Every season takes DAYS_PER_SEASON days
        let season_index = (self.day / DAYS_PER_SEASON) % 4;
        self.season = Season::from_index(season_index);
    }
    
    // Time as text (HH:MM)
    pub fn format(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
    
    // Time as a number (0.0 = midnight, 1.0 = next midnight)
    pub fn normalized(&self) -> f32 {
        self.total_minutes / (24.0 * 60.0)
    }
    
    // Is it day (6:00 - 22:00)?
    pub fn is_day(&self) -> bool {
        self.hour >= 6 && self.hour < 22
    }
    
    // Is it night (22:00 - 6:00)?
    pub fn is_night(&self) -> bool {
        !self.is_day()
    }
    
    // Name of the season with an emoji
    pub fn season_display(&self) -> String {
        format!("{} {}", self.season.emoji(), self.season.name())
    }
}

// Text that shows the time
#[derive(Component)]
pub struct TimeDisplay;

// Updates the game time
pub fn update_game_time(
    mut game_time: ResMut<GameTime>,
    time: Res<Time>,
) {
    // Minutes to add, from the delta time and the speed of time
    let minutes_to_add = time.delta_seconds() * MINUTES_PER_SECOND;
    game_time.add_minutes(minutes_to_add);
}

// Creates the clock in the UI
pub fn spawn_time_ui(
    mut commands: Commands,
) {
    commands.spawn((
        NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                top: Val::Px(TIME_UI_TOP),
                right: Val::Px(TIME_UI_RIGHT),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::rgba(0.1, 0.1, 0.1, 0.8)),
            ..default()
        },
        TimeDisplay,
    )).with_children(|parent| {
        // Time
        parent.spawn((
            TextBundle::from_section(
                "00:00",
                TextStyle {
                    font_size: TIME_TEXT_SIZE,
                    color: TIME_TEXT_COLOR,
                    ..default()
                },
            ),
            TimeText,
        ));
        
        // Season
        parent.spawn((
            TextBundle::from_section(
                "🌸 Jaro",
                TextStyle {
                    font_size: TIME_TEXT_SIZE * 0.7,
                    color: TIME_TEXT_COLOR,
                    ..default()
                },
            ),
            SeasonText,
        ));
    });
}

// Marks the time text
#[derive(Component)]
pub struct TimeText;

// Marks the season text
#[derive(Component)]
pub struct SeasonText;

// Updates the clock in the UI
pub fn update_time_display(
    game_time: Res<GameTime>,
    mut time_text_query: Query<&mut Text, (With<TimeText>, Without<SeasonText>)>,
    mut season_text_query: Query<&mut Text, (With<SeasonText>, Without<TimeText>)>,
) {
    // Always update, because the time changes every frame
    // Update the time
    let time_string = game_time.format();
    for mut text in time_text_query.iter_mut() {
        if !text.sections.is_empty() {
            text.sections[0].value = time_string.clone();
        }
    }
    
    // Update the season, only when it changed
    if game_time.is_changed() {
        let season_string = game_time.season_display();
        for mut text in season_text_query.iter_mut() {
            if !text.sections.is_empty() {
                text.sections[0].value = season_string.clone();
            }
        }
    }
}

