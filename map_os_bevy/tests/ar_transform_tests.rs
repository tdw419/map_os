use bevy::prelude::*;
use map_os_bevy::map_os_plugin::ArTransform;

#[test]
fn enu_to_map_basic_rotation_scale() {
    // yaw 90 deg -> E axis maps to +Y, N axis maps to -X
    let t = ArTransform {
        version: 1,
        anchor_id: Some("test".into()),
        enu_origin: Vec3::ZERO,
        map_origin_xy: Vec2::new(100.0, 200.0),
        yaw_deg: 90.0,
        scale_map_per_meter: 10.0,
        updated_at: None,
    };

    // ENU (1m East, 0m North) => rotate +90deg => (0,1) then scale 10 => (0,10) + origin => (100,210)
    let m = t.enu_to_map_xy(Vec2::new(1.0, 0.0));
    assert!((m.x - 100.0).abs() < 1e-4);
    assert!((m.y - 210.0).abs() < 1e-4);
}

