# RTS Game - Renaissance City Builder

Real-time strategy hra postavená v Rustu pomocí [Bevy](https://bevyengine.org/) game engine. Stavte město v renesančním stylu, spravujte občany a sledujte, jak se vaše město rozvíjí v průběhu času.

## 🎮 Funkce

### Kamera
- **Pohyb**: WASD nebo šipky pro pohyb kamery
- **Rotace**: Rotace kamery pomocí myši
- **Zoom**: Přiblížení/oddálení kolečkem myši
- **Drag**: Tažení kamery pomocí myši

### Budovy
- **Tři kategorie budov**:
  - 🏠 **Občanské domy** (`citizen_house`) - obydlí pro obyčejné občany
  - 🏰 **Zámky** (`castle`) - sídla pro šlechtu a dvořany
  - ⛪ **Kostely** (`church`) - náboženské stavby s kněžími

### Občané
- Každá budova automaticky spawnuje občany
- Občané mají jména, pohlaví a jsou přiřazeni ke konkrétním budovám
- Občané se pohybují po světě

### Systém času
- Herní čas s ročními obdobími
- Dynamické osvětlení a barva oblohy podle denní doby
- Sluneční světlo se mění v průběhu dne

### UI
- Grafické rozhraní pro výběr kategorií budov
- Výběr konkrétních modelů budov
- Zobrazení aktuálního času
- Preview budov před umístěním

## 🚀 Instalace a spuštění

### Požadavky
- [Rust](https://www.rust-lang.org/) (doporučeno nejnovější verze)
- Cargo (součást Rust toolchainu)

### Spuštění

```bash
# Klonování repozitáře
git clone https://github.com/jsonWalker1/Rust-Game.git
cd Rust-Game

# Spuštění hry (debug verze)
cargo run

# Nebo release verze (rychlejší)
cargo run --release
```

## 📁 Struktura projektu

```
RTS_game/
├── src/
│   ├── main.rs              # Hlavní vstupní bod
│   ├── player.rs            # Hráčské systémy
│   ├── camera/              # Systém kamery
│   │   ├── movement.rs      # Pohyb kamery
│   │   ├── rotation.rs      # Rotace kamery
│   │   ├── zoom.rs          # Zoom kamery
│   │   └── ...
│   └── world/               # Herní svět
│       ├── buildings.rs     # Správa budov
│       ├── people.rs        # Správa občanů
│       ├── terrain.rs       # Terén
│       ├── lighting.rs      # Osvětlení
│       ├── time/            # Časový systém
│       └── ui/              # Uživatelské rozhraní
├── assets/                  # Herní assety
│   ├── citizen_house/       # Modely občanských domů
│   ├── castle/              # Modely zámků
│   └── church/              # Modely kostelů
└── Cargo.toml               # Rust konfigurace
```

## 🎯 Ovládání

- **WASD / Šipky**: Pohyb kamery
- **Myš (drag)**: Tažení kamery
- **Kolečko myši**: Zoom
- **R**: Rotace modelu budovy před umístěním
- **Kliknutí**: Umístění budovy na grid

## 🛠️ Technologie

- **Rust**: Programovací jazyk
- **Bevy 0.12**: Game engine
- **GLB modely**: 3D modely budov a postav

## 📝 Poznámky

Projekt je ve vývoji. Některé funkce mohou být nedokončené nebo obsahovat varování při kompilaci.

## 📄 Licence

Tento projekt je open source.

