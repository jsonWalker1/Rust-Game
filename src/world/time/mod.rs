use bevy::prelude::*;

// Modul pro konfiguraci
mod config;
use config::*;

// Enum pro roční období
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Spring,  // Jaro
    Summer,  // Léto
    Autumn,  // Podzim
    Winter,  // Zima
}

impl Season {
    pub fn name(&self) -> &'static str {
        match self {
            Season::Spring => "Jaro",
            Season::Summer => "Léto",
            Season::Autumn => "Podzim",
            Season::Winter => "Zima",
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
    
    // Převod z indexu (0-3) na roční období
    pub fn from_index(index: u32) -> Self {
        match index % 4 {
            0 => Season::Spring,
            1 => Season::Summer,
            2 => Season::Autumn,
            3 => Season::Winter,
            _ => Season::Spring,  // Fallback (nemělo by se stát)
        }
    }
    
    // Převod ročního období na index (0-3)
    pub fn to_index(&self) -> u32 {
        match self {
            Season::Spring => 0,
            Season::Summer => 1,
            Season::Autumn => 2,
            Season::Winter => 3,
        }
    }
}

// Resource pro uložení herního času
#[derive(Resource)]
pub struct GameTime {
    pub hour: u32,      // 0-23
    pub minute: u32,   // 0-59
    pub total_minutes: f32,  // Celkový počet minut od půlnoci (s desetinnými místy pro přesnost)
    pub day: u32,      // Den od začátku hry (0 = první den)
    pub season: Season,  // Aktuální roční období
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
    // Přidání minut k času
    pub fn add_minutes(&mut self, minutes: f32) {
        let old_day = self.day;
        
        // Přidáme minuty (i desetinné části)
        self.total_minutes += minutes;
        
        // Přepočet hodin a minut
        let total_minutes_int = self.total_minutes as u32;
        self.hour = (total_minutes_int / 60) % 24;
        self.minute = total_minutes_int % 60;
        
        // Přepočet dne (každých 24 hodin = 1 den)
        let new_day = total_minutes_int / (24 * 60);
        self.day = new_day;
        
        // Kontrola změny ročního období
        if new_day != old_day {
            self.update_season();
        }
    }
    
    // Aktualizace ročního období na základě dne
    fn update_season(&mut self) {
        // Každé roční období trvá DAYS_PER_SEASON dní
        let season_index = (self.day / DAYS_PER_SEASON) % 4;
        self.season = Season::from_index(season_index);
    }
    
    // Formátování času jako string (HH:MM)
    pub fn format(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
    
    // Získání času jako float (0.0 = půlnoc, 1.0 = další půlnoc)
    pub fn normalized(&self) -> f32 {
        self.total_minutes / (24.0 * 60.0)
    }
    
    // Kontrola, zda je den (6:00 - 22:00)
    pub fn is_day(&self) -> bool {
        self.hour >= 6 && self.hour < 22
    }
    
    // Kontrola, zda je noc (22:00 - 6:00)
    pub fn is_night(&self) -> bool {
        !self.is_day()
    }
    
    // Získání názvu ročního období s emoji
    pub fn season_display(&self) -> String {
        format!("{} {}", self.season.emoji(), self.season.name())
    }
}

// Komponenta pro UI text zobrazující čas
#[derive(Component)]
pub struct TimeDisplay;

// Systém pro aktualizaci herního času
pub fn update_game_time(
    mut game_time: ResMut<GameTime>,
    time: Res<Time>,
) {
    // Vypočítáme, kolik minut přidat na základě delta time a rychlosti času
    let minutes_to_add = time.delta_seconds() * MINUTES_PER_SECOND;
    game_time.add_minutes(minutes_to_add);
}

// Systém pro vytvoření UI zobrazujícího čas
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
        // Čas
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
        
        // Roční období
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

// Komponenta pro označení textu času
#[derive(Component)]
pub struct TimeText;

// Komponenta pro označení textu ročního období
#[derive(Component)]
pub struct SeasonText;

// Systém pro aktualizaci textu času v UI
pub fn update_time_display(
    game_time: Res<GameTime>,
    mut time_text_query: Query<&mut Text, (With<TimeText>, Without<SeasonText>)>,
    mut season_text_query: Query<&mut Text, (With<SeasonText>, Without<TimeText>)>,
) {
    // Aktualizujeme vždy, protože čas se mění každý frame
    // Aktualizace času
    let time_string = game_time.format();
    for mut text in time_text_query.iter_mut() {
        if !text.sections.is_empty() {
            text.sections[0].value = time_string.clone();
        }
    }
    
    // Aktualizace ročního období (pouze pokud se změnilo)
    if game_time.is_changed() {
        let season_string = game_time.season_display();
        for mut text in season_text_query.iter_mut() {
            if !text.sections.is_empty() {
                text.sections[0].value = season_string.clone();
            }
        }
    }
}

