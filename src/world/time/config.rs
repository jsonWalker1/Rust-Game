// Time settings (Cities: Skylines style)
use bevy::prelude::*;

// Starting time (24-hour format)
pub const START_HOUR: u32 = 6;  // The game starts at 6:00 in the morning
pub const START_MINUTE: u32 = 0;

// Speed of time, Cities: Skylines style
// Minutes of game time per second of real time
// 
// Cities: Skylines: 1 day (24 hours) = about 10-15 minutes of real time
// Example:
//   - 1 day = 24 hours = 1440 minutes of game time
//   - 1 day = 12 minutes of real time = 720 seconds
//   - MINUTES_PER_SECOND = 1440 / 720 = 2.0 minutes of game time per second
//
// Speed options:
//   - 1.0 = 1 day in 24 minutes of real time (slow)
//   - 2.0 = 1 day in 12 minutes of real time (Cities: Skylines default)
//   - 3.0 = 1 day in 8 minutes of real time (faster)
//   - 4.0 = 1 day in 6 minutes of real time (very fast)
pub const MINUTES_PER_SECOND: f32 = 2.0;  // 1 day in 12 minutes of real time

// Colours of the clock in the UI
pub const TIME_TEXT_COLOR: Color = Color::rgb(1.0, 1.0, 1.0);  // White
pub const TIME_TEXT_SIZE: f32 = 24.0;  // Font size

// Position of the clock
pub const TIME_UI_TOP: f32 = 10.0;
pub const TIME_UI_RIGHT: f32 = 10.0;

// Seasons, Cities: Skylines style
// How many days one season takes
// In Cities: Skylines a season usually takes several days
pub const DAYS_PER_SEASON: u32 = 3;  // Every season takes 3 days

// Starting season (0 = spring, 1 = summer, 2 = autumn, 3 = winter)
pub const START_SEASON: u32 = 0;  // The game starts in spring

