//! Visual effects: the presentation layer of a level. A level lists them in
//! its `.ron` file (`effects: [...]`); they are drawn and animated here and
//! never take part in collisions, the solver or the rules, so a level can
//! gain or lose an effect without changing how it plays.

use bevy::prelude::*;
use serde::Deserialize;

use crate::AppState;
use crate::TILE;
use crate::campaign::Current;
use crate::level::LevelGrid;

/// One decoration, placed by map cell `(column, row)` like the map itself.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum VisualEffect {
    /// A twinkling star: a mark that appears on neither lens's map.
    Star((usize, usize)),
}

/// A spawned star; `.0` offsets its twinkle so several stars do not pulse
/// in step.
#[derive(Component)]
struct Twinkle(f32);

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Playing),
            spawn_effects.after(crate::level::spawn_level),
        )
        .add_systems(Update, twinkle.run_if(in_state(AppState::Playing)));
    }
}

const STAR: Color = Color::srgb(1.0, 0.93, 0.55);

fn spawn_effects(mut commands: Commands, current: Current, grid: Res<LevelGrid>) {
    for (index, effect) in current.level().data.effects.iter().enumerate() {
        match *effect {
            VisualEffect::Star((col, row)) => {
                let center = grid.cell_center(col, row);
                // Two squares, one turned 45°, read as an eight-pointed star.
                commands
                    .spawn((
                        Twinkle(index as f32 * 1.7),
                        Transform::from_translation(center.extend(0.5)),
                        Visibility::default(),
                        DespawnOnExit(AppState::Playing),
                    ))
                    .with_children(|star| {
                        for angle in [0.0, std::f32::consts::FRAC_PI_4] {
                            star.spawn((
                                Sprite::from_color(STAR, Vec2::splat(TILE * 0.42)),
                                Transform::from_rotation(Quat::from_rotation_z(angle)),
                            ));
                        }
                    });
            }
        }
    }
}

fn twinkle(time: Res<Time>, mut stars: Query<(&Twinkle, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (phase, mut transform) in &mut stars {
        let pulse = (t * 2.4 + phase.0).sin();
        transform.scale = Vec3::splat(1.0 + 0.18 * pulse);
        transform.rotation = Quat::from_rotation_z(t * 0.6 + phase.0);
    }
}
