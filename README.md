# Map OS

High‑performance, chunked cellular‑automata (CA) sandbox. This repo contains both the original Python prototype and the Rust/Bevy implementation aimed at scalable, deterministic, and debuggable infinite maps.

## Overview
- Python Prototype: initial concept and rules exploration in a self‑contained script. See `pixel_substrate_engine.py`.
- Bevy Application (Rust): main implementation with chunking, halo stitching, parallel CA, HUD, debug gizmos, and settings persistence. See `map_os_bevy/`.

## Getting Started
- Bevy app instructions, features, controls, and CLI overrides:
  - ./map_os_bevy/README.md
- Quick run:
  - `cd map_os_bevy && cargo run`
  - Optional logs: `RUST_LOG=info cargo run`
  - Optional seed override: `cargo run -- --seed 12345`

## Roadmap
- Project milestones and task backlog:
  - ./ROADMAP.md
  - VS Code on the Infinite Map: ./docs/roadmap/vscode_on_map.md

## Repository Layout
- `pixel_substrate_engine.py` — Python prototype of the pixel substrate engine
- `map_os_bevy/` — Bevy application (Rust)
- `ROADMAP.md` — Living roadmap and backlog

## Contributing
- Propose updates by opening issues/PRs against items in `ROADMAP.md`.
- Keep changes focused; add notes to the roadmap when scope evolves.

## What's Next
- Current focus: complete Milestone 1 from the roadmap by adding basic save/load for visible chunks.
  - Serialize visible chunk state to disk (e.g., bincode + zstd)
  - Load and restore world state on startup
  - Keep the format versioned to allow future evolution
