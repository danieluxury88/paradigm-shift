//! The player: keyboard movement, gravity, jumping and tile collisions.
//!
//! Collisions are resolved one axis at a time: move horizontally and push out
//! of walls, then move vertically and push out of floors and ceilings. Simple,
//! and good enough for a tile-based platformer.

use bevy::prelude::*;

use crate::AppState;
use crate::campaign::Current;
use crate::controls::{PlatformActions, PlatformInputSet};
use crate::lens::{ActiveLens, Lens};
use crate::level::{Cell, LevelGrid, Rules};

const RUN_SPEED: f32 = 220.0;
const JUMP_SPEED: f32 = 520.0;
const GRAVITY: f32 = 1400.0;
const MAX_FALL_SPEED: f32 = 900.0;

/// The movement physics of the level being played: the ordinary values,
/// changed by the level's `rules` (see `level::Rules`). A resource set when
/// a level starts, so `move_player` and the solver use the same numbers and
/// a level that changes its jump never retunes the others.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Physics {
    pub run_speed: f32,
    pub jump_speed: f32,
    pub gravity: f32,
    pub max_fall_speed: f32,
}

impl Default for Physics {
    fn default() -> Self {
        Physics {
            run_speed: RUN_SPEED,
            jump_speed: JUMP_SPEED,
            gravity: GRAVITY,
            max_fall_speed: MAX_FALL_SPEED,
        }
    }
}

impl Physics {
    pub fn for_rules(rules: &Rules) -> Physics {
        Physics {
            jump_speed: JUMP_SPEED * rules.jump,
            ..default()
        }
    }

    /// Horizontal distance of a jump from flat ground back to the same
    /// height, in world units: what a level designer compares gaps with.
    #[cfg(test)]
    pub fn jump_distance(&self) -> f32 {
        self.run_speed * 2.0 * self.jump_speed / self.gravity
    }
}

#[derive(Component, Default, Clone, Reflect)]
#[reflect(Component)]
pub struct Player {
    pub velocity: Vec2,
    pub on_ground: bool,
}

/// What the player is asking for during one frame. Kept separate from device
/// input so the same physics can be driven by keyboard, touch, tests and solver.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MoveInput {
    /// -1 left, 0 none, 1 right.
    pub direction: i8,
    /// Jump was pressed this frame (not held).
    pub jump: bool,
}

/// Sent when the player is put back at the start (fall or R), so other
/// systems can reset the level, e.g. rebuild collapsed straw.
#[derive(Message)]
pub struct Respawned;

/// Asks for the player to be put back at the start, like a fall: sent by a
/// level's hazards (a rising tide, a time limit running out).
#[derive(Message)]
pub struct SendBack;

/// Sent when the player leaves the ground with a jump.
#[derive(Message)]
pub struct Jumped;

/// Sent when the player touches the ground after being in the air.
#[derive(Message)]
pub struct Landed;

/// Sent when the player touches the goal: the level was really solved (the
/// development skip key does not send it).
#[derive(Message)]
pub struct LevelCompleted;

impl Player {
    /// Half width and half height of the player's collision box.
    pub const HALF_SIZE: Vec2 = Vec2::new(11.0, 14.0);
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Respawned>()
            .add_message::<SendBack>()
            .add_message::<LevelCompleted>()
            .add_message::<Jumped>()
            .add_message::<Landed>()
            .init_resource::<PlatformActions>()
            .init_resource::<Physics>()
            .add_systems(
                OnEnter(AppState::Playing),
                (set_physics, spawn_player.after(crate::level::spawn_level)),
            )
            .add_systems(
                Update,
                (
                    move_player.after(PlatformInputSet),
                    respawn_if_fallen,
                    reach_goal,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(crate::pause::not_paused),
            );
    }
}

/// Reads the level's rules into the `Physics` resource.
fn set_physics(current: Current, mut physics: ResMut<Physics>) {
    *physics = Physics::for_rules(&current.level().data.rules);
}

fn spawn_player(mut commands: Commands, grid: Res<LevelGrid>, art: Res<crate::art::ArtBank>) {
    let start = grid.find(Cell::Start).expect("validated at startup");
    commands.spawn((
        Player::default(),
        crate::art::PlayerLook::default(),
        // `art::animate_player` picks the pose every frame.
        Sprite {
            image: art
                .player
                .get(&crate::draw::Pose::Stand)
                .cloned()
                .unwrap_or_default(),
            custom_size: Some(Player::HALF_SIZE * 2.0),
            ..default()
        },
        Transform::from_translation(start.extend(1.0)),
        DespawnOnExit(AppState::Playing),
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    actions: Res<PlatformActions>,
    grid: Res<LevelGrid>,
    lens: Res<ActiveLens>,
    physics: Res<Physics>,
    mut query: Query<(&mut Player, &mut Transform)>,
    mut jumped: MessageWriter<Jumped>,
    mut landed: MessageWriter<Landed>,
) {
    let Ok((mut player, mut transform)) = query.single_mut() else {
        return;
    };
    let left = keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) || actions.direction < 0;
    let right = keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) || actions.direction > 0;
    let input = MoveInput {
        direction: match (left, right) {
            (true, false) => -1,
            (false, true) => 1,
            _ => 0,
        },
        jump: actions.jump_just_pressed
            || keys.any_just_pressed([KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW]),
    };
    if input.jump && player.on_ground {
        jumped.write(Jumped);
    }
    let was_on_ground = player.on_ground;
    let mut position = transform.translation.truncate();
    step(
        &mut position,
        &mut player,
        input,
        &grid,
        lens.0,
        &physics,
        time.delta_secs(),
    );
    transform.translation = position.extend(transform.translation.z);
    if player.on_ground && !was_on_ground {
        landed.write(Landed);
    }
}

