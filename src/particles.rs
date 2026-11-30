//! Particle effects: small sprites that fly, fade and vanish. They answer
//! the messages the game already sends (jump, landing, SHIFT, respawn, a
//! collected star, the Steelman), the way `audio.rs` does, so no gameplay
//! module knows about them.

use bevy::prelude::*;

use crate::AppState;
use crate::art::{ArtBank, ParticleLook};
use crate::effects::StarCollected;
use crate::gadgets::{ReinforceFailed, Reinforced};
use crate::lens::{ActiveLens, STEEL, ShiftBlocked, Shifted};
use crate::player::{Jumped, Landed, Player, Respawned};

/// One particle: it moves, falls if it has `gravity`, grows or shrinks
/// from `size.0` to `size.1` and fades out over its `life`.
#[derive(Component)]
struct Particle {
    velocity: Vec2,
    gravity: f32,
    age: f32,
    life: f32,
    size: (f32, f32),
    alpha: f32,
}

/// What a burst of particles looks like.
struct Burst {
    look: ParticleLook,
    color: Color,
    count: usize,
    /// Speed range, in world units per second.
    speed: (f32, f32),
    /// Direction range, in radians (0 is right, π/2 is up).
    angle: (f32, f32),
    gravity: f32,
    life: f32,
    size: (f32, f32),
}

/// A small repeatable random generator, so bursts vary without a dependency.
#[derive(Resource)]
struct Dice(u32);

impl Dice {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 & 0xffff) as f32 / 65_535.0
    }

    fn between(&mut self, (low, high): (f32, f32)) -> f32 {
        low + (high - low) * self.next()
    }
}

pub struct ParticlesPlugin;

impl Plugin for ParticlesPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Dice(0x9e37_79b9)).add_systems(
            Update,
            (spawn_bursts, move_particles)
                .chain()
                .after(crate::player::respawn_if_fallen)
                .run_if(in_state(AppState::Playing))
                .run_if(crate::pause::not_paused),
        );
    }
}

const DUST: Color = Color::srgba(0.9, 0.9, 0.88, 0.7);
const GOLD: Color = Color::srgb(1.0, 0.88, 0.42);
const BLOCKED: Color = Color::srgb(0.95, 0.35, 0.3);

/// Everything that makes particles this frame.
#[derive(bevy::ecs::system::SystemParam)]
struct Cues<'w, 's> {
    jumped: MessageReader<'w, 's, Jumped>,
    landed: MessageReader<'w, 's, Landed>,
    shifted: MessageReader<'w, 's, Shifted>,
    blocked: MessageReader<'w, 's, ShiftBlocked>,
    respawned: MessageReader<'w, 's, Respawned>,
    stars: MessageReader<'w, 's, StarCollected>,
    reinforced: MessageReader<'w, 's, Reinforced>,
    reinforce_failed: MessageReader<'w, 's, ReinforceFailed>,
}

fn spawn_bursts(
    mut commands: Commands,
    bank: Res<ArtBank>,
    lens: Res<ActiveLens>,
    mut dice: ResMut<Dice>,
    mut cues: Cues,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    let center = player.translation.truncate();
    let feet = center - Vec2::new(0.0, Player::HALF_SIZE.y);
    let dust = |count, angle| Burst {
        look: ParticleLook::Puff,
        color: DUST,
        count,
        speed: (30.0, 90.0),
        angle,
        gravity: -40.0,
        life: 0.4,
        size: (16.0, 8.0),
    };
    let mut bursts: Vec<(Vec2, Burst)> = Vec::new();
    if cues.jumped.read().count() > 0 {
        bursts.push((feet, dust(6, (0.0, std::f32::consts::PI))));
    }
    if cues.landed.read().count() > 0 {
        // Sideways along the ground.
        bursts.push((feet, dust(8, (-0.3, std::f32::consts::PI + 0.3))));
    }
    if cues.shifted.read().count() > 0 {
        let color = lens.0.color();
        bursts.push((
            center,
            Burst {
                look: ParticleLook::Ring,
                color,
                count: 1,
                speed: (0.0, 0.0),
                angle: (0.0, 0.0),
                gravity: 0.0,
                life: 0.45,
                size: (12.0, 120.0),
            },
        ));
        bursts.push((
            center,
            Burst {
                look: ParticleLook::Spark,
                color,
                count: 10,
                speed: (80.0, 180.0),
                angle: (0.0, std::f32::consts::TAU),
                gravity: 0.0,
                life: 0.4,
                size: (16.0, 4.0),
            },
        ));
    }
    let failures = cues.blocked.read().count() + cues.reinforce_failed.read().count();
    if failures > 0 {
        bursts.push((
            center,
            Burst {
                look: ParticleLook::Puff,
                color: BLOCKED,
                count: 6,
                speed: (40.0, 80.0),
                angle: (0.0, std::f32::consts::TAU),
                gravity: 0.0,
                life: 0.3,
                size: (8.0, 2.0),
            },
        ));
    }
    if cues.respawned.read().count() > 0 {
        bursts.push((
            center,
            Burst {
                look: ParticleLook::Ring,
                color: Color::WHITE,
                count: 1,
                speed: (0.0, 0.0),
                angle: (0.0, 0.0),
                gravity: 0.0,
                life: 0.4,
                size: (80.0, 10.0),
            },
        ));
    }
    let sparkle = |color, count| Burst {
        look: ParticleLook::Spark,
        color,
        count,
        speed: (60.0, 160.0),
        angle: (0.0, std::f32::consts::TAU),
        gravity: -120.0,
        life: 0.7,
        size: (20.0, 4.0),
    };
    for star in cues.stars.read() {
        bursts.push((star.0, sparkle(GOLD, 16)));
    }
    if cues.reinforced.read().count() > 0 {
        bursts.push((center, sparkle(STEEL, 14)));
    }

    for (at, burst) in bursts {
        for _ in 0..burst.count {
            let angle = dice.between(burst.angle);
            let speed = dice.between(burst.speed);
            commands.spawn((
                Particle {
                    velocity: Vec2::from_angle(angle) * speed,
                    gravity: burst.gravity,
                    age: 0.0,
                    life: burst.life * dice.between((0.8, 1.2)),
                    size: burst.size,
                    alpha: burst.color.alpha(),
                },
                Sprite {
                    image: bank.particle(burst.look),
                    color: burst.color,
                    custom_size: Some(Vec2::splat(burst.size.0)),
                    ..default()
                },
                // In front of the tiles and the player.
                Transform::from_translation(at.extend(2.0)),
                DespawnOnExit(AppState::Playing),
            ));
        }
    }
}

fn move_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Particle, &mut Sprite, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut particle, mut sprite, mut transform) in &mut particles {
        particle.age += dt;
        let progress = particle.age / particle.life;
        if progress >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let gravity = particle.gravity;
        particle.velocity.y += gravity * dt;
        transform.translation += (particle.velocity * dt).extend(0.0);
        let size = particle.size.0 + (particle.size.1 - particle.size.0) * progress;
        sprite.custom_size = Some(Vec2::splat(size));
        sprite.color.set_alpha(particle.alpha * (1.0 - progress));
    }
}
