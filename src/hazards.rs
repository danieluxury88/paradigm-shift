//! Hazards: the parts of a level's `rules` that change with time.
//!
//! - `rising`: noise climbs from the bottom of the map; touching it sends
//!   the player back to the start, like a fall.
//! - `time_limit`: a countdown; when it runs out the player starts over.
//!
//! Both restart with the player. The clock here, `Pressure`, counts from
//! the last (re)start, unlike the level timer, which keeps running across
//! falls. The solver models the same rules (`Rising::catches`, the limit),
//! so the tests prove these levels can be finished in time.

use bevy::prelude::*;

use crate::AppState;
use crate::campaign::Current;
use crate::hud::{HudSlot, Slot, new_slot};
use crate::i18n::{Language, Ui, ui};
use crate::level::LevelGrid;
use crate::player::{Player, Respawned, SendBack};

/// Seconds since the player last (re)started this level.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Pressure(pub f32);

#[derive(Component)]
struct Tide;

#[derive(Component)]
struct CountdownText;

pub struct HazardsPlugin;

impl Plugin for HazardsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pressure>()
            .add_systems(OnEnter(AppState::Playing), (reset, spawn_tide))
            .add_systems(
                Update,
                (
                    restart_on_respawn,
                    apply_pressure,
                    draw_tide,
                    spawn_countdown,
                    show_countdown,
                )
                    .chain()
                    .after(crate::player::move_player)
                    .before(crate::player::respawn_if_fallen)
                    .run_if(in_state(AppState::Playing))
                    .run_if(crate::pause::not_paused),
            );
    }
}

fn reset(mut pressure: ResMut<Pressure>) {
    pressure.0 = 0.0;
}

fn restart_on_respawn(mut respawned: MessageReader<Respawned>, mut pressure: ResMut<Pressure>) {
    if respawned.read().count() > 0 {
        pressure.0 = 0.0;
    }
}

/// Advances the clock, then sends the player back if a hazard caught them.
fn apply_pressure(
    time: Res<Time>,
    current: Current,
    grid: Res<LevelGrid>,
    player: Query<&Transform, With<Player>>,
    mut pressure: ResMut<Pressure>,
    mut send_back: MessageWriter<SendBack>,
) {
    let rules = current.level().data.rules;
    if rules.rising.is_none() && rules.time_limit.is_none() {
        return;
    }
    pressure.0 += time.delta_secs();
    let Ok(transform) = player.single() else {
        return;
    };
    let caught = rules
        .rising
        .is_some_and(|rising| rising.catches(&grid, pressure.0, transform.translation.truncate()));
    let late = rules.time_limit.is_some_and(|limit| pressure.0 > limit);
    if caught || late {
        send_back.write(SendBack);
    }
}

fn spawn_tide(mut commands: Commands, current: Current) {
    if current.level().data.rules.rising.is_some() {
        commands.spawn((
            Tide,
            Sprite::from_color(Color::srgba(0.75, 0.75, 0.80, 0.35), Vec2::ONE),
            Transform::from_xyz(0.0, 0.0, 2.0),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// The noise is a band from the map's bottom to the hazard's top; it
/// flickers a little, like static.
fn draw_tide(
    time: Res<Time>,
    current: Current,
    grid: Res<LevelGrid>,
    pressure: Res<Pressure>,
    mut tide: Query<(&mut Transform, &mut Sprite), With<Tide>>,
) {
    let Some(rising) = current.level().data.rules.rising else {
        return;
    };
    let Ok((mut transform, mut sprite)) = tide.single_mut() else {
        return;
    };
    let bottom = grid.bottom() - crate::TILE * 2.0;
    let height = (rising.top(&grid, pressure.0) - bottom).max(0.0);
    let width = grid.width as f32 * crate::TILE;
    sprite.custom_size = Some(Vec2::new(width, height));
    transform.translation.y = bottom + height / 2.0;
    let flicker = 0.30 + 0.08 * (time.elapsed_secs() * 23.0).sin().abs();
    sprite.color = Color::srgba(0.75, 0.75, 0.80, flicker);
}

fn spawn_countdown(
    mut commands: Commands,
    slots: Query<(Entity, &HudSlot), Added<HudSlot>>,
    current: Current,
) {
    if current.level().data.rules.time_limit.is_none() {
        return;
    }
    let Some(slot) = new_slot(&slots, Slot::Pressure) else {
        return;
    };
    commands.entity(slot).with_child((
        Text::new(""),
        crate::hud::text_size(18.0),
        TextColor(Color::srgb(0.95, 0.55, 0.35)),
        CountdownText,
    ));
}

fn show_countdown(
    current: Current,
    pressure: Res<Pressure>,
    language: Res<Language>,
    mut text: Query<&mut Text, With<CountdownText>>,
) {
    let Some(limit) = current.level().data.rules.time_limit else {
        return;
    };
    for mut text in &mut text {
        let left = (limit - pressure.0).max(0.0).ceil();
        text.0 = format!("{}: {left:.0} s", ui(*language, Ui::TimeLeft));
    }
}
