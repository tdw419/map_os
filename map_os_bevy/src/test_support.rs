#[cfg(test)]
pub mod test_support {
    use bevy::prelude::*;
    use crate::map_os_plugin::{MapOsPlugin, ChunkId, ChunkGrid, WorldPos, LodLevel, DirtyFlag, CHUNK_SIZE, SettingsFilePath, MarkerFilePath, WorldSnapshotFilePath};
    use std::path::PathBuf;
    use tempfile::NamedTempFile;

    pub struct TestApp {
        pub app: App,
        _settings_file: Option<NamedTempFile>,
        _markers_file: Option<NamedTempFile>,
        _snapshot_file: Option<NamedTempFile>,
    }

    impl TestApp {
        pub fn setup_test_app(
            settings_path: Option<PathBuf>,
            markers_path: Option<PathBuf>,
            snapshot_path: Option<PathBuf>,
        ) -> Self {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default(), MapOsPlugin));

            let (settings_file, settings_path_final) = if let Some(p) = settings_path {
                (None, p)
            } else {
                let temp_file = NamedTempFile::new().expect("Failed to create temp settings file");
                let path = temp_file.path().to_path_buf();
                (Some(temp_file), path)
            };
            app.world.insert_resource(SettingsFilePath(settings_path_final));

            let (markers_file, markers_path_final) = if let Some(p) = markers_path {
                (None, p)
            } else {
                let temp_file = NamedTempFile::new().expect("Failed to create temp markers file");
                let path = temp_file.path().to_path_buf();
                (Some(temp_file), path)
            };
            app.world.insert_resource(MarkerFilePath(markers_path_final));

            let (snapshot_file, snapshot_path_final) = if let Some(p) = snapshot_path {
                (None, p)
            } else {
                let temp_file = NamedTempFile::new().expect("Failed to create temp snapshot file");
                let path = temp_file.path().to_path_buf();
                (Some(temp_file), path)
            };
            app.world.insert_resource(WorldSnapshotFilePath(snapshot_path_final));

            TestApp {
                app,
                _settings_file: settings_file,
                _markers_file: markers_file,
                _snapshot_file: snapshot_file,
            }
        }

        pub fn spawn_chunk(app: &mut App, id: ChunkId, cells: Option<Vec<u8>>) -> Entity {
            let cells = cells.unwrap_or_else(|| vec![0; (CHUNK_SIZE * CHUNK_SIZE) as usize]);
            let buffer = cells.clone();
            let immut = vec![0; (CHUNK_SIZE * CHUNK_SIZE) as usize];

            app.world.spawn((
                id,
                WorldPos(IVec2::new(id.x * CHUNK_SIZE as i32, id.y * CHUNK_SIZE as i32)),
                LodLevel(0),
                DirtyFlag(true),
                ChunkGrid {
                    size: UVec2::new(CHUNK_SIZE, CHUNK_SIZE),
                    cells,
                    buffer,
                    immut,
                    halo_top: vec![0; CHUNK_SIZE as usize],
                    halo_bottom: vec![0; CHUNK_SIZE as usize],
                    halo_left: vec![0; CHUNK_SIZE as usize],
                    halo_right: vec![0; CHUNK_SIZE as usize],
                    halo_tl: 0,
                    halo_tr: 0,
                    halo_bl: 0,
                    halo_br: 0,
                },
            )).id()
        }
    }
}