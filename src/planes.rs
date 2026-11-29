//! A reusable emotional-and-rational perspective shift for civic decisions.

use bevy::prelude::*;
use bevy_ui_widgets::Activate;
use serde::Deserialize;

use crate::AppState;
use crate::campaign::Current;
use crate::i18n::{Fonts, Language, Tr, Ui, ui};
use crate::level::Mode;
use crate::minigame::{Feedback, RoundSummary, finish, mode_is, paragraph, spawn_frame};
use crate::player::LevelCompleted;
use crate::ui_kit::{big_button, button_row};

#[derive(Debug, Clone, Deserialize)]
pub struct PlanesData {
    pub emotional: Tr,
    pub rational: Tr,
    pub integration: Tr,
}

impl PlanesData {
    #[cfg(test)]
    pub fn texts(&self) -> Vec<&Tr> {
        vec![&self.emotional, &self.rational, &self.integration]
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.emotional.en.is_empty()
            || self.rational.en.is_empty()
            || self.integration.en.is_empty()
        {
            return Err("the emotional, rational and integration texts are required".into());
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Plane {
    #[default]
    Emotional,
    Rational,
}

#[derive(Resource, Debug, Default)]
struct PlanesRound {
    current: Plane,
    saw_emotional: bool,
    saw_rational: bool,
}

#[derive(Component)]
struct PlaneName;

#[derive(Component)]
struct PlaneText;

#[derive(Component)]
struct IntegrationText;

#[derive(Component)]
struct IntegrationLabel;

#[derive(Component)]
struct IntegrationPanel;

#[derive(Component)]
struct ReadyControls;

#[derive(Component)]
struct SwitchPlaneButton;

#[derive(Component)]
struct ReadyToVoteButton;

#[derive(Message, Debug, Clone, Copy)]
enum PlanesInput {
    Switch,
    Ready,
}

pub struct PlanesPlugin;

fn is_planes(mode: &Mode) -> bool {
    matches!(mode, Mode::Planes(_))
}

impl Plugin for PlanesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlanesRound>()
            .add_message::<PlanesInput>()
            .add_systems(
                OnEnter(AppState::Minigame),
                (start, spawn).chain().run_if(mode_is(is_planes)),
            )
            .add_systems(
                Update,
                (read_keys, play, paint)
                    .chain()
                    .before(crate::campaign::record_completion)
                    .run_if(in_state(AppState::Minigame))
                    .run_if(crate::pause::not_paused)
                    .distributive_run_if(mode_is(is_planes)),
            )
            .add_observer(read_buttons);
    }
}

fn data<'a>(current: &'a Current<'_>) -> &'a PlanesData {
    match &current.level().data.mode {
        Mode::Planes(data) => data,
        _ => unreachable!("run only in emotional-and-rational challenges"),
    }
}

fn start(mut round: ResMut<PlanesRound>, mut summary: ResMut<RoundSummary>) {
    *round = PlanesRound {
        saw_emotional: true,
        ..default()
    };
    summary.0.clear();
}

fn read_keys(keys: Res<ButtonInput<KeyCode>>, mut input: MessageWriter<PlanesInput>) {
    if keys.any_just_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        input.write(PlanesInput::Switch);
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        input.write(PlanesInput::Ready);
    }
}

fn read_buttons(
    activate: On<Activate>,
    switch: Query<(), With<SwitchPlaneButton>>,
    ready: Query<(), With<ReadyToVoteButton>>,
    mut input: MessageWriter<PlanesInput>,
) {
    if switch.get(activate.entity).is_ok() {
        input.write(PlanesInput::Switch);
    } else if ready.get(activate.entity).is_ok() {
        input.write(PlanesInput::Ready);
    }
}

fn play(
    mut input: MessageReader<PlanesInput>,
    language: Res<Language>,
    mut round: ResMut<PlanesRound>,
    mut summary: ResMut<RoundSummary>,
    mut feedback: MessageWriter<Feedback>,
    mut completed: MessageWriter<LevelCompleted>,
    mut next: ResMut<NextState<AppState>>,
) {
    for action in input.read() {
        match action {
            PlanesInput::Switch => {
                round.current = match round.current {
                    Plane::Emotional => {
                        round.saw_rational = true;
                        Plane::Rational
                    }
                    Plane::Rational => {
                        round.saw_emotional = true;
                        Plane::Emotional
                    }
                };
            }
            PlanesInput::Ready if round.saw_emotional && round.saw_rational => {
                feedback.write(Feedback::Right);
                summary.0 = vec![ui(*language, Ui::PlanesSummary).to_string()];
                finish(summary.0.clone(), &mut summary, &mut completed, &mut next);
            }
            PlanesInput::Ready => {}
        }
    }
}

