'''use bevy::prelude::*;
use map_os_bevy::map_os_plugin::{self, CommandsState, Tile, WorldPos, ArTransform};
use serde_json::json;
use std::sync::mpsc::channel;
use tungstenite::Message;

#[path = "../src/test_support.rs"]
mod test_support;
use test_support::test_support::TestApp;

#[test]
fn test_geo_commands_and_errors() {
    let mut test_app = TestApp::setup_test_app(None, None, None);
    let mut app = &mut test_app.app;

    // Manually set up the channels for testing command processing
    let (to_bevy_tx, to_bevy_rx) = channel::<String>();
    let (from_bevy_tx, from_bevy_rx) = channel::<Message>();

    app.world.insert_resource(CommandsState {
        inbox: Some(to_bevy_rx),
        ws_sender: Some(from_bevy_tx),
        event_sender: None,
        subscribed_events: Vec::new(),
    });

    // --- Test Case 1: Geo command with no transform ---
    let create_geo_cmd = json!({
        "command": "create_program_tile_geo",
        "path": "test.exe",
        "label": "Test Geo",
        "geo": { "lat": 34.0, "lng": -118.0 }
    });
    to_bevy_tx.send(create_geo_cmd.to_string()).unwrap();
    app.update(); // Run systems

    let response_msg = from_bevy_rx.try_recv().unwrap();
    let response_json: serde_json::Value = serde_json::from_str(response_msg.to_text().unwrap()).unwrap();
    assert_eq!(response_json, json!({ "ok": false, "error": "no_transform" }));

    // --- Test Case 2: Geo command with transform but no geo origin ---
    let transform_no_geo = json!({
        "command": "set_ar_transform",
        "transform": {
            "version": 1,
            "enu_origin": [0.0, 0.0, 0.0],
            "map_origin_xy": [0.0, 0.0],
            "yaw_deg": 0.0,
            "scale_map_per_meter": 1.0
        }
    });
    to_bevy_tx.send(transform_no_geo.to_string()).unwrap();
    app.update();
    let _ = from_bevy_rx.try_recv().unwrap(); // Consume the ack for set_ar_transform

    to_bevy_tx.send(create_geo_cmd.to_string()).unwrap();
    app.update();

    let response_msg = from_bevy_rx.try_recv().unwrap();
    let response_json: serde_json::Value = serde_json::from_str(response_msg.to_text().unwrap()).unwrap();
    assert_eq!(response_json, json!({ "ok": false, "error": "no_geo_origin" }));

    // --- Test Case 3: Successful geo command ---
    let transform_with_geo = json!({
        "command": "set_ar_transform",
        "transform": {
            "version": 2,
            "anchor_lat_deg": 37.7749,
            "anchor_lon_deg": -122.4194,
            "anchor_alt_m": 10.0,
            "enu_origin": [0.0, 0.0, 0.0],
            "map_origin_xy": [1000.0, 2000.0],
            "yaw_deg": 0.0,
            "scale_map_per_meter": 1.0
        }
    });
    to_bevy_tx.send(transform_with_geo.to_string()).unwrap();
    app.update();
    let _ = from_bevy_rx.try_recv().unwrap(); // Consume ack

    // --- Sub-case 3a: Anchor Echo Test ---
    // Create a tile at the exact anchor location
    let create_at_anchor_cmd = json!({
        "command": "create_program_tile_geo",
        "path": "anchor.exe",
        "label": "Anchor Tile",
        "geo": { "lat": 37.7749, "lng": -122.4194, "alt": 10.0 }
    });
    to_bevy_tx.send(create_at_anchor_cmd.to_string()).unwrap();
    app.update();

    let response_msg = from_bevy_rx.try_recv().unwrap();
    let response_json: serde_json::Value = serde_json::from_str(response_msg.to_text().unwrap()).unwrap();
    assert!(response_json["ok"].as_bool().unwrap());
    let new_id = response_json["id"].as_u64().unwrap();

    // Verify the tile's map position is at the map origin
    let tile_query = app.world.query::<(&Tile, &WorldPos)>();
    let (_, tile_pos) = tile_query.iter(&app.world).find(|(t, _)| t.id == new_id).unwrap();
    // ENU should be (0,0), so map coords should be map_origin_xy
    assert_eq!(tile_pos.0.x, 1000);
    assert_eq!(tile_pos.0.y, 2000);

    // --- Sub-case 3b: Create another tile (NYC) ---
    let create_nyc_cmd = json!({
        "command": "create_file_tile_geo",
        "path": "doc.pdf",
        "label": "NYC",
        "geo": { "lat": 40.7128, "lng": -74.0060 }
    });
    to_bevy_tx.send(create_nyc_cmd.to_string()).unwrap();
    app.update();
    let response_msg = from_bevy_rx.try_recv().unwrap();
    let response_json: serde_json::Value = serde_json::from_str(response_msg.to_text().unwrap()).unwrap();
    assert!(response_json["ok"].as_bool().unwrap());
    let nyc_id = response_json["id"].as_u64().unwrap();
    assert_ne!(new_id, nyc_id);

    // --- Sub-case 3c: Move the first tile to LA ---
    let move_to_la_cmd = json!({
        "command": "move_tile_geo",
        "id": new_id,
        "geo": { "lat": 34.0522, "lng": -118.2437 }
    });
    to_bevy_tx.send(move_to_la_cmd.to_string()).unwrap();
    app.update();
    let response_msg = from_bevy_rx.try_recv().unwrap();
    let response_json: serde_json::Value = serde_json::from_str(response_msg.to_text().unwrap()).unwrap();
    assert!(response_json["ok"].as_bool().unwrap());
    assert_eq!(response_json["id"].as_u64().unwrap(), new_id);

    // Verify the tile's position has changed
    let tile_query = app.world.query::<(&Tile, &WorldPos)>();
    let (_, tile_pos) = tile_query.iter(&app.world).find(|(t, _)| t.id == new_id).unwrap();
    assert_ne!(tile_pos.0.x, 1000); // Should no longer be at the origin
    assert_ne!(tile_pos.0.y, 2000);
}
''