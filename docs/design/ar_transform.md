AR Transform (ENU ↔ Map)

Overview
- Purpose: Convert AR client ENU coordinates (meters) to Map OS world coordinates (map units) and back.
- Frames:
  - ENU: East, North, Up around an anchor origin in AR space (meters).
  - Map: 2D world coordinates used by Bevy systems (x,y in map units; z unused).

Model
- Resource: ArTransform
  - version: u32 — monotonic transform version for re-anchors.
  - anchor_id: string? — AR platform’s anchor identifier.
  - enu_origin: [Ex,Ny,Uz] — anchor origin in meters.
  - map_origin_xy: [x,y] — corresponding origin in map units.
  - yaw_deg: f32 — rotation from ENU XY to map XY (degrees around Up).
  - scale_map_per_meter: f32 — map units per meter.
  - updated_at: ISO8601? — timestamp for diagnostics.

Math
- Input e = [E,N] meters in ENU around enu_origin.
- Output m = R2(theta) · e · s + t, where:
  - theta = yaw_deg in radians
  - s = scale_map_per_meter
  - t = map_origin_xy
  - R2(theta) = [[cos -sin],[sin cos]]

Notes
- Client may pre-convert ENU→map for latency-sensitive actions.
- Server-side ENU handling requires ArTransform to be set; otherwise return an error to client (in WS path). The test helper falls back to using E→x, N→y when transform is not present.