fn spawn(
    mut commands: Commands,
    current: Current,
    fonts: Res<Fonts>,
    language: Res<Language>,
    round: Res<PlanesRound>,
) {
    let body = spawn_frame(&mut commands, &current, *language, &fonts);
    let content = data(&current);
    commands.entity(body).with_children(|panel| {
        panel.spawn(paragraph(
            ui(*language, Ui::PlanesHowTo),
            17.0,
            Color::srgb(0.78, 0.80, 0.78),
        ));
        panel.spawn((
            Text::new(ui(*language, Ui::PlaneEmotion)),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(22.0),
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.82, 0.38)),
            PlaneName,
        ));
        panel.spawn((
            Text::new(content.emotional.get(*language)),
            crate::hud::text_size(21.0),
            TextLayout::justify(Justify::Center),
            Node {
                max_width: Val::Px(680.0),
                ..default()
            },
            PlaneText,
        ));
        panel
            .spawn((
                Node {
                    display: Display::None,
                    ..default()
                },
                IntegrationPanel,
            ))
            .with_children(|group| {
                group.spawn((
                    Text::new(ui(*language, Ui::PlanesIntegration)),
                    crate::hud::text_size(17.0),
                    TextColor(Color::srgb(0.45, 0.94, 0.66)),
                    IntegrationLabel,
                ));
                group.spawn((
                    Text::new(content.integration.get(*language)),
                    crate::hud::text_size(19.0),
                    TextLayout::justify(Justify::Center),
                    Node {
                        max_width: Val::Px(680.0),
                        ..default()
                    },
                    IntegrationText,
                ));
            });
        panel.spawn((
            button_row(),
            children![big_button(
                ui(*language, Ui::PlanesSwitch),
                &fonts,
                SwitchPlaneButton,
            )],
        ));
        panel.spawn((
            Node {
                display: if round.saw_rational {
                    Display::Flex
                } else {
                    Display::None
                },
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                ..default()
            },
            ReadyControls,
            children![big_button(
                ui(*language, Ui::PlanesReady),
                &fonts,
                ReadyToVoteButton
            )],
        ));
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn paint(
    round: Res<PlanesRound>,
    current: Current,
    language: Res<Language>,
    mut labels: Query<
        &mut Text,
        (
            With<PlaneName>,
            Without<PlaneText>,
            Without<IntegrationText>,
            Without<IntegrationLabel>,
        ),
    >,
    mut texts: Query<
        &mut Text,
        (
            With<PlaneText>,
            Without<PlaneName>,
            Without<IntegrationText>,
            Without<IntegrationLabel>,
        ),
    >,
    mut integration_labels: Query<
        &mut Text,
        (
            With<IntegrationLabel>,
            Without<PlaneName>,
            Without<PlaneText>,
            Without<IntegrationText>,
        ),
    >,
    mut integration_texts: Query<
        &mut Text,
        (
            With<IntegrationText>,
            Without<PlaneName>,
            Without<PlaneText>,
            Without<IntegrationLabel>,
        ),
    >,
    mut integration_panels: Query<&mut Node, With<IntegrationPanel>>,
    mut ready_controls: Query<&mut Node, (With<ReadyControls>, Without<IntegrationPanel>)>,
) {
    if !round.is_changed() && !language.is_changed() {
        return;
    }
    let content = data(&current);
    let (name, text) = match round.current {
        Plane::Emotional => (Ui::PlaneEmotion, content.emotional.get(*language)),
        Plane::Rational => (Ui::PlaneRational, content.rational.get(*language)),
    };
    for mut label in &mut labels {
        label.0 = ui(*language, name).to_string();
    }
    for mut value in &mut texts {
        value.0 = text.to_string();
    }
    for mut label in &mut integration_labels {
        label.0 = ui(*language, Ui::PlanesIntegration).to_string();
    }
    for mut value in &mut integration_texts {
        value.0 = content.integration.get(*language).to_string();
    }
    let complete = round.saw_emotional && round.saw_rational;
    for mut node in &mut integration_panels {
        node.display = if complete {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut node in &mut ready_controls {
        node.display = if complete {
            Display::Flex
        } else {
            Display::None
        };
    }
}