/// One frame of movement physics: pure, so the game, the tests and the level
/// solver all share exactly the same rules.
pub fn step(
    position: &mut Vec2,
    player: &mut Player,
    input: MoveInput,
    grid: &LevelGrid,
    lens: Lens,
    physics: &Physics,
    delta: f32,
) {
    // Cap the time step so a slow frame cannot make the player skip through a tile.
    let dt = delta.min(1.0 / 30.0);

    player.velocity.x = physics.run_speed * f32::from(input.direction);
    if input.jump && player.on_ground {
        player.velocity.y = physics.jump_speed;
    }
    player.velocity.y = (player.velocity.y - physics.gravity * dt).max(-physics.max_fall_speed);

    // Horizontal pass.
    let horizontal_direction = player.velocity.x;
    position.x += horizontal_direction * dt;
    let mut horizontal_collision: Option<f32> = None;
    for (col, row, cell) in grid.cells_in_box(*position, Player::HALF_SIZE) {
        if !cell.is_solid_in(lens) {
            continue;
        }
        let tile = grid.cell_center(col, row);
        let limit = crate::TILE / 2.0 + Player::HALF_SIZE.x;
        let contact = if horizontal_direction > 0.0 {
            tile.x - limit
        } else {
            tile.x + limit
        };
        horizontal_collision = Some(match horizontal_collision {
            Some(previous) if horizontal_direction > 0.0 => previous.min(contact),
            Some(previous) => previous.max(contact),
            None => contact,
        });
    }
    if let Some(contact) = horizontal_collision {
        position.x = contact;
        player.velocity.x = 0.0;
    }

    // Vertical pass.
    let previous_feet = position.y - Player::HALF_SIZE.y;
    let previous_head = position.y + Player::HALF_SIZE.y;
    let horizontal_position = position.x;
    position.y += player.velocity.y * dt;
    player.on_ground = false;
    for (col, row, cell) in grid.cells_in_box(*position, Player::HALF_SIZE) {
        if !cell.is_solid_in(lens) {
            continue;
        }
        let tile = grid.cell_center(col, row);
        let tile_top = tile.y + crate::TILE / 2.0;
        let tile_bottom = tile.y - crate::TILE / 2.0;
        if player.velocity.y <= 0.0 && previous_feet >= tile_top {
            position.y = tile_top + Player::HALF_SIZE.y;
            player.on_ground = true;
            player.velocity.y = 0.0;
        } else if player.velocity.y > 0.0 && previous_head <= tile_bottom {
            position.y = tile_bottom - Player::HALF_SIZE.y;
            player.velocity.y = 0.0;
        } else {
            // Vertical movement entered the side of a tile. Keep the player
            // out of the wall instead of treating it like a floor or ceiling.
            let side = crate::TILE / 2.0 + Player::HALF_SIZE.x;
            position.x = if horizontal_position <= tile.x {
                tile.x - side
            } else {
                tile.x + side
            };
            player.velocity.x = 0.0;
        }
    }
}

/// True when a player box at `position` touches the goal.
pub fn touches_goal(grid: &LevelGrid, position: Vec2) -> bool {
    grid.cells_in_box(position, Player::HALF_SIZE)
        .iter()
        .any(|&(_, _, cell)| cell == Cell::Goal)
}

/// Falling into the void, pressing R or a hazard's `SendBack` puts the
/// player back at the start.
pub fn respawn_if_fallen(
    keys: Res<ButtonInput<KeyCode>>,
    mut send_back: MessageReader<SendBack>,
    grid: Res<LevelGrid>,
    mut query: Query<(&mut Player, &mut Transform)>,
    mut respawned: MessageWriter<Respawned>,
) {
    let Ok((mut player, mut transform)) = query.single_mut() else {
        return;
    };
    let fell = transform.translation.y < grid.bottom() - crate::TILE * 2.0;
    let sent_back = send_back.read().count() > 0;
    if fell || sent_back || keys.just_pressed(KeyCode::KeyR) {
        let start = grid.find(Cell::Start).expect("validated at startup");
        transform.translation = start.extend(transform.translation.z);
        player.velocity = Vec2::ZERO;
        respawned.write(Respawned);
    }
}

pub fn reach_goal(
    grid: Res<LevelGrid>,
    query: Query<&Transform, With<Player>>,
    mut next: ResMut<NextState<AppState>>,
    mut completed: MessageWriter<LevelCompleted>,
) {
    let Ok(transform) = query.single() else {
        return;
    };
    if touches_goal(&grid, transform.translation.truncate()) {
        completed.write(LevelCompleted);
        next.set(AppState::Card);
    }
}
