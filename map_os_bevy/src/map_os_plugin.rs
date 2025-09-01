pub use bevy::prelude::*;
pub use bevy::reflect::Reflect;
pub use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
pub use bevy::render::texture::ImageSampler;
pub use bevy::utils::ParallelIterator;
pub use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
pub use bevy_inspector_egui::quick::WorldInspectorPlugin;
pub use bevy_inspector_egui::egui;
pub use rand::{Rng, SeedableRng};
pub use rand_chacha::ChaCha8Rng;
pub use std::collections::HashMap;
pub use std::fs;
pub use std::path::PathBuf;
pub use serde::{Deserialize, Serialize};
pub use notify::{RecommendedWatcher, RecursiveMode, Watcher, EventKind};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
pub use serde_json::Value as JsonValue;
pub use std::net::TcpListener;
pub use std::thread;
pub use tungstenite::accept;
pub use tungstenite::Message;
pub use serde_json::json;

pub const CHUNK_SIZE: u32 = 128;

// === Components ===

#[derive(Component, Debug, Clone, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct MapMarker {
    pub id: u64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Reflect)]
pub enum TileType {
    Program,
    File,
}

#[derive(Component, Debug, Clone, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct Tile {
    pub id: u64,
    pub tile_type: TileType,
    pub path: String,
    pub args: Option<Vec<String>>,
    pub label: Option<String>,
    pub position: Vec2,
    pub geo_location: Option<GeoLocation>, // GPS coordinates if placed via geo commands
}

// === Basic Components/Resources used by tests and commands ===

#[derive(Component, Debug, Clone, Copy, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct WorldPos(pub IVec2);

#[derive(Component, Debug, Clone, Copy, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct DirtyFlag(pub bool);

#[derive(Resource, Default, Debug, Clone)]
pub struct CameraBounds {
    pub center: Vec2,
}

#[derive(Resource, Default, Debug, Clone, Serialize, Deserialize)]
pub struct MarkerIds {
    pub next_id: u64,
}

#[derive(Resource, Debug, Clone)]
pub struct SettingsFilePath(pub PathBuf);
#[derive(Resource, Debug, Clone)]
pub struct MarkerFilePath(pub PathBuf);
#[derive(Resource, Debug, Clone)]
pub struct WorldSnapshotFilePath(pub PathBuf);
#[derive(Resource, Debug, Clone)]
pub struct ArTransformFilePath(pub PathBuf);
#[derive(Resource, Debug, Clone)]
pub struct TileFilePath(pub PathBuf);

// === AR Transform (ENU ↔ Map) ===

#[derive(Resource, Debug, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Resource)]
pub struct ArTransform {
    pub version: u32,
    pub anchor_id: Option<String>,
    // Geographic location of the anchor
    pub anchor_lat_deg: Option<f64>,
    pub anchor_lon_deg: Option<f64>,
    pub anchor_alt_m: Option<f64>,
    // Unity-space and Map-space parameters
    pub enu_origin: Vec3,          // meters, Unity AR space origin
    pub map_origin_xy: Vec2,       // map units
    pub yaw_deg: f32,              // ENU→Map rotation about Up (+Z)
    pub scale_map_per_meter: f32,  // map units per meter
    pub updated_at: Option<String>,
}

impl ArTransform {
    pub fn enu_to_map_xy(&self, enu_xy_meters: Vec2) -> Vec2 {
        let theta = self.yaw_deg.to_radians();
        let (c, s) = (theta.cos(), theta.sin());
        // Rotate ENU into map frame
        let rx = enu_xy_meters.x * c - enu_xy_meters.y * s;
        let ry = enu_xy_meters.x * s + enu_xy_meters.y * c;
        // Scale and translate
        Vec2::new(
            rx * self.scale_map_per_meter + self.map_origin_xy.x,
            ry * self.scale_map_per_meter + self.map_origin_xy.y,
        )
    }
}

#[derive(Component, Debug, Clone, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct ChunkId {
    pub x: i32,
    pub y: i32,
}

// Removed duplicate WorldPos(Vec2); using IVec2 variant defined above

#[derive(Component, Debug, Clone, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct LodLevel(pub u32);

#[derive(Component, Debug, Clone, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct DirtyFlag(pub bool);

#[derive(Component, Debug, Clone, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct ChunkGrid {
    pub size: UVec2,
    pub cells: Vec<u8>,
    pub buffer: Vec<u8>,
    pub immut: Vec<u8>,
    pub halo_top: Vec<u8>,
    pub halo_bottom: Vec<u8>,
    pub halo_left: Vec<u8>,
    pub halo_right: Vec<u8>,
    pub halo_tl: u8,
    pub halo_tr: u8,
    pub halo_bl: u8,
    pub halo_br: u8,
}

// === Resources ===

#[derive(Default, Resource)]
pub struct ChunkCache {
    pub chunks: HashMap<ChunkId, Entity>,
}

