AR Commands

Schema (JSON over WebSocket)
- set_ar_transform
  - { "command": "set_ar_transform", "transform": { "version": <u32>, "anchor_id": <string?>, "enu_origin": [Ex,Ny,Uz], "map_origin_xy": [x,y], "yaw_deg": <f32>, "scale_map_per_meter": <f32>, "updated_at": <string?> } }
  - Ack: { "ok": true, "version": <u32> }

- get_ar_transform
  - { "command": "get_ar_transform" }
  - Reply: { "ok": true, "transform": { ... } } | { "ok": false, "error": "no_transform" }

- create_marker (with optional ENU space)
  - Map space: { "command": "create_marker", "drop": "center"|"at", "x"?: <f32>, "y"?: <f32>, "label": <string> }
  - ENU space: { "command": "create_marker", "space": "enu", "position": [E,N,U], "label": <string> }

- move_marker (with optional ENU space)
  - Map space: { "command": "move_marker", "id": <u64>, "x": <f32>, "y": <f32> }
  - ENU space: { "command": "move_marker", "id": <u64>, "space": "enu", "position": [E,N,U] }

- ar_focus (optional stream hint)
  - { "command": "ar_focus", "center": { "space": "enu"|"map", "position": [..] }, "radius_meters"?: <f32>, "radius_map"?: <f32> }

- ar_select (selection event)
  - { "command": "ar_select", "id": <u64> }

- create_program_tile_geo (place program by GPS)
  - { "command": "create_program_tile_geo", "path": <string>, "args"?: [<string>], "label"?: <string>, "geo": { "lat": <f64>, "lng": <f64>, "alt"?: <f64> } }
  - Reply: { "ok": true, "id": <u64> } or { "ok": false, "error": "no_transform" }

- create_file_tile_geo (place file by GPS)
  - { "command": "create_file_tile_geo", "path": <string>, "label"?: <string>, "geo": { "lat": <f64>, "lng": <f64>, "alt"?: <f64> } }
  - Reply: { "ok": true, "id": <u64> } or { "ok": false, "error": "no_transform" }

- move_tile_geo (move existing tile to GPS)
  - { "command": "move_tile_geo", "id": <u64>, "geo": { "lat": <f64>, "lng": <f64>, "alt"?: <f64> } }
  - Reply: { "ok": true, "id": <u64> } or errors: "tile_not_found" | "no_transform"

Notes
- ENU paths require a current ArTransform; otherwise return a structured error over WS.
- The offline test helper apply_command_value accepts ENU but falls back to E→x, N→y if transform isn’t accessible.
