# map_os_bevy

High‑performance, chunked cellular‑automata (CA) sandbox built on Bevy. Features deterministic generation, halo‑based border stitching, parallel CA updates, HUD + debug gizmos, and persistent settings.

## Prerequisites (Windows)
- Install Rust toolchain (includes `cargo`): https://www.rust-lang.org/tools/install
- Install Visual Studio Build Tools (MSVC toolchain) with:
  - "Desktop development with C++" workload
  - Windows 10/11 SDK
  - Download: https://visualstudio.microsoft.com/visual-cpp-build-tools/

After installation, open a new terminal so the PATH updates.

## Run
```
cd map_os_bevy
cargo run
```

Use `RUST_LOG=info` to see more runtime details:
```
RUST_LOG=info cargo run        # PowerShell: $env:RUST_LOG='info'; cargo run
```

## CLI Overrides
- `--seed <u64>`: overrides `settings.ron` world seed for deterministic runs.

Examples:
```
cargo run -- --seed 12345
RUST_LOG=info cargo run -- --seed 42
```

## Controls
- Arrow keys: pan camera
- P: pause/resume simulation
- S: single‑step one fixed tick (while paused)
- G: toggle chunk grid overlay
- O: toggle origin marker
- F2: toggle palette editor (egui window)
- Inspector (bevy‑inspector‑egui): open/hide with its default toggle key (varies by platform)

## Features (current)
- Chunked CA world with 128×128 tiles per chunk
- Halo/ghost rows for border stitching across chunks
- Parallel CA step across chunks (B3/S23 by default), immutable mask support
- Deterministic per‑chunk seeding (global seed + chunk id)
- HUD: hex/frame counters, FPS/TPS, visible chunk count
- Debug gizmos: origin marker + chunk boundaries (toggleable)
- Persistent settings via `settings.ron`
- Live palette editor (add/remove/edit colors, import/export RON)

## Settings
Settings are read on startup and saved on exit to `settings.ron` in the project root.

Fields:
- `world_seed: u64` — global deterministic seed
- `show_chunk_grid: bool` — default visibility for grid overlay
- `show_origin_marker: bool` — default visibility for origin marker

CLI `--seed` overrides the file for that run (the file is not rewritten with the override).

Palette files: the editor can import/export a palette RON file (e.g., `palette.ron`) in the project root. Changes apply immediately to all chunks.

## Troubleshooting
- MSVC not found: ensure Visual Studio Build Tools “Desktop development with C++” + Windows SDK are installed, then restart the terminal.
- Logging too quiet: set `RUST_LOG=info` (or `debug/trace`) as shown above.
- Fonts for HUD: if Bevy logs missing font warnings, add a TTF to your assets and point the HUD to it, or use the default Bevy font setup for text.

## Roadmap
See `../ROADMAP.md` for milestones and task backlog (halos, deterministic runs, HUD, streaming/persistence, GPU CA prototype, WASM target, etc.).

## Unity AR + Earth (Optional)
- Renderer: Unity + AR Foundation + ARCore Extensions (for Geospatial) and/or Cesium for Unity (Google Photorealistic 3D Tiles).
- Coordinate contract: Unity computes AR transform and sends `set_ar_transform`; commands can use `space:"enu"` or GPS via `*_geo`.

### WebSocket Commands (geo)
- Create program at GPS: `{ "command":"create_program_tile_geo", "path":"notepad.exe", "label":"My App", "geo": { "lat": 37.7749, "lng": -122.4194 } }`
- Create file at GPS: `{ "command":"create_file_tile_geo", "path":"document.pdf", "label":"Doc", "geo": { "lat": 40.7128, "lng": -74.0060 } }`
- Move tile to GPS: `{ "command":"move_tile_geo", "id": 1, "geo": { "lat": 34.0522, "lng": -118.2437 } }`

Notes:
- Geo commands require an active `ArTransform`; server replies `{ ok:false, error:"no_transform" }` if missing.
- For globe rendering, use Cesium’s georeference to place quads at lat/lng/alt; for AR, align ARCore Earth anchor and send `set_ar_transform`.
