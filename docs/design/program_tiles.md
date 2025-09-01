# Program/File Tiles — Design

Goal
----
Represent external programs and files as first‑class spatial tiles on the map. Clicking a tile launches the program or opens the file with its OS‑associated handler. Tiles live at world coordinates and persist across sessions.

Scope (MVP)
-----------
- Program tiles: executable path, args, label, optional icon, world position.
- File tiles: file path, label (basename), type‑based color/icon, world position.
- Launch/open on click using platform defaults (Windows/macOS/Linux).
- Create via UI (egui dialog) and via WS/file commands.
- Persist to snapshot and standalone tiles file.

Data Model
----------
- Components
  - `ProgramTile { path: PathBuf, args: Vec<String>, label: String }`
  - `FileTile { path: PathBuf, label: String }`
  - `WorldPos(IVec2)` (reuse)
  - `TileId(u64)` unique id for move/delete via commands
  - `DirtyFlag(bool)` if we render textures/icons later

Systems
-------
- Creation
  - UI: “Add Program/File…” (egui + `rfd`) spawns a tile at camera center.
  - WS/file commands: `create_program_tile`, `create_file_tile`, `move_tile`, `delete_tile`.
- Interaction
  - On click: program → `Command::new(path).args(args).spawn()`, file → open with default app (`open::that` or platform‑specific).
  - Optional: reveal in Explorer/Finder (Windows `explorer /select,`, macOS `open -R`, Linux `xdg-open` parent).
- Rendering
  - MVP: colored rectangles with labels; later, add icons (Windows: shell extract; macOS/Linux: theme icons) and texture caching.
- Persistence
  - Include tiles in world snapshots (bincode + zstd) and also save a `tiles.ron` for quick restart without full world loads.
  - On load: despawn existing tiles; spawn from snapshot/tiles file.

Commands (JSON / WS)
--------------------
- `create_program_tile { path, args?, label?, drop?: "center"|{x,y} }`
- `create_file_tile { path, label?, drop?: "center"|{x,y} }`
- `move_tile { id, x, y }`
- `delete_tile { id }`
- Reply (WS): `{ ok: true, id }` on create to allow clients to track and move/delete later.

Cross‑Platform Notes
--------------------
- Launching: use `std::process::Command` for executables; `open::that` for files with default app.
- Reveal in file manager: Windows/macOS standard; on Linux prefer `xdg-open` parent or DE‑specific `--select` where available.

Future Work
-----------
- Live window tiles (Windows): DWM thumbnails bound to tile rects; focus on click.
- Drag‑drop tile placement and movement in‑map.
- Region boards and snapping; “Pin to region” via commands.
- Security model for executing external processes; explicit allowlists.

