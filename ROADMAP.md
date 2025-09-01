# Map OS Roadmap

This living roadmap captures priorities, milestones, and a task backlog for Map OS. Iterate on it as we build; use it to create issues/tasks and track scope changes.

## Near-Term (1–2 Weeks)
- Core Rules: Port full Python hex state machine patterns and CA variants into dedicated systems; keep immutables enforced.
- Determinism: Per-chunk seeded RNG; pause/step/time-scale controls for reproducible runs.
- Borders: Add per-chunk halo/ghost rows to eliminate cross-query neighbor reads and reduce allocations.
- Debug HUD: Show hex/frame counters, chunk coords, FPS/TPS, visible chunk count.
- Visual Aids: Chunk boundary grid, origin marker, toggle overlays; palette editor UI with live reload.

## Rendering & UX
- Camera/Zoom: Smooth pan/zoom, world-to-screen readout, snap-to-chunk.
- Tile Picking: Click-to-inspect cell/chunk; paint tools for seeding patterns.
- Palettes: Multiple palettes with interpolation; rule-based palette mapping for cell states.
- Layers: Optional vector overlay for annotations (paths, POIs).

## Performance
- CPU Path: Parallelize evolution per chunk; bitset/bitpack live state; fixed buffers to avoid copies.
- GPU Path: Prototype compute-shader CA via wgpu; writeback to textures; benchmark CPU vs GPU crossover.
- Memory: LRU chunk cache sizing; pooled buffers; avoid per-frame allocations.
- Profiling: Bevy diagnostics, Tracy, and criterion benches for CA, rendering, streaming.

## Streaming & Persistence
- Save/Load: Versioned chunk format (bincode + zstd), async IO, world metadata (seed, rules).
- Cohort Eviction: Background save on eviction; prefetch along camera velocity.
- Snapshots: Periodic world checkpoints; crash-safe resume.
- Map Seeds: Deterministic world generation keyed by global seed + chunk id.

## Testing & CI
- Unit Tests: Neighbor stitching, halo correctness, immut enforcement, rule transitions.
- Property Tests: CA invariants (e.g., empty stays empty, immutables persist).
- Benches: Per-chunk step time across sizes/LODs; streaming scenarios; palette-render cost.
- CI: GitHub Actions (fmt, clippy, test, benches smoke), release artifacts.

## Extensibility
- Rule Plugins: Trait-based rules with config (RON/TOML) to compose state machines and CA steps.
- Scripting: Optional Rhai/Lua for custom paint/evolution hooks (sandboxed).
- WASM Target: Bevy web build; UI for controls/palette; save to IndexedDB.
- Interop: Export/import snapshots; simple Python bridge for offline analysis.

## Milestones
- Milestone 1
  - Deterministic CA with halos and immutable mask
  - Minimal HUD (counters, FPS/TPS, chunk stats)
  - Basic save/load for visible chunks
- Milestone 2
  - Parallel CA (CPU) + palette editor
  - LRU streaming, prefetch/evict policies
  - Tests/CI: unit, property, benches
- Milestone 3
  - GPU CA prototype + WASM demo
  - Docs and examples (rulesets, palettes, seeds)

## Task Backlog (Working List)
- [ ] Add halo rows around chunks and rework neighbor reads to use halos.
- [ ] Deterministic per-chunk RNG and global seed; add time controls (pause/step/scale).
- [ ] HUD with hex counter, frame count, FPS/TPS, visible chunk count.
- [ ] Chunk boundary overlay, origin marker, toggleable grid.
- [ ] Palette editor UI + hot-reload; bind palette indices to semantic states.
- [ ] Parallelize CA per chunk (thread pool) and measure scaling.
- [ ] Implement LRU cache for chunk entities + async save on eviction.
- [ ] Add snapshotting and resume; define on-disk format (bincode+zstd).
- [ ] Add tests for border stitching and immut enforcement; property tests for invariants.
- [ ] Benchmarks for CA step, palette rendering, and streaming path.
- [ ] Prototype compute-shader CA; compare CPU vs GPU and add a toggle.
- [ ] WASM build (web demo) with basic controls and persistence to IndexedDB.

## Contributing & Updating
- Keep this file focused on intent and outcomes; link detailed specs in `/docs/` when they grow large.
- When adding tasks, prefer small, verifiable items; group into milestones as needed.
- Record decisions/assumptions inline to reduce churn and keep the plan executable.
