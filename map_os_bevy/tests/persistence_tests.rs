use bevy::prelude::*;
use map_os_bevy::map_os_plugin::{self, ChunkId, MapMarker, WorldPos, SaveLoadTrigger, WorldSeed, MarkerIds, WorldSnapshotFilePath, MarkerFilePath};

#[path = "../src/test_support.rs"]
mod test_support;
use test_support::test_support::TestApp;

#[test]
fn test_snapshot_roundtrip() {
    let mut test_app = TestApp::setup_test_app(None, None, None);
    let mut app = &mut test_app.app;

    // Initial state: spawn a chunk and a marker
    let chunk_entity = TestApp::spawn_chunk(app, ChunkId { x: 0, y: 0 }, Some(vec![1; (map_os_plugin::CHUNK_SIZE * map_os_plugin::CHUNK_SIZE) as usize]));
    let marker_entity = app.world.spawn((WorldPos(IVec2::new(10, 20)), MapMarker { id: 1, label: "Test Marker".to_string() })).id();

    // Save world state
    app.world.resource_mut::<SaveLoadTrigger>().0 = SaveLoadTrigger::Save;
    app.update();

    // Clear world
    app.world.despawn(chunk_entity);
    app.world.despawn(marker_entity);
    app.world.resource_mut::<map_os_plugin::ChunkCache>().0.clear();
    app.world.resource_mut::<MarkerIds>().next = 0;

    // Load world state
    app.world.resource_mut::<SaveLoadTrigger>().0 = SaveLoadTrigger::Load;
    app.update();

    // Assert loaded state
    let loaded_chunks: Vec<_> = app.world.query::<&ChunkId>().iter(&app.world).collect();
    assert_eq!(loaded_chunks.len(), 1);
    assert_eq!(*loaded_chunks[0], ChunkId { x: 0, y: 0 });

    let loaded_markers: Vec<_> = app.world.query::<(&MapMarker, &WorldPos)>().iter(&app.world).collect();
    assert_eq!(loaded_markers.len(), 1);
    assert_eq!(loaded_markers[0].0.id, 1);
    assert_eq!(loaded_markers[0].0.label, "Test Marker");
    assert_eq!(loaded_markers[0].1.0, IVec2::new(10, 20));

    // Assert world seed is preserved
    assert_eq!(app.world.resource::<WorldSeed>().0, 0); // Default seed
}

#[test]
fn test_markers_ron_roundtrip() {
    let mut test_app = TestApp::setup_test_app(None, None, None);
    let mut app = &mut test_app.app;

    // Initial state: spawn a marker
    let marker_entity = app.world.spawn((WorldPos(IVec2::new(50, 60)), MapMarker { id: 10, label: "RON Marker".to_string() })).id();

    // Save markers on exit (simulate app exit)
    app.world.send_event(AppExit);
    app.update();

    // Clear world
    app.world.despawn(marker_entity);
    app.world.resource_mut::<MarkerIds>().next = 0;

    // Load markers (simulate app startup)
    app.update(); // Run update to trigger load_markers

    // Assert loaded state
    let loaded_markers: Vec<_> = app.world.query::<(&MapMarker, &WorldPos)>().iter(&app.world).collect();
    assert_eq!(loaded_markers.len(), 1);
    assert_eq!(loaded_markers[0].0.id, 10);
    assert_eq!(loaded_markers[0].0.label, "RON Marker");
    assert_eq!(loaded_markers[0].1.0, IVec2::new(50, 60));
}
