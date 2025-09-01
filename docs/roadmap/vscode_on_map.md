# VS Code On The Infinite Map — Roadmap

This roadmap takes the current Map OS foundation (WS bridge, markers, hot-reload, persistence) and turns VS Code into a first-class citizen “running on the map”. It progresses from a practical, cross-platform MVP to live window tiles on Windows, and two-way workflows.

## Milestone 1 — Represent & Control (Cross-Platform MVP)
- Launch tiles: Program/file tiles with `path`, `args`, `label`, `world_pos`; click to launch/open via OS defaults.
- VS Code tile: Special case launcher for VS Code (`code`/`code.exe`), with file/folder arg support.
- Bridge acks: WS replies `{ ok: true, id }` on create so the client (VS Code extension) can track and manipulate tiles.
- Commands v1: `create_program_tile`, `create_file_tile`, `move_tile`, `delete_tile`; support `drop: "center"|{x,y}`.
- Extension UX: Add commands — “Pin at Center/Here”, “Move Tile…”, “Delete Tile…”, settings for host/port/drop mode.
- Persistence: Include tiles in snapshot and a `tiles.ron` (versioned); restore on startup.
- Acceptance: From VS Code, pin Code + files; open/focus these apps; move/delete tiles; restart and restore layout.

## Milestone 2 — Live VS Code Windows (Windows)
- DWM thumbnails: Register per-window thumbnails; update destination rect each frame to follow world?screen transform.
- Focus control: Click tile ? `SetForegroundWindow(hwnd)`; reliably focus VS Code.
- PID?HWND binding: Track spawned PIDs, resolve main HWND (EnumWindows), handle restarts/multiple windows.
- Resilience: Rebind thumbnails on close/open; handle multiple workspaces.
- Fallback: If DWM not available, show static icon/label tile.
- Acceptance: VS Code renders as a live preview tile; dragging/zooming the map repositions the preview; click focuses the window.

## Milestone 3 — Two-Way + Cross-Platform
- Outbound events: Map ? VS Code (WS) events — `{event:"selected", id}`, `{event:"opened", path}`, etc.
- Editor actions: VS Code extension can open files/locations on map selections (`code --goto` or VS Code API).
- macOS preview: Periodic CGWindowListImage snapshots; approximate parity with Windows flow.
- Linux preview: Best-effort by DE; fallback to icon/label; document support matrix.
- Regions & snapping: Region boards; snap/dock tiles; “Pin to region” commands.
- Acceptance: Bi-directional loop between map and editor across OSes with graceful fallbacks.

## Supporting Work (All Milestones)
- Persistence & schema: Versioned commands/events (`version: 1`), `tiles.ron` and snapshots include tiles; provide migrations.
- Tests: Halo/immut (existing), command handlers, tile persistence, snapshot round-trip, PID/HWND binding (Windows).
- Packaging: Map OS binary + extension packaging; config for WS host/port; CLI flags for dev/test.
- Security: Allowlist program spawns; warn on unknown paths; require explicit user consent for executing external processes.

## Command Schema v1 (JSON)
- `create_program_tile { path, args?, label?, drop?: "center"|{x,y} }`
- `create_file_tile { path, label?, drop?: "center"|{x,y} }`
- `move_tile { id, x, y }`
- `delete_tile { id }`
- Replies: `{ ok: true, id }` on create; errors as `{ ok:false, error }`

## Immediate Next Actions
- Implement WS acks on create; update the VS Code extension to track returned IDs.
- Add `create_program_tile` (VS Code) and `create_file_tile`; persist tiles in `tiles.ron` + snapshot.
- Add “Pin at Center/Here”, “Move Tile…”, “Delete Tile…” commands in the extension.
- Spike Windows DWM registration for one VS Code window; compute rect mapping (world?screen ? DWM thumbnail dest).
