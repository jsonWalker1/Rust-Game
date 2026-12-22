# Rust-Game

A 3D city builder with a Renaissance theme, written in Rust with the [Bevy](https://bevyengine.org/) engine.

**Stack:** Rust (2024 edition), Bevy 0.12 · **Status:** in development

## What it is

You place houses, castles and churches on a grid. Each building brings its own citizens, who have names and walk around the city.

## Why I built it

To learn Rust on something bigger than small exercises, and to have fun with it.

## How it works

| Part | What it does |
|---|---|
| `src/camera` | Movement, rotation, zoom, drag, map limits |
| `src/world` | Grid, buildings, preview, roads, citizens, lighting, UI |
| `src/world/time` | Game clock and seasons |

Light and sky colour follow the time of day.

## Run it

```bash
cargo run --release
```

The first build takes a while. 3D models are not in the repository because of their size, so a fresh clone has no models in `assets/`.

| Control | Action |
|---|---|
| WASD or arrows | Move the camera |
| Mouse drag | Drag the camera |
| Mouse wheel | Zoom |
| R | Rotate a building before placing it |
| Click | Place a building |

## Status and limits

- The code compiles. Some features are unfinished.
- There are no automated tests and no saved games.

## What I learned

- Splitting a larger Rust project into modules
- Bevy's way of working with entities, components and systems
- Keeping camera, time and world logic apart
