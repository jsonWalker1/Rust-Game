// Konfigurace času (Cities: Skylines styl)
use bevy::prelude::*;

// Počáteční čas (24 hodinový formát)
pub const START_HOUR: u32 = 6;  // Začínáme v 6:00 ráno
pub const START_MINUTE: u32 = 0;

// Rychlost času - Cities: Skylines styl
// Kolik minut herního času uběhne za 1 sekundu reálného času
// 
// Cities: Skylines: 1 den (24 hodin) = cca 10-15 minut reálného času
// Příklad výpočtu:
//   - 1 den = 24 hodin = 1440 minut herního času
//   - 1 den = 12 minut reálného času = 720 sekund
//   - MINUTES_PER_SECOND = 1440 / 720 = 2.0 minut herního času za sekundu
//
// Nastavení rychlosti:
//   - 1.0 = 1 den za 24 minut reálného času (pomalé)
//   - 2.0 = 1 den za 12 minut reálného času (standardní Cities: Skylines)
//   - 3.0 = 1 den za 8 minut reálného času (rychlejší)
//   - 4.0 = 1 den za 6 minut reálného času (velmi rychlé)
pub const MINUTES_PER_SECOND: f32 = 2.0;  // 1 den za 12 minut reálného času (Cities: Skylines styl)

// Barvy pro zobrazení času v UI
pub const TIME_TEXT_COLOR: Color = Color::rgb(1.0, 1.0, 1.0);  // Bílá
pub const TIME_TEXT_SIZE: f32 = 24.0;  // Velikost písma

// Pozice časového UI
pub const TIME_UI_TOP: f32 = 10.0;
pub const TIME_UI_RIGHT: f32 = 10.0;

// Roční období - Cities: Skylines styl
// Kolik dní trvá jedno roční období
// V Cities: Skylines obvykle každé roční období trvá několik dní
pub const DAYS_PER_SEASON: u32 = 3;  // Každé roční období trvá 3 dny

// Počáteční roční období (0 = Jaro, 1 = Léto, 2 = Podzim, 3 = Zima)
pub const START_SEASON: u32 = 0;  // Začínáme na jaře

