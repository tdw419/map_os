use bevy::prelude::*;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;

mod map_os_plugin;
use clap::Parser;
use map_os_plugin::{CliOverrides, MapOsPlugin};

#[cfg(test)]
mod test_support;

#[derive(Parser, Debug)]
#[command(name = "map_os_bevy", version, about = "Infinite map CA engine (Bevy)")]
struct Cli {
    /// Override world seed for deterministic generation
    #[arg(long = "seed")]
    seed: Option<u64>,
}

fn main() {
    let cli = Cli::parse();
    App::new()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "map_os_bevy".into(),
                    resolution: (1280., 720.).into(),
                    ..default()
                }),
                ..default()
            }),
        )
        .add_plugins(FrameTimeDiagnosticsPlugin)
        // Provide CLI overrides before plugin startup systems run
        .insert_resource(CliOverrides { seed: cli.seed })
        .add_plugins(MapOsPlugin)
        .add_systems(Startup, setup)
        .add_systems(Update, (frame_tick, camera_movement)) // Add camera_movement system
        .run();
}

#[derive(Resource, Default)]
struct FrameCounter(u64);

fn setup(mut commands: Commands) {
    // Basic 2D camera
    commands.spawn(Camera2dBundle::default());

    // Placeholder resource to demonstrate schedules
    commands.insert_resource(FrameCounter::default());

    info!("Bevy app booted; ready for chunk systems.");
    info!("Use arrow keys to move the camera.");
}

fn frame_tick(mut counter: ResMut<FrameCounter>) {
    counter.0 += 1;
    if counter.0 % 60 == 0 {
        info!("Frames: {}", counter.0);
    }
}

fn camera_movement(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Camera>>,
) {
    if let Some(mut transform) = query.iter_mut().next() {
        let mut direction = Vec3::ZERO;
        let speed = 500.0;

        if keyboard_input.pressed(KeyCode::ArrowLeft) {
            direction.x -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowRight) {
            direction.x += 1.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowUp) {
            direction.y += 1.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowDown) {
            direction.y -= 1.0;
        }

        if direction.length_squared() > 0.0 {
            direction = direction.normalize();
            transform.translation += direction * speed * time.delta_seconds();
        }
    }
}
