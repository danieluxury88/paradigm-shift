//! The first challenge: fire while a rotating angle points toward the good.

use bevy::prelude::*;
use bevy::ui::UiTransform;
use bevy_ui_widgets::Activate;
use serde::Deserialize;

use crate::AppState;
use crate::campaign::Current;
#[cfg(test)]
use crate::i18n::Tr;
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::level::Mode;
use crate::minigame::{Feedback, RoundSummary, finish, mode_is, paragraph, spawn_frame};
use crate::player::LevelCompleted;
use crate::ui_kit::{big_button, button_row};

/// Angle challenge settings authored in a level file.
#[derive(Debug, Clone, Deserialize)]
pub struct AimData {
    pub target_degrees: f32,
    #[serde(default = "default_tolerance")]
    pub tolerance_degrees: f32,
    #[serde(default = "default_speed")]
    pub sweep_speed: f32,
}

fn default_tolerance() -> f32 {
    12.0
}

fn default_speed() -> f32 {
    32.0
}

impl AimData {
    #[cfg(test)]
    pub fn texts(&self) -> Vec<&Tr> {
        Vec::new()
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(-65.0..=65.0).contains(&self.target_degrees) {
            return Err("the aim target must be inside the rotating arc".into());
        }
        if !(1.0..=15.0).contains(&self.tolerance_degrees) {
            return Err("aim tolerance must be between 1 and 15 degrees".into());
        }
        if !(10.0..=180.0).contains(&self.sweep_speed) {
            return Err("aim sweep speed must be between 10 and 180 degrees per second".into());
        }
        Ok(())
    }
}

#[derive(Resource, Debug, Default)]
struct AimRound {
    elapsed: f32,
    angle: f32,
    locked: bool,
    hit: Option<bool>,
}

#[derive(Component)]
struct AimArm;

#[derive(Component)]
struct AimReadout;

#[derive(Component)]
struct ShootButton;

#[derive(Component)]
struct AgainButton;

#[derive(Component)]
struct ShootControls;

#[derive(Component)]
struct AgainControls;

#[derive(Component)]
struct MissMessage;

#[derive(Message, Debug, Clone, Copy)]
enum AimInput {
    Shoot,
    Again,
}

pub struct AimPlugin;

fn is_aim(mode: &Mode) -> bool {
    matches!(mode, Mode::Aim(_))
}

impl Plugin for AimPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AimRound>()
            .add_message::<AimInput>()
            .add_systems(
                OnEnter(AppState::Minigame),
                (start, spawn).chain().run_if(mode_is(is_aim)),
            )
            .add_systems(
                Update,
                (tick, read_keys, play, paint)
                    .chain()
                    .before(crate::campaign::record_completion)
                    .run_if(in_state(AppState::Minigame))
                    .run_if(crate::pause::not_paused)
                    .distributive_run_if(mode_is(is_aim)),
            )
            .add_observer(read_buttons);
    }
}

fn data<'a>(current: &'a Current<'_>) -> &'a AimData {
    match &current.level().data.mode {
        Mode::Aim(data) => data,
        _ => unreachable!("run only in aiming levels"),
    }
}

fn start(mut round: ResMut<AimRound>, mut summary: ResMut<RoundSummary>) {
    *round = AimRound {
        angle: -65.0,
        ..default()
    };
    summary.0.clear();
}

fn tick(time: Res<Time>, current: Current, mut round: ResMut<AimRound>) {
    if round.locked {
        return;
    }
    round.elapsed += time.delta_secs();
    let arc = 130.0;
    let phase = (round.elapsed * data(&current).sweep_speed).rem_euclid(arc * 2.0);
    round.angle = if phase <= arc {
        -65.0 + phase
    } else {
        65.0 - (phase - arc)
    };
}

fn read_keys(keys: Res<ButtonInput<KeyCode>>, mut input: MessageWriter<AimInput>) {
    if keys.any_just_pressed([KeyCode::Space, KeyCode::Enter, KeyCode::NumpadEnter]) {
        input.write(AimInput::Shoot);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        input.write(AimInput::Again);
    }
}

