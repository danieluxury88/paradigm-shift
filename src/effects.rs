//! Level effects: visual marks and collectibles placed by cell in level data.

use bevy::prelude::*;
use serde::Deserialize;

use crate::AppState;
use crate::TILE;
use crate::campaign::{Current, Progress};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::level::LevelGrid;
use crate::player::Player;

/// One decoration, placed by map cell `(column, row)` like the map itself.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum VisualEffect {
    /// A twinkling star: a mark that appears on neither lens's map.
    Star { id: String, at: (usize, usize) },
}

/// A spawned star; `.0` offsets its twinkle so several stars do not pulse
/// in step.
#[derive(Component)]
struct Twinkle(f32);

#[derive(Component)]
struct CollectibleStar(String);

#[derive(Component)]
struct CollectionNotice(Timer);

/// Sent when a star is collected, with where it was: for sound and sparkles.
#[derive(Message)]
pub struct StarCollected(pub Vec2);

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<StarCollected>()
            .add_systems(
                OnEnter(AppState::Playing),
                spawn_effects.after(crate::level::spawn_level),
            )
            .add_systems(
                Update,
                (twinkle, collect_stars, expire_notice)
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(crate::pause::not_paused),
            );
    }
}

const STAR: Color = Color::srgb(1.0, 0.93, 0.55);

fn spawn_effects(
    mut commands: Commands,
    current: Current,
    grid: Res<LevelGrid>,
    art: Res<crate::art::ArtBank>,
) {
    for (index, effect) in current.level().data.effects.iter().enumerate() {
        match effect {
            VisualEffect::Star { id, at: (col, row) } => {
                let key = format!("{}:{id}", current.level().id);
                if current.progress.collectibles.contains(&key) {
                    continue;
                }
                let center = grid.cell_center(*col, *row);
                commands.spawn((
                    Twinkle(index as f32 * 1.7),
                    CollectibleStar(key),
                    Sprite {
                        image: art.star.clone(),
                        color: STAR,
                        custom_size: Some(Vec2::splat(TILE * 0.7)),
                        ..default()
                    },
                    Transform::from_translation(center.extend(0.5)),
                    DespawnOnExit(AppState::Playing),
                ));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_stars(
    mut commands: Commands,
    mut stars: Query<(Entity, &CollectibleStar, &Transform)>,
    player: Query<&Transform, With<Player>>,
    mut progress: ResMut<Progress>,
    language: Res<Language>,
    fonts: Res<Fonts>,
    notices: Query<Entity, With<CollectionNotice>>,
    mut collected: MessageWriter<StarCollected>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    let player_position = player.translation.truncate();
    for (entity, star, transform) in &mut stars {
        // Give the collectible a generous grab radius so a near pass still
        // feels like a successful pickup, especially during a phone jump.
        if player_position.distance(transform.translation.truncate()) > TILE * 1.0 {
            continue;
        }
        if !progress.collectibles.insert(star.0.clone()) {
            commands.entity(entity).despawn();
            continue;
        }
        commands.entity(entity).despawn();
        collected.write(StarCollected(transform.translation.truncate()));
        for notice in &notices {
            commands.entity(notice).despawn();
        }
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Text::new(format!(
                "{} · {} {}",
                ui(*language, Ui::StarCollected),
                progress.collectibles.len(),
                ui(*language, Ui::Insights)
            )),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(20.0),
                ..default()
            },
            TextColor(Color::srgb(1.0, 0.88, 0.42)),
            CollectionNotice(Timer::from_seconds(2.8, TimerMode::Once)),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

fn expire_notice(
    mut commands: Commands,
    time: Res<Time>,
    mut notices: Query<(Entity, &mut CollectionNotice)>,
) {
    for (entity, mut notice) in &mut notices {
        notice.0.tick(time.delta());
        if notice.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn twinkle(time: Res<Time>, mut stars: Query<(&Twinkle, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (phase, mut transform) in &mut stars {
        let pulse = (t * 2.4 + phase.0).sin();
        transform.scale = Vec3::splat(1.0 + 0.18 * pulse);
        // A gentle sway rather than a spin: the star keeps pointing up.
        transform.rotation = Quat::from_rotation_z(0.25 * (t * 1.5 + phase.0).sin());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::Campaign;

    #[test]
    fn declared_star_ids_are_stable_and_unique_in_campaign() {
        let campaign = Campaign::load();
        let mut ids = std::collections::BTreeSet::new();
        for level in &campaign.levels {
            for effect in &level.data.effects {
                let VisualEffect::Star { id, .. } = effect;
                assert!(!id.is_empty(), "level {} has an empty star id", level.id);
                assert!(
                    ids.insert(format!("{}:{id}", level.id)),
                    "duplicate star id {id}"
                );
            }
        }
    }
}