#[derive(Default, Resource)]
pub struct CameraBounds {
    pub min: Vec2,
    pub max: Vec2,
    pub center: Vec2,
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct ColorPalette {
    pub colors: Vec<[f32; 4]>,
}

impl Default for ColorPalette {
    fn default() -> Self {
        Self {
            colors: vec![
                [0.0, 0.0, 0.0, 1.0], // Black
                [1.0, 1.0, 1.0, 1.0], // White
            ],
        }
    }
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct RulesConfig {
    pub rules: Vec<u8>,
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self {
            rules: vec![0, 0, 1, 1, 0, 0, 0, 0, 0], // Conway's Game of Life (B3/S23)
        }
    }
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct MapState {
    pub paused: bool,
    pub step: bool,
    pub time_scale: f32,
}

impl Default for MapState {
    fn default() -> Self {
        Self {
            paused: false,
            step: false,
            time_scale: 1.0,
        }
    }
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct WorldSeed(pub u64);

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct SettingsFilePath(pub PathBuf);

#[derive(Resource, Debug, Clone)]
pub struct MarkerFilePath(pub PathBuf);
#[derive(Resource, Debug, Clone)]
pub struct WorldSnapshotFilePath(pub PathBuf);

#[derive(Default, Resource)]
pub struct DebugVisuals {
    pub show_chunk_borders: bool,
    pub show_halos: bool,
}

#[derive(Default, Resource)]
pub struct SaveLoadTrigger {
    pub save: bool,
    pub load: bool,
}

#[derive(Default, Resource)]
pub struct PaletteEditorState {
    pub show_editor: bool,
}

#[derive(Default, Resource)]
pub struct FsReloadFlags {
    pub settings_changed: bool,
    pub palette_changed: bool,
    pub commands_changed: bool,
}

#[derive(Default, Resource)]
pub struct CommandsState {
    // Inbound JSON text from WS thread -> Bevy
    pub inbox: Option<Receiver<String>>,
    // Outbound WS messages from Bevy -> WS thread
    pub ws_sender: Option<Sender<Message>>,
    // Optional typed event stream
    pub event_sender: Option<Sender<MapOSEvent>>,
    pub subscribed_events: Vec<String>,
}

// Events that can be sent from Bevy to WebSocket clients
#[derive(Debug, Clone, Serialize)]
pub struct MapOSEvent {
    pub event: String,
    pub id: Option<u64>,
    pub position: Option<Vec2>,
    pub data: Option<JsonValue>,
    pub timestamp: Option<String>,
    pub version: Option<u32>,
}

#[derive(Default, Resource)]
pub struct MarkerIds {
    pub next_id: u64,
}

#[derive(Default, Resource)]
pub struct TileIds {
    pub next_id: u64,
}

// === Commands ===

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Command {
    CreateMarker {
        command: String, // "create_marker"
        drop: Option<String>,
        x: Option<f32>,
        y: Option<f32>,
        label: String,
        space: Option<String>,
        position: Option<Vec3>,
    },
    MoveMarker {
        command: String, // "move_marker"
        id: u64,
        x: Option<f32>,
        y: Option<f32>,
        space: Option<String>,
        position: Option<Vec3>,
    },
    DeleteMarker {
        command: String, // "delete_marker"
        id: u64,
    },
    MarkAllDirty {
        command: String, // "mark_all_dirty"
    },
    SetArTransform {
        command: String, // "set_ar_transform"
        transform: ArTransform,
    },
    GetArTransform {
        command: String, // "get_ar_transform"
    },
    ArFocus {
        command: String, // "ar_focus"
        center: ArPosition,
        radius_meters: Option<f32>,
        radius_map: Option<f32>,
    },
    ArSelect {
        command: String, // "ar_select"
        id: u64,
    },
    Ping {
        command: String, // "ping"
    },
    SubscribeEvents {
        command: String, // "subscribe_events"
        types: Vec<String>,
    },
    CreateProgramTile {
        command: String, // "create_program_tile"
        path: String,
        args: Option<Vec<String>>,
        label: Option<String>,
        drop: Option<String>,
        x: Option<f32>,
        y: Option<f32>,
    },
    CreateFileTile {
        command: String, // "create_file_tile"
        path: String,
        label: Option<String>,
        drop: Option<String>,
        x: Option<f32>,
        y: Option<f32>,
    },
    MoveTile {
        command: String, // "move_tile"
        id: u64,
        x: f32,
        y: f32,
    },
    DeleteTile {
        command: String, // "delete_tile"
        id: u64,
    },
    CreateProgramTileGeo {
        command: String, // "create_program_tile_geo"
        path: String,
        args: Option<Vec<String>>,
        label: Option<String>,
        geo: GeoLocation,
    },
    CreateFileTileGeo {
        command: String, // "create_file_tile_geo"
        path: String,
        label: Option<String>,
        geo: GeoLocation,
    },
    MoveTileGeo {
        command: String, // "move_tile_geo"
        id: u64,
        geo: GeoLocation,
    },
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GeoLocation {
    pub lat: f64,  // Latitude (degrees)
    pub lng: f64,  // Longitude (degrees)  
    pub alt: Option<f64>, // Altitude (meters above sea level)
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ArPosition {
    pub space: String, // "enu" or "map"
    pub position: Vec3, // For "enu": [E, N, U], for "map": [x, y, z]
}

// === Snapshotting ===

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarkerData {
    pub id: u64,
    pub label: String,
    pub position: IVec2,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct WorldSnapshot {
    pub version: u32,
    pub seed: u64,
    pub chunks: Vec<ChunkSnapshot>,
    pub markers: Vec<MarkerData>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ChunkSnapshot {
    pub id: ChunkId,
    pub cells: Vec<u8>,
    pub immut: Vec<u8>,
}

// === Plugin ===

pub struct MapOsPlugin;

impl Plugin for MapOsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ChunkCache>()
            .init_resource::<CameraBounds>()
            .init_resource::<ColorPalette>()
            .init_resource::<DebugVisuals>()
            .init_resource::<SaveLoadTrigger>()
            .init_resource::<PaletteEditorState>()
            .init_resource::<FsReloadFlags>()
            .init_resource::<CommandsState>()
            .init_resource::<MarkerIds>()
            .init_resource::<TileIds>()
            .init_resource::<Option<ArTransform>>() // Add ArTransform as a resource
            .insert_resource(RulesConfig::default())
            .insert_resource(MapState::default())
            .insert_resource(WorldSeed(0))
            .insert_resource(SettingsFilePath(PathBuf::from("settings.ron")))
            .insert_resource(MarkerFilePath(PathBuf::from("markers.ron")))
            .insert_resource(WorldSnapshotFilePath(PathBuf::from("world_snapshot.bin.zst")))
            .insert_resource(ArTransformFilePath(PathBuf::from("ar_transform.ron")))
            .insert_resource(TileFilePath(PathBuf::from("tiles.ron")))
            .register_type::<ChunkId>()
            .register_type::<WorldPos>()
            .register_type::<LodLevel>()
            .register_type::<DirtyFlag>()
            .register_type::<ChunkGrid>()
            .register_type::<MapState>()
            .register_type::<DebugVisuals>()
            .register_type::<PaletteEditorState>()
            .register_type::<MapMarker>()
            .register_type::<ArTransform>()
            .register_type::<TileType>()
            .register_type::<Tile>()
            .add_plugins(WorldInspectorPlugin::new())
            .add_systems(Startup, (load_settings, setup_chunks, setup_hud, setup_fs_watcher, setup_ws_server, load_markers, load_ar_transform, load_tiles))
            .add_systems(Update, (
                update_hud,
                update_camera_bounds,
                update_visible_chunks,
                stream_in_out,
                palette_render,
                lod_downsample,
                handle_time_controls,
                save_settings_on_exit,
                save_markers_on_exit,
                save_ar_transform_on_exit,
                save_tiles_on_exit,
                handle_visuals_toggle,
                draw_debug_visuals,
                draw_markers,
                handle_save_load_input,
                save_world_state,
                load_world_state,
                handle_palette_editor_toggle,
                palette_editor_ui,
                poll_fs_events,
                apply_fs_reloads,
                poll_ws_messages,
                broadcast_events,
            ))
            .configure_set(
                FixedUpdate,
                SimulationSet::Logic.run_if(|state: Res<MapState>| !state.paused || state.step),
            )
            .add_systems(
                FixedUpdate,
                (
                    hex_state_machine,
                    fill_halos,
                    apply_rules_step,
                    reset_step_flag,
                )
                .in_set(SimulationSet::Logic),
            );
    }
}

// === Systems ===

pub fn setup_ws_server(
    mut commands_state: ResMut<CommandsState>,
) {
    // Inbound (WS -> Bevy) JSON text channel
    let (to_bevy_tx, to_bevy_rx): (Sender<String>, Receiver<String>) = channel();
    // Outbound (Bevy -> WS) messages channel
    let (from_bevy_tx, from_bevy_rx): (Sender<Message>, Receiver<Message>) = channel();

    commands_state.inbox = Some(to_bevy_rx);
    commands_state.ws_sender = Some(from_bevy_tx.clone());

    thread::spawn(move || {
        let listener = match TcpListener::bind("127.0.0.1:7878") {
            Ok(l) => l,
            Err(e) => { eprintln!("[MapOS] WS bind error: {}", e); return; }
        };
        eprintln!("[MapOS] WS listening on ws://127.0.0.1:7878");

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let mut websocket = match accept(stream) {
                        Ok(ws) => ws,
                        Err(e) => { eprintln!("[MapOS] WS accept error: {}", e); continue; }
                    };
                    eprintln!("[MapOS] WS client connected");
                    loop {
                        // Drain outbox first (non-blocking)
                        loop {
                            match from_bevy_rx.try_recv() {
                                Ok(msg) => {
                                    if let Err(e) = websocket.write_message(msg) {
                                        eprintln!("[MapOS] WS write error: {}", e);
                                        break;
                                    }
                                }
                                Err(TryRecvError::Empty) => break,
                                Err(TryRecvError::Disconnected) => break,
                            }
                        }

                        match websocket.read_message() {
                            Ok(msg) => {
                                if msg.is_text() {
                                    let text = msg.into_text().unwrap_or_default();
                                    let _ = to_bevy_tx.send(text);
                                }
                            }
                            Err(e) => { eprintln!("[MapOS] WS read error: {}", e); break; }
                        }
                    }
                    eprintln!("[MapOS] WS client disconnected");
                }
                Err(e) => { eprintln!("[MapOS] TCP listener error: {}", e); }
            }
        }
    });
}

// Helper to send WebSocket responses
fn send_ws_response(sender: &Option<Sender<Message>>, response: JsonValue) {
    if let Some(s) = sender {
        let msg = Message::Text(response.to_string());
        if let Err(e) = s.send(msg) {
            error!("Failed to send WebSocket response: {}", e);
        }
    }
}

pub fn poll_ws_messages(
    mut commands_state: ResMut<CommandsState>,
    mut commands: Commands,
    mut marker_ids: ResMut<MarkerIds>,
    mut camera_bounds: Res<CameraBounds>,
    mut query_markers: Query<(Entity, &mut Transform, &mut MapMarker)>,
    mut query_chunks: Query<&mut DirtyFlag, With<ChunkId>>,
    mut ar_transform_res: ResMut<Option<ArTransform>>,
    mut tile_ids: ResMut<TileIds>, // Use dedicated TileIds resource
    mut query_tiles: Query<(Entity, &mut Transform, &mut Tile)>,
) {
    // Drain inbound JSON from WS thread
    let Some(rx) = commands_state.inbox.as_mut() else { return; };
    loop {
        match rx.try_recv() {
            Ok(text) => {
                info!("Received WS message: {}", text);
                match serde_json::from_str::<Command>(&text) {
                Ok(command) => {
                    match command {
                        Command::CreateMarker { command: _, drop, x, y, label, space, position } => {
                            let mut world_x = x.unwrap_or(0.0);
                            let mut world_y = y.unwrap_or(0.0);
                            let mut error_occurred = false;
                            let mut error_message = String::new();

                            if let Some(s) = space {
                                if s == "enu" {
                                    if let Some(enu_pos) = position {
                                        if let Some(ar_transform) = ar_transform_res.as_ref() {
                                            let map_coords = ar_transform.enu_to_map_xy(Vec2::new(enu_pos.x, enu_pos.y));
                                            world_x = map_coords.x;
                                            world_y = map_coords.y;
                                            info!("ENU ({}, {}) transformed to Map ({}, {})", enu_pos.x, enu_pos.y, world_x, world_y);
                                        } else {
                                            error_message = "no_transform".to_string();
                                            error_occurred = true;
                                        }
                                    } else {
                                        error_message = "missing_position".to_string();
                                        error_occurred = true;
                                    }
                                }
                            }

                            if error_occurred {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": error_message }));
                                continue;
                            }

                            let marker_pos = if let Some(d) = drop {
                                if d == "center" {
                                    camera_bounds.center
                                } else {
                                    Vec2::new(world_x, world_y)
                                }
                            } else {
                                Vec2::new(world_x, world_y)
                            };

                            let new_id = marker_ids.next_id;
                            marker_ids.next_id += 1;

                            commands.spawn((
                                MapMarker { id: new_id, label: label.clone() },
                                SpatialBundle {
                                    transform: Transform::from_xyz(marker_pos.x, marker_pos.y, 0.0),
                                    ..default()
                                },
                                WorldPos(IVec2::new(marker_pos.x as i32, marker_pos.y as i32)),
                            ));
                            info!("Created marker {} at ({}, {})", new_id, marker_pos.x, marker_pos.y);
                            send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": new_id }));
                        }
                        Command::MoveMarker { command: _, id, x, y, space, position } => {
                            let mut target_x = x.unwrap_or(0.0);
                            let mut target_y = y.unwrap_or(0.0);
                            let mut error_occurred = false;
                            let mut error_message = String::new();

                            if let Some(s) = space {
                                if s == "enu" {
                                    if let Some(enu_pos) = position {
                                        if let Some(ar_transform) = ar_transform_res.as_ref() {
                                            let map_coords = ar_transform.enu_to_map_xy(Vec2::new(enu_pos.x, enu_pos.y));
                                            target_x = map_coords.x;
                                            target_y = map_coords.y;
                                            info!("ENU ({}, {}) transformed to Map ({}, {}) for move", enu_pos.x, enu_pos.y, target_x, target_y);
                                        } else {
                                            error_message = "no_transform".to_string();
                                            error_occurred = true;
                                        }
                                    } else {
                                        error_message = "missing_position".to_string();
                                        error_occurred = true;
                                    }
                                }
                            }

                            if error_occurred {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": error_message }));
                                continue;
                            }

                            let mut found = false;
                            for (_, mut transform, marker) in query_markers.iter_mut() {
                                if marker.id == id {
                                    transform.translation.x = target_x;
                                    transform.translation.y = target_y;
                                    info!("Moved marker {} to ({}, {})", id, target_x, target_y);
                                    found = true;
                                    break;
                                }
                            }
                            if found {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": id }));
                            } else {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "marker_not_found", "id": id }));
                                warn!("Marker with ID {} not found for move command.", id);
                            }
                        }
                        Command::DeleteMarker { command: _, id } => {
                            let mut found = false;
                            for (entity, _, marker) in query_markers.iter_mut() {
                                if marker.id == id {
                                    commands.entity(entity).despawn();
                                    info!("Deleted marker {}", id);
                                    found = true;
                                    break;
                                }
                            }
                            if found {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": id }));
                            } else {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "marker_not_found", "id": id }));
                                warn!("Marker with ID {} not found for delete command.", id);
                            }
                        }
                        Command::MarkAllDirty { command: _ } => {
                            info!("Marking all chunks dirty.");
                            for mut dirty_flag in query_chunks.iter_mut() {
                                dirty_flag.0 = true;
                            }
                            send_ws_response(&commands_state.ws_sender, json!({ "ok": true }));
                        }
                        Command::SetArTransform { command: _, transform } => {
                            info!("Setting AR Transform: {:?}", transform);
                            let version = transform.version;
                            *ar_transform_res = Some(transform.clone());
                            send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "version": version }));
                        }
                        Command::GetArTransform { command: _ } => {
                            if let Some(ar_transform) = ar_transform_res.as_ref() {
                                info!("Returning AR Transform: {:?}", ar_transform);
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "transform": ar_transform }));
                            } else {
                                info!("No AR Transform set.");
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "no_transform" }));
                            }
                        }
                        Command::ArFocus { command: _, center, radius_meters, radius_map } => {
                            let mut focus_pos = Vec2::ZERO;
                            let mut error_occurred = false;
                            let mut error_message = String::new();
                            
                            if center.space == "enu" {
                                if let Some(ar_transform) = ar_transform_res.as_ref() {
                                    let map_coords = ar_transform.enu_to_map_xy(Vec2::new(center.position.x, center.position.y));
                                    focus_pos = map_coords;
                                } else {
                                    error_message = "no_transform".to_string();
                                    error_occurred = true;
                                }
                            }

                            if error_occurred {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": error_message }));
                                continue;
                            }
                            
                            info!("AR Focus set to ({}, {}) with radius_meters: {:?}, radius_map: {:?}", 
                                focus_pos.x, focus_pos.y, radius_meters, radius_map);
                            
                            // Emit focus event to optional typed channel
                            if let Some(event_sender) = &commands_state.event_sender {
                                let focus_event = MapOSEvent {
                                    event: "focused".to_string(),
                                    id: None,
                                    position: Some(focus_pos),
                                    data: Some(json!({
                                        "radius_meters": radius_meters,
                                        "radius_map": radius_map
                                    })),
                                    timestamp: Some(format!("{:?}", std::time::SystemTime::now())),
                                    version: Some(1),
                                };
                                let _ = event_sender.send(focus_event);
                            }
                            // Forward JSON event if subscribed (or no filter)
                            if commands_state.subscribed_events.is_empty() || commands_state.subscribed_events.iter().any(|t| t == "focused") {
                                send_ws_response(&commands_state.ws_sender, json!({
                                    "event": "focused",
                                    "position": [focus_pos.x, focus_pos.y],
                                    "radius_meters": radius_meters,
                                    "radius_map": radius_map,
                                    "version": 1
                                }));
                            }
                            
                            // TODO: Use focus position for chunk prioritization
                            send_ws_response(&commands_state.ws_sender, json!({ "ok": true }));
                        }
                        Command::ArSelect { command: _, id } => {
                            info!("AR Select marker/tile {}", id);
                            
                            // Check if it's a tile or marker and get position
                            let mut position = None;
                            let mut object_type = "unknown";
                            
                            // Check tiles first
                            for (_, transform, tile) in query_tiles.iter() {
                                if tile.id == id {
                                    position = Some(Vec2::new(transform.translation.x, transform.translation.y));
                                    object_type = "tile";
                                    break;
                                }
                            }
                            
                            // Check markers if not found in tiles
                            if position.is_none() {
                                for (_, transform, marker) in query_markers.iter() {
                                    if marker.id == id {
                                        position = Some(Vec2::new(transform.translation.x, transform.translation.y));
                                        object_type = "marker";
                                        break;
                                    }
                                }
                            }
                            
                            // Emit selection event with position data
                            let event_data = json!({
                                "event": "selected",
                                "id": id,
                                "type": object_type,
                                "position": position
                            });
                            
                            if commands_state.subscribed_events.is_empty() || commands_state.subscribed_events.iter().any(|t| t == "selected") {
                                send_ws_response(&commands_state.ws_sender, event_data);
                            }
                            
                            // Also emit via event system if available
                            if let Some(event_sender) = &commands_state.event_sender {
                                let map_event = MapOSEvent {
                                    event: "selected".to_string(),
                                    id: Some(id),
                                    position,
                                    data: Some(json!({ "type": object_type })),
                                    timestamp: Some(format!("{:?}", std::time::SystemTime::now())),
                                    version: Some(1),
                                };
                                let _ = event_sender.send(map_event);
                            }
                        }
                        Command::Ping { command: _ } => {
                            info!("Received Ping command.");
                            send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "message": "pong" }));
                        }
                        Command::SubscribeEvents { command: _, types } => {
                            info!("Client subscribing to events: {:?}", types);
                            commands_state.subscribed_events = types.clone();
                            send_ws_response(&commands_state.ws_sender, json!({ 
                                "ok": true, 
                                "subscribed": types,
                                "message": "Event subscription updated" 
                            }));
                        }
                        Command::CreateProgramTile { command: _, path, args, label, drop, x, y } => {
                            let mut world_x = x.unwrap_or(0.0);
                            let mut world_y = y.unwrap_or(0.0);

                            let tile_pos = if let Some(d) = drop {
                                if d == "center" {
                                    camera_bounds.center
                                } else {
                                    Vec2::new(world_x, world_y)
                                }
                            } else {
                                Vec2::new(world_x, world_y)
                            };

                            let new_id = tile_ids.next_id;
                            tile_ids.next_id += 1;

                            commands.spawn((
                                Tile {
                                    id: new_id,
                                    tile_type: TileType::Program,
                                    path: path.clone(),
                                    args: args.clone(),
                                    label: label.clone(),
                                    position: tile_pos,
                                    geo_location: None, // Not geo-placed
                                },
                                SpatialBundle {
                                    transform: Transform::from_xyz(tile_pos.x, tile_pos.y, 0.0),
                                    ..default()
                                },
                                WorldPos(IVec2::new(tile_pos.x as i32, tile_pos.y as i32)),
                            ));
                            info!("Created program tile {} at ({}, {}) with path {}", new_id, tile_pos.x, tile_pos.y, path);
                            send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": new_id }));
                        }
                        Command::CreateFileTile { command: _, path, label, drop, x, y } => {
                            let mut world_x = x.unwrap_or(0.0);
                            let mut world_y = y.unwrap_or(0.0);

                            let tile_pos = if let Some(d) = drop {
                                if d == "center" {
                                    camera_bounds.center
                                } else {
                                    Vec2::new(world_x, world_y)
                                }
                            } else {
                                Vec2::new(world_x, world_y)
                            };

                            let new_id = tile_ids.next_id;
                            tile_ids.next_id += 1;

                            commands.spawn((
                                Tile {
                                    id: new_id,
                                    tile_type: TileType::File,
                                    path: path.clone(),
                                    args: None, // File tiles don't have args
                                    label: label.clone(),
                                    position: tile_pos,
                                    geo_location: None, // Not geo-placed
                                },
                                SpatialBundle {
                                    transform: Transform::from_xyz(tile_pos.x, tile_pos.y, 0.0),
                                    ..default()
                                },
                                WorldPos(IVec2::new(tile_pos.x as i32, tile_pos.y as i32)),
                            ));
                            info!("Created file tile {} at ({}, {}) with path {}", new_id, tile_pos.x, tile_pos.y, path);
                            send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": new_id }));
                        }
                        Command::MoveTile { command: _, id, x, y } => {
                            let mut found = false;
                            for (_, mut transform, tile) in query_tiles.iter_mut() {
                                if tile.id == id {
                                    transform.translation.x = x;
                                    transform.translation.y = y;
                                    info!("Moved tile {} to ({}, {})", id, x, y);
                                    found = true;
                                    break;
                                }
                            }
                            if found {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": id }));
                            } else {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "tile_not_found", "id": id }));
                                warn!("Tile with ID {} not found for move command.", id);
                            }
                        }
                        Command::DeleteTile { command: _, id } => {
                            let mut found = false;
                            for (entity, _, tile) in query_tiles.iter_mut() {
                                if tile.id == id {
                                    commands.entity(entity).despawn();
                                    info!("Deleted tile {}", id);
                                    found = true;
                                    break;
                                }
                            }
                            if found {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": id }));
                            } else {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "tile_not_found", "id": id }));
                                warn!("Tile with ID {} not found for delete command.", id);
                            }
                        }
                        Command::CreateProgramTileGeo { command: _, path, args, label, geo } => {
                            if let Some(ar_transform) = ar_transform_res.as_ref() {
                                if let (Some(lat0), Some(lon0)) = (ar_transform.anchor_lat_deg, ar_transform.anchor_lon_deg) {
                                    let alt0 = ar_transform.anchor_alt_m.unwrap_or(0.0);
                                    let (e, n, _u) = geodetic2enu(
                                        deg2rad(geo.lat),
                                        deg2rad(geo.lng),
                                        geo.alt.unwrap_or(0.0),
                                        deg2rad(lat0),
                                        deg2rad(lon0),
                                        alt0,
                                        None, // Use default WGS84 ellipsoid
                                    );
                                    let enu_pos = Vec2::new(e as f32, n as f32);
                                    let map_coords = ar_transform.enu_to_map_xy(enu_pos);

                                    let new_id = tile_ids.next_id;
                                    tile_ids.next_id += 1;

                                    commands.spawn((
                                        Tile {
                                            id: new_id,
                                            tile_type: TileType::Program,
                                            path: path.clone(),
                                            args: args.clone(),
                                            label: label.clone(),
                                            position: map_coords,
                                            geo_location: Some(geo.clone()),
                                        },
                                        SpatialBundle {
                                            transform: Transform::from_xyz(map_coords.x, map_coords.y, 0.0),
                                            ..default()
                                        },
                                        WorldPos(IVec2::new(map_coords.x as i32, map_coords.y as i32)),
                                    ));
                                    info!("Created geo program tile {} at GPS ({}, {}) -> Map ({}, {}) with path {}", 
                                        new_id, geo.lat, geo.lng, map_coords.x, map_coords.y, path);
                                    send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": new_id }));
                                } else {
                                    send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "no_geo_origin" }));
                                }
                            } else {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "no_transform" }));
                            }
                        }
                        Command::CreateFileTileGeo { command: _, path, label, geo } => {
                            if let Some(ar_transform) = ar_transform_res.as_ref() {
                                if let (Some(lat0), Some(lon0)) = (ar_transform.anchor_lat_deg, ar_transform.anchor_lon_deg) {
                                    let alt0 = ar_transform.anchor_alt_m.unwrap_or(0.0);
                                    let (e, n, _u) = geodetic2enu(
                                        deg2rad(geo.lat),
                                        deg2rad(geo.lng),
                                        geo.alt.unwrap_or(0.0),
                                        deg2rad(lat0),
                                        deg2rad(lon0),
                                        alt0,
                                        None, // Use default WGS84 ellipsoid
                                    );
                                    let enu_pos = Vec2::new(e as f32, n as f32);
                                    let map_coords = ar_transform.enu_to_map_xy(enu_pos);

                                    let new_id = tile_ids.next_id;
                                    tile_ids.next_id += 1;

                                    commands.spawn((
                                        Tile {
                                            id: new_id,
                                            tile_type: TileType::File,
                                            path: path.clone(),
                                            args: None, // File tiles don't have args
                                            label: label.clone(),
                                            position: map_coords,
                                            geo_location: Some(geo.clone()),
                                        },
                                        SpatialBundle {
                                            transform: Transform::from_xyz(map_coords.x, map_coords.y, 0.0),
                                            ..default()
                                        },
                                        WorldPos(IVec2::new(map_coords.x as i32, map_coords.y as i32)),
                                    ));
                                    info!("Created geo file tile {} at GPS ({}, {}) -> Map ({}, {}) with path {}", 
                                        new_id, geo.lat, geo.lng, map_coords.x, map_coords.y, path);
                                    send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": new_id }));
                                } else {
                                    send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "no_geo_origin" }));
                                }
                            } else {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "no_transform" }));
                            }
                        }
                        Command::MoveTileGeo { command: _, id, geo } => {
                            if let Some(ar_transform) = ar_transform_res.as_ref() {
                                if let (Some(lat0), Some(lon0)) = (ar_transform.anchor_lat_deg, ar_transform.anchor_lon_deg) {
                                    let alt0 = ar_transform.anchor_alt_m.unwrap_or(0.0);
                                    let (e, n, _u) = geodetic2enu(
                                        deg2rad(geo.lat),
                                        deg2rad(geo.lng),
                                        geo.alt.unwrap_or(0.0),
                                        deg2rad(lat0),
                                        deg2rad(lon0),
                                        alt0,
                                        None, // Use default WGS84 ellipsoid
                                    );
                                    let enu_pos = Vec2::new(e as f32, n as f32);
                                    let map_coords = ar_transform.enu_to_map_xy(enu_pos);

                                    let mut found = false;
                                    for (_, mut transform, mut tile) in query_tiles.iter_mut() {
                                        if tile.id == id {
                                            transform.translation.x = map_coords.x;
                                            transform.translation.y = map_coords.y;
                                            tile.position = map_coords;
                                            tile.geo_location = Some(geo.clone()); // Update stored geo location
                                            info!("Moved tile {} to GPS ({}, {}) -> Map ({}, {})", id, geo.lat, geo.lng, map_coords.x, map_coords.y);
                                            found = true;
                                            break;
                                        }
                                    }
                                    if found {
                                        send_ws_response(&commands_state.ws_sender, json!({ "ok": true, "id": id }));
                                    } else {
                                        send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "tile_not_found", "id": id }));
                                        warn!("Tile with ID {} not found for geo move command.", id);
                                    }
                                } else {
                                    send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "no_geo_origin" }));
                                }
                            } else {
                                send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "no_transform" }));
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to deserialize command: {} (Original text: {})", e, text);
                    send_ws_response(&commands_state.ws_sender, json!({ "ok": false, "error": "failed_to_deserialize_command", "details": e.to_string() }));
                }
            }
        }
    }
}

