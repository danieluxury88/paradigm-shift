//! Camera framing: keep the current level visible when the game window resizes.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::AppState;
use crate::TILE;
use crate::level::LevelGrid;

#[derive(Component)]
struct GameCamera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera).add_systems(
            Update,
            fit_camera_to_level.run_if(in_state(AppState::Playing)),
        );
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, GameCamera));
}

fn fit_camera_to_level(
    windows: Query<&Window, With<PrimaryWindow>>,
    grid: Res<LevelGrid>,
    mut projections: Query<&mut Projection, With<GameCamera>>,
) {
    if grid.width == 0 || grid.height == 0 {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let width = window.width().max(1.0);
    let height = window.height().max(1.0);
    let level_width = grid.width as f32 * TILE;
    let level_height = grid.height as f32 * TILE;
    let scale = (level_width / width).max(level_height / height) * 1.12;

    for mut projection in &mut projections {
        if let Projection::Orthographic(orthographic) = &mut *projection
            && (orthographic.scale - scale).abs() > f32::EPSILON
        {
            orthographic.scale = scale;
        }
    }
}