fn read_buttons(
    activate: On<Activate>,
    shoot: Query<(), With<ShootButton>>,
    again: Query<(), With<AgainButton>>,
    mut input: MessageWriter<AimInput>,
) {
    if shoot.get(activate.entity).is_ok() {
        input.write(AimInput::Shoot);
    } else if again.get(activate.entity).is_ok() {
        input.write(AimInput::Again);
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut input: MessageReader<AimInput>,
    current: Current,
    language: Res<Language>,
    mut round: ResMut<AimRound>,
    mut summary: ResMut<RoundSummary>,
    mut feedback: MessageWriter<Feedback>,
    mut completed: MessageWriter<LevelCompleted>,
    mut next: ResMut<NextState<AppState>>,
) {
    let settings = data(&current);
    for event in input.read() {
        match event {
            AimInput::Again => {
                round.elapsed = 0.0;
                round.angle = -65.0;
                round.locked = false;
                round.hit = None;
            }
            AimInput::Shoot if !round.locked => {
                round.locked = true;
                let hit =
                    (round.angle - settings.target_degrees).abs() <= settings.tolerance_degrees;
                round.hit = Some(hit);
                if hit {
                    feedback.write(Feedback::Right);
                    summary.0 = vec![ui(*language, Ui::AimSummary).to_string()];
                    finish(summary.0.clone(), &mut summary, &mut completed, &mut next);
                } else {
                    feedback.write(Feedback::Wrong);
                }
            }
            AimInput::Shoot => {}
        }
    }
}

fn spawn(
    mut commands: Commands,
    current: Current,
    fonts: Res<Fonts>,
    round: Res<AimRound>,
    language: Res<Language>,
) {
    let body = spawn_frame(&mut commands, &current, *language, &fonts);
    let settings = data(&current);
    commands.entity(body).with_children(|panel| {
        panel.spawn(paragraph(
            ui(*language, Ui::AimHowTo),
            17.0,
            Color::srgb(0.78, 0.80, 0.78),
        ));
        let marker_x = 160.0 + 88.0 * settings.target_degrees.to_radians().sin();
        let marker_y = 105.0 - 88.0 * settings.target_degrees.to_radians().cos();
        panel
            .spawn((
                Node {
                    position_type: PositionType::Relative,
                    width: Val::Px(320.0),
                    height: Val::Px(210.0),
                    align_self: AlignSelf::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.08, 0.10, 0.12)),
            ))
            .with_children(|field| {
                field.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(marker_x - 7.0),
                        top: Val::Px(marker_y - 7.0),
                        width: Val::Px(14.0),
                        height: Val::Px(14.0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.45, 0.94, 0.66)),
                ));
                field.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(158.0),
                        top: Val::Px(15.0),
                        width: Val::Px(4.0),
                        height: Val::Px(180.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(1.0, 0.82, 0.34)),
                    UiTransform::from_rotation(Rot2::degrees(round.angle)),
                    AimArm,
                ));
                field.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(151.0),
                        top: Val::Px(98.0),
                        width: Val::Px(18.0),
                        height: Val::Px(18.0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.92, 0.90, 0.82)),
                ));
            });
        panel.spawn((
            Text::new(format!("{:.0}°", round.angle)),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(22.0),
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.82, 0.38)),
            AimReadout,
        ));
        panel
            .spawn((
                Node {
                    display: Display::None,
                    ..default()
                },
                MissMessage,
            ))
            .with_children(|message| {
                message.spawn(paragraph(
                    ui(*language, Ui::AimMiss),
                    19.0,
                    Color::srgb(0.98, 0.55, 0.42),
                ));
            });
        panel
            .spawn((button_row(), ShootControls))
            .with_children(|row| {
                row.spawn(big_button(ui(*language, Ui::AimShoot), &fonts, ShootButton));
            });
        panel
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(12.0),
                    row_gap: Val::Px(10.0),
                    display: Display::None,
                    ..default()
                },
                AgainControls,
            ))
            .with_children(|row| {
                row.spawn(big_button(ui(*language, Ui::AimAgain), &fonts, AgainButton));
            });
    });
}

#[allow(clippy::type_complexity)]
fn paint(
    round: Res<AimRound>,
    mut arms: Query<&mut UiTransform, With<AimArm>>,
    mut readouts: Query<&mut Text, With<AimReadout>>,
    mut shoot_controls: Query<&mut Node, (With<ShootControls>, Without<AgainControls>)>,
    mut again_controls: Query<&mut Node, (With<AgainControls>, Without<ShootControls>)>,
    mut miss_messages: Query<
        &mut Node,
        (
            With<MissMessage>,
            Without<ShootControls>,
            Without<AgainControls>,
        ),
    >,
) {
    for mut arm in &mut arms {
        arm.rotation = Rot2::degrees(round.angle);
    }
    for mut readout in &mut readouts {
        readout.0 = format!("{:.0}°", round.angle);
    }
    let missed = round.hit == Some(false);
    for mut node in &mut shoot_controls {
        node.display = if round.hit.is_none() {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut node in &mut again_controls {
        node.display = if missed { Display::Flex } else { Display::None };
    }
    for mut node in &mut miss_messages {
        node.display = if missed { Display::Flex } else { Display::None };
    }
}