pub fn apply_command_value(
    command_json: &JsonValue,
    commands: &mut Commands,
    query_dirty: &mut Query<&mut DirtyFlag>,
    query_markers: &mut Query<(Entity, &mut WorldPos, &MapMarker)>,
    bounds: Option<&CameraBounds>,
    ids: Option<&mut MarkerIds>,
    query_tiles: &mut Query<(Entity, &mut WorldPos, &Tile)>,
    tile_ids: Option<&mut MarkerIds>,
)
{
    let Some(cmd_str) = command_json.get("command").and_then(|v| v.as_str()) else { return; };
    match cmd_str {
        "create_marker" => {
            let label = command_json.get("label").and_then(|v| v.as_str()).unwrap_or("").to_string();
            // Resolve destination XY
            let mut world_x: f32 = command_json.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let mut world_y: f32 = command_json.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;

            // drop: "center" takes precedence when provided
            if let Some(drop) = command_json.get("drop").and_then(|v| v.as_str()) {
                if drop == "center" {
                    if let Some(b) = bounds { world_x = b.center.x; world_y = b.center.y; }
                }
            }

            if let Some(ids) = ids {
                let new_id = ids.next_id;
                ids.next_id = ids.next_id.saturating_add(1);
                commands.spawn((
                    WorldPos(IVec2::new(world_x as i32, world_y as i32)),
                    MapMarker { id: new_id, label },
                ));
            }
        }
        "move_marker" => {
            let id = command_json.get("id").and_then(|v| v.as_u64());
            if let Some(id) = id {
                // Prefer explicit x/y; otherwise support simple ENU fallback as above
                let mut target_x: i32 = command_json.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
                let mut target_y: i32 = command_json.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
                if (command_json.get("x").is_none() || command_json.get("y").is_none())
                    && command_json.get("space").and_then(|v| v.as_str()) == Some("enu")
                {
                    if let Some(pos) = command_json.get("position").and_then(|v| v.as_array()) {
                        let e = pos.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        let n = pos.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        target_x = e as i32; target_y = n as i32;
                    }
                }

                for (_entity, mut wp, marker) in query_markers.iter_mut() {
                    if marker.id == id { wp.0 = IVec2::new(target_x, target_y); break; }
                }
            }
        }
        "delete_marker" => {
            if let Some(id) = command_json.get("id").and_then(|v| v.as_u64()) {
                // Collect target first to avoid borrowing issues in Bevy queries
                let mut to_despawn: Option<Entity> = None;
                for (entity, _wp, marker) in query_markers.iter() {
                    if marker.id == id { to_despawn = Some(entity); break; }
                }
                if let Some(entity) = to_despawn { commands.entity(entity).despawn(); }
            }
        }
        "mark_all_dirty" => {
            for mut d in query_dirty.iter_mut() { d.0 = true; }
        }
        "set_ar_transform" => {
            if let Some(t) = command_json.get("transform") {
                // Parse minimal fields; unknown fields are ignored.
                let version = t.get("version").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
                let anchor_id = t.get("anchor_id").and_then(|v| v.as_str()).map(|s| s.to_string());
                let enu = t.get("enu_origin").and_then(|v| v.as_array()).cloned().unwrap_or_default();
                let map = t.get("map_origin_xy").and_then(|v| v.as_array()).cloned().unwrap_or_default();
                let yaw_deg = t.get("yaw_deg").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let scale = t.get("scale_map_per_meter").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                let updated_at = t.get("updated_at").and_then(|v| v.as_str()).map(|s| s.to_string());

                let enu_origin = Vec3::new(
                    enu.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    enu.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    enu.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                );
                let map_origin_xy = Vec2::new(
                    map.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    map.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                );

                commands.insert_resource(ArTransform {
                    version,
                    anchor_id,
                    enu_origin,
                    map_origin_xy,
                    yaw_deg,
                    scale_map_per_meter: scale,
                    updated_at,
                });
            }
        }
        "get_ar_transform" => {
            // No-op in this helper; the WS path returns the value.
        }
        "create_program_tile" => {
            let path = command_json.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let args = command_json.get("args").and_then(|v| v.as_array()).map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect());
            let label = command_json.get("label").and_then(|v| v.as_str()).map(|s| s.to_string());
            let mut world_x: f32 = command_json.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let mut world_y: f32 = command_json.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;

            if let Some(drop) = command_json.get("drop").and_then(|v| v.as_str()) {
                if drop == "center" {
                    if let Some(b) = bounds { world_x = b.center.x; world_y = b.center.y; }
                }
            }

            if let Some(ids) = tile_ids {
                let new_id = ids.next_id;
                ids.next_id = ids.next_id.saturating_add(1);
                commands.spawn((
                    WorldPos(IVec2::new(world_x as i32, world_y as i32)),
                    Tile {
                        id: new_id,
                        tile_type: TileType::Program,
                        path,
                        args,
                        label,
                        position: Vec2::new(world_x, world_y),
                        geo_location: None, // Not geo-placed via apply_command_value
                    },
                ));
            }
        }
        "create_file_tile" => {
            let path = command_json.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let label = command_json.get("label").and_then(|v| v.as_str()).map(|s| s.to_string());
            let mut world_x: f32 = command_json.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let mut world_y: f32 = command_json.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;

            if let Some(drop) = command_json.get("drop").and_then(|v| v.as_str()) {
                if drop == "center" {
                    if let Some(b) = bounds { world_x = b.center.x; world_y = b.center.y; }
                }
            }

            if let Some(ids) = tile_ids {
                let new_id = ids.next_id;
                ids.next_id = ids.next_id.saturating_add(1);
                commands.spawn((
                    WorldPos(IVec2::new(world_x as i32, world_y as i32)),
                    Tile {
                        id: new_id,
                        tile_type: TileType::File,
                        path,
                        args: None,
                        label,
                        position: Vec2::new(world_x, world_y),
                        geo_location: None, // Not geo-placed via apply_command_value
                    },
                ));
            }
        }
        "move_tile" => {
            let id = command_json.get("id").and_then(|v| v.as_u64());
            if let Some(id) = id {
                let target_x: f32 = command_json.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let target_y: f32 = command_json.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;

                for (_entity, mut wp, tile) in query_tiles.iter_mut() {
                    if tile.id == id { wp.0 = IVec2::new(target_x as i32, target_y as i32); break; }
                }
            }
        }
        "delete_tile" => {
            if let Some(id) = command_json.get("id").and_then(|v| v.as_u64()) {
                let mut to_despawn: Option<Entity> = None;
                for (entity, _wp, tile) in query_tiles.iter() {
                    if tile.id == id { to_despawn = Some(entity); break; }
                }
                if let Some(entity) = to_despawn { commands.entity(entity).despawn(); }
            }
        }
        _ => {}
    }
}
