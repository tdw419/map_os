use bevy::prelude::*;
use map_os_bevy::map_os_plugin::{self, MapMarker, WorldPos, CameraBounds, MarkerIds, apply_command_value};
use serde_json::json;

#[path = "../src/test_support.rs"]
mod test_support;
use test_support::test_support::TestApp;

#[test]
fn test_create_marker_center() {
    let mut test_app = TestApp::setup_test_app(None, None, None);
    let mut app = &mut test_app.app;

    // Set camera bounds to simulate camera position
    app.world.resource_mut::<CameraBounds>().center = Vec2::new(100.0, 50.0);

    // Simulate command
    let command_json = json!({ "command": "create_marker", "drop": "center", "label": "Center Marker" });
    let mut commands = app.world.commands();
    let mut q_dirty = app.world.query::<&mut map_os_plugin::DirtyFlag>();
    let mut q_markers = app.world.query::<(Entity, &mut WorldPos, &MapMarker)>();
    let bounds = app.world.resource::<CameraBounds>();
    let mut ids = app.world.resource_mut::<MarkerIds>();

    apply_command_value(
        &command_json,
        &mut commands,
        &mut q_dirty,
        &mut q_markers,
        Some(bounds),
        Some(&mut ids),
        None, // ws_sender
    );
    commands.apply(&mut app.world);

    // Assert marker created at camera center
    let markers: Vec<_> = app.world.query::<(&MapMarker, &WorldPos)>().iter(&app.world).collect();
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].0.label, "Center Marker");
    assert_eq!(markers[0].1.0, IVec2::new(100, 50));
}

#[test]
fn test_move_marker() {
    let mut test_app = TestApp::setup_test_app(None, None, None);
    let mut app = &mut test_app.app;

    // Spawn a marker
    let marker_id = 123;
    app.world.spawn((WorldPos(IVec2::new(0, 0)), MapMarker { id: marker_id, label: "Move Me".to_string() }));

    // Simulate command to move marker
    let command_json = json!({ "command": "move_marker", "id": marker_id, "x": 200, "y": 300 });
    let mut commands = app.world.commands();
    let mut q_dirty = app.world.query::<&mut map_os_plugin::DirtyFlag>();
    let mut q_markers = app.world.query::<(Entity, &mut WorldPos, &MapMarker)>();

    apply_command_value(
        &command_json,
        &mut commands,
        &mut q_dirty,
        &mut q_markers,
        None, // bounds
        None, // ids
        None, // ws_sender
    );
    commands.apply(&mut app.world);

    // Assert marker moved
    let markers: Vec<_> = app.world.query::<(&MapMarker, &WorldPos)>().iter(&app.world).collect();
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].1.0, IVec2::new(200, 300));
}

#[test]
fn test_delete_marker() {
    let mut test_app = TestApp::setup_test_app(None, None, None);
    let mut app = &mut test_app.app;

    // Spawn a marker
    let marker_id = 456;
    app.world.spawn((WorldPos(IVec2::new(0, 0)), MapMarker { id: marker_id, label: "Delete Me".to_string() }));

    // Simulate command to delete marker
    let command_json = json!({ "command": "delete_marker", "id": marker_id });
    let mut commands = app.world.commands();
    let mut q_dirty = app.world.query::<&mut map_os_plugin::DirtyFlag>();
    let mut q_markers = app.world.query::<(Entity, &mut WorldPos, &MapMarker)>();

    apply_command_value(
        &command_json,
        &mut commands,
        &mut q_dirty,
        &mut q_markers,
        None, // bounds
        None, // ids
        None, // ws_sender
    );
    commands.apply(&mut app.world);

    // Assert marker deleted
    let markers: Vec<_> = app.world.query::<&MapMarker>().iter(&app.world).collect();
    assert_eq!(markers.len(), 0);
}
