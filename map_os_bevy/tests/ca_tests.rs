use bevy::prelude::*;
use map_os_bevy::map_os_plugin::{self, ChunkGrid, ChunkId, fill_halos, apply_rules_step};
use proptest::prelude::*;

#[path = "../src/test_support.rs"]
mod test_support;
use test_support::test_support::{setup_test_app, spawn_chunk};

// Helper to generate random ChunkGrid instances for proptest
prop_compose! {
    fn arb_chunk_grid(size: u32)(cells in proptest::collection::vec(0u8..2, (size * size) as usize)) -> ChunkGrid {
        let buffer = vec![0; (size * size) as usize];
        let immut = vec![0; (size * size) as usize];
        ChunkGrid {
            size: UVec2::new(size, size),
            cells,
            buffer,
            immut,
            halo_top: vec![0; size as usize],
            halo_bottom: vec![0; size as usize],
            halo_left: vec![0; size as usize],
            halo_right: vec![0; size as usize],
            halo_tl: 0,
            halo_tr: 0,
            halo_bl: 0,
            halo_br: 0,
        }
    }
}

#[test]
fn test_halo_stitching() {
    let mut app = setup_test_app();

    // Spawn two chunks, A and B, next to each other
    let chunk_a_id = ChunkId { x: 0, y: 0 };
    let mut cells_a = vec![0; (map_os_plugin::CHUNK_SIZE * map_os_plugin::CHUNK_SIZE) as usize];
    // Make the rightmost column of chunk A alive
    for y in 0..map_os_plugin::CHUNK_SIZE {
        cells_a[(y * map_os_plugin::CHUNK_SIZE + (map_os_plugin::CHUNK_SIZE - 1)) as usize] = 1;
    }
    let _chunk_a = spawn_chunk(&mut app, chunk_a_id, Some(cells_a));

    let chunk_b_id = ChunkId { x: 1, y: 0 };
    let _chunk_b = spawn_chunk(&mut app, chunk_b_id, None);

    // Run the fill_halos system
    app.update();

    // Check if chunk B's left halo is correctly filled from chunk A's right edge
    let chunk_b_grid = app.world.query::<&ChunkGrid>().iter(&app.world).find(|grid| grid.size == UVec2::new(map_os_plugin::CHUNK_SIZE, map_os_plugin::CHUNK_SIZE)).unwrap();
    for y in 0..map_os_plugin::CHUNK_SIZE {
        assert_eq!(chunk_b_grid.halo_left[y as usize], 1);
    }
}

#[test]
fn test_immut_enforcement() {
    let mut app = setup_test_app();

    let chunk_id = ChunkId { x: 0, y: 0 };
    let mut cells = vec![0; (map_os_plugin::CHUNK_SIZE * map_os_plugin::CHUNK_SIZE) as usize];
    let mut immut = vec![0; (map_os_plugin::CHUNK_SIZE * map_os_plugin::CHUNK_SIZE) as usize];

    // Create a situation where a cell would normally die
    cells[0] = 1; // This cell has no neighbors, so it should die

    // But make it immutable
    immut[0] = 5; // Set to an arbitrary non-zero palette index

    let chunk_entity = spawn_chunk(&mut app, chunk_id, Some(cells));
    app.world.entity_mut(chunk_entity).get_mut::<ChunkGrid>().unwrap().immut = immut;

    // Run the CA step
    app.add_systems(Update, apply_rules_step);
    app.update();

    // Check that the immutable cell was not changed
    let chunk_grid = app.world.get::<ChunkGrid>(chunk_entity).unwrap();
    assert_eq!(chunk_grid.cells[0], 5);
}

proptest! {
    #[test]
    fn proptest_empty_grid_invariant(grid in arb_chunk_grid(map_os_plugin::CHUNK_SIZE).prop_filter("empty grid", |g| g.cells.iter().all(|&c| c == 0))) {
        let mut app = setup_test_app();
        let chunk_id = ChunkId { x: 0, y: 0 };
        let chunk_entity = spawn_chunk(&mut app, chunk_id, Some(grid.cells.clone()));
        app.world.entity_mut(chunk_entity).insert(grid);

        // Run the CA step
        app.add_systems(Update, apply_rules_step);
        app.update();

        // Assert that the grid remains empty
        let chunk_grid = app.world.get::<ChunkGrid>(chunk_entity).unwrap();
        prop_assert!(chunk_grid.cells.iter().all(|&c| c == 0));
    }

    #[test]
    fn proptest_immut_enforcement(mut grid in arb_chunk_grid(map_os_plugin::CHUNK_SIZE)) {
        let mut app = setup_test_app();
        let chunk_id = ChunkId { x: 0, y: 0 };

        // Randomly make some cells immutable
        let mut rng = rand::thread_rng();
        for i in 0..grid.immut.len() {
            if rng.gen_bool(0.1) { // 10% chance to be immutable
                grid.immut[i] = rng.gen_range(1..6); // Assign a random non-zero palette index
            }
        }
        let initial_immut_cells = grid.immut.clone();

        let chunk_entity = spawn_chunk(&mut app, chunk_id, Some(grid.cells.clone()));
        app.world.entity_mut(chunk_entity).insert(grid);

        // Run the CA step multiple times
        app.add_systems(Update, apply_rules_step);
        for _ in 0..10 { // Run for 10 steps
            app.update();
        }

        // Assert that immutable cells retain their values
        let chunk_grid = app.world.get::<ChunkGrid>(chunk_entity).unwrap();
        for i in 0..initial_immut_cells.len() {
            if initial_immut_cells[i] != 0 {
                prop_assert_eq!(chunk_grid.cells[i], initial_immut_cells[i]);
            }
        }
    }
}