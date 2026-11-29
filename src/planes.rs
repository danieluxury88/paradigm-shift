//! A reusable emotional-and-rational perspective shift for civic decisions.
//!
//! The round has three steps: SHIFT between the two planes until both have
//! been read; then classify short statements drawn from them — which tells a
//! person's stake, which is a fact that can be checked; then read the
//! integration text and continue. A pick of the wrong kind only sounds wrong:
//! the round is a reflection, not a test.

use bevy::prelude::*;
use bevy_ui_widgets::Activate;
use serde::Deserialize;

use crate::AppState;
use crate::campaign::Current;
use crate::i18n::{Fonts, Language, Tr, Ui, ui};
use crate::level::Mode;
use crate::minigame::{
    Feedback, MinigameRoot, RoundSummary, finish, mode_is, paragraph, spawn_frame,
};
use crate::player::LevelCompleted;
use crate::ui_kit::{big_button, button_row};

#[derive(Debug, Clone, Deserialize)]
pub struct PlanesData {
    pub emotional: Tr,
    pub rational: Tr,
    pub integration: Tr,
    /// Short statements drawn from both planes. The player picks the one
    /// that tells a person's stake, then the one that can be checked.
    pub picks: Vec<PlanesPick>,
}

/// One statement to classify during the round.
#[derive(Debug, Clone, Deserialize)]
pub struct PlanesPick {
    pub text: Tr,
    pub kind: PickKind,
}

/// Whether a statement tells a person's stake or a fact that can be checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum PickKind {
    Stake,
    Fact,
}

impl PlanesData {
    #[cfg(test)]
    pub fn texts(&self) -> Vec<&Tr> {
        let mut texts = vec![&self.emotional, &self.rational, &self.integration];
        texts.extend(self.picks.iter().map(|pick| &pick.text));
        texts
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.emotional.en.is_empty()
            || self.rational.en.is_empty()
            || self.integration.en.is_empty()
        {
            return Err("the emotional, rational and integration texts are required".into());
        }
        if self.picks.len() < 2 || self.picks.len() > 6 {
            return Err("a plane-shift round needs 2 to 6 statements to classify".into());
        }
        let stakes = self
            .picks
            .iter()
            .filter(|p| p.kind == PickKind::Stake)
            .count();
        if stakes == 0 || stakes == self.picks.len() {
            return Err("the statements need at least one stake and at least one fact".into());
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

/// The round being played. `needed` is derived from the choices: a stake
/// first, then a fact.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct PlanesRound {
    current: Plane,
    saw_emotional: bool,
    saw_rational: bool,
    stake: Option<usize>,
    fact: Option<usize>,
}

impl PlanesRound {
    fn both_planes_seen(&self) -> bool {
        self.saw_emotional && self.saw_rational
    }

    fn picks_done(&self) -> bool {
        self.stake.is_some() && self.fact.is_some()
    }

    fn needed(&self) -> PickKind {
        if self.stake.is_none() {
            PickKind::Stake
        } else {
            PickKind::Fact
        }
    }
}

#[derive(Component)]
struct SwitchPlaneButton;

#[derive(Component)]
struct ReadyToVoteButton;

#[derive(Component)]
pub(crate) struct PickButton(pub(crate) usize);

#[derive(Message, Debug, Clone, Copy)]
enum PlanesInput {
    Switch,
    Pick(usize),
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
                start.run_if(mode_is(is_planes)),
            )
            .add_systems(
                Update,
                (read_keys, play, redraw)
                    .chain()
                    .before(crate::campaign::record_completion)
                    .run_if(in_state(AppState::Minigame))
                    .run_if(crate::pause::not_paused)
                    .distributive_run_if(mode_is(is_planes)),
            )
            .add_observer(read_buttons);
    }
}

fn data<'a>(current: &'a Current) -> &'a PlanesData {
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
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
    ];
    for (index, key) in digits.into_iter().enumerate() {
        if keys.just_pressed(key) {
            input.write(PlanesInput::Pick(index));
        }
    }
}

fn read_buttons(
    activate: On<Activate>,
    switch: Query<(), With<SwitchPlaneButton>>,
    ready: Query<(), With<ReadyToVoteButton>>,
    picks: Query<&PickButton>,
    mut input: MessageWriter<PlanesInput>,
) {
    if let Ok(pick) = picks.get(activate.entity) {
        input.write(PlanesInput::Pick(pick.0));
    } else if switch.get(activate.entity).is_ok() {
        input.write(PlanesInput::Switch);
    } else if ready.get(activate.entity).is_ok() {
        input.write(PlanesInput::Ready);
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut input: MessageReader<PlanesInput>,
    language: Res<Language>,
    current: Current,
    mut round: ResMut<PlanesRound>,
    mut summary: ResMut<RoundSummary>,
    mut feedback: MessageWriter<Feedback>,
    mut completed: MessageWriter<LevelCompleted>,
    mut next: ResMut<NextState<AppState>>,
) {
    let data = data(&current);
    for action in input.read() {
        match *action {
            PlanesInput::Switch if !round.both_planes_seen() => {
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
            PlanesInput::Pick(index)
                if round.both_planes_seen() && !round.picks_done() && index < data.picks.len() =>
            {
                if data.picks[index].kind == round.needed() {
                    match round.needed() {
                        PickKind::Stake => round.stake = Some(index),
                        PickKind::Fact => round.fact = Some(index),
                    }
                    feedback.write(Feedback::Right);
                } else {
                    feedback.write(Feedback::Wrong);
                }
            }
            PlanesInput::Ready if round.picks_done() => {
                feedback.write(Feedback::Right);
                summary.0 = vec![ui(*language, Ui::PlanesSummary).to_string()];
                finish(summary.0.clone(), &mut summary, &mut completed, &mut next);
            }
            _ => {}
        }
    }
}

/// Screens are drawn "immediate mode": the whole screen is rebuilt whenever
/// the round or the language changes (see `src/minigame.rs`).
fn redraw(
    mut commands: Commands,
    roots: Query<Entity, With<MinigameRoot>>,
    round: Res<PlanesRound>,
    language: Res<Language>,
    current: Current,
    fonts: Res<Fonts>,
) {
    let first = roots.is_empty();
    if !first && !round.is_changed() && !language.is_changed() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let lang = *language;
    let data = data(&current);
    let body = spawn_frame(&mut commands, &current, lang, &fonts);
    commands.entity(body).with_children(|panel| {
        panel.spawn(paragraph(
            ui(lang, Ui::PlanesHowTo),
            17.0,
            Color::srgb(0.78, 0.80, 0.78),
        ));
        if !round.both_planes_seen() {
            // Step 1: read both planes.
            let (name, text) = match round.current {
                Plane::Emotional => (Ui::PlaneEmotion, &data.emotional),
                Plane::Rational => (Ui::PlaneRational, &data.rational),
            };
            panel.spawn((
                Text::new(ui(lang, name)),
                TextFont {
                    font: fonts.bold.clone().into(),
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.82, 0.38)),
            ));
            panel.spawn(paragraph(current.text(text, lang), 21.0, Color::WHITE));
            panel.spawn((
                button_row(),
                children![big_button(
                    ui(lang, Ui::PlanesSwitch),
                    &fonts,
                    SwitchPlaneButton,
                )],
            ));
        } else if !round.picks_done() {
            // Step 2: tell the stake apart from the fact.
            let prompt = match round.needed() {
                PickKind::Stake => Ui::PlanesPickStake,
                PickKind::Fact => Ui::PlanesPickFact,
            };
            panel.spawn((
                Text::new(ui(lang, prompt)),
                TextFont {
                    font: fonts.bold.clone().into(),
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                crate::minigame::FitText(22.0),
                TextColor(Color::srgb(0.95, 0.82, 0.38)),
            ));
            panel.spawn(button_row()).with_children(|row| {
                for (index, pick) in data.picks.iter().enumerate() {
                    let chosen = match pick.kind {
                        PickKind::Stake => round.stake == Some(index),
                        PickKind::Fact => round.fact == Some(index),
                    };
                    // The UI font has no check mark glyph, so the status is a word.
                    let prefix = if chosen {
                        format!("{} · ", ui(lang, Ui::OptionSelected))
                    } else {
                        String::new()
                    };
                    row.spawn(big_button(
                        format!("{} · {prefix}{}", index + 1, current.text(&pick.text, lang)),
                        &fonts,
                        PickButton(index),
                    ));
                }
            });
        } else {
            // Step 3: both in view, and continue.
            panel.spawn((
                Text::new(ui(lang, Ui::PlanesIntegration)),
                crate::hud::text_size(17.0),
                TextColor(Color::srgb(0.45, 0.94, 0.66)),
            ));
            panel.spawn(paragraph(
                current.text(&data.integration, lang),
                19.0,
                Color::WHITE,
            ));
            panel.spawn((
                button_row(),
                children![big_button(
                    ui(lang, Ui::PlanesReady),
                    &fonts,
                    ReadyToVoteButton
                )],
            ));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(text: &str) -> Tr {
        Tr {
            en: text.into(),
            de: text.into(),
            es: text.into(),
        }
    }

    fn data() -> PlanesData {
        PlanesData {
            emotional: tr("concern"),
            rational: tr("count"),
            integration: tr("both"),
            picks: vec![
                PlanesPick {
                    text: tr("she waits alone"),
                    kind: PickKind::Stake,
                },
                PlanesPick {
                    text: tr("three on weekdays"),
                    kind: PickKind::Fact,
                },
                PlanesPick {
                    text: tr("fourteen on fridays"),
                    kind: PickKind::Fact,
                },
            ],
        }
    }

    #[test]
    fn a_round_needs_both_a_stake_and_a_fact() {
        data().validate().unwrap();
        let mut only_stakes = data();
        for pick in &mut only_stakes.picks {
            pick.kind = PickKind::Stake;
        }
        assert!(
            only_stakes
                .validate()
                .unwrap_err()
                .contains("at least one stake and at least one fact")
        );
    }

    #[test]
    fn the_stake_is_asked_for_first_and_wrong_kinds_do_not_record() {
        let data = data();
        let mut round = PlanesRound {
            saw_emotional: true,
            saw_rational: true,
            ..default()
        };
        assert_eq!(round.needed(), PickKind::Stake);

        // A fact is the wrong kind while a stake is missing.
        round.stake = None;
        assert_ne!(data.picks[1].kind, round.needed());
        assert!(round.stake.is_none());

        round.stake = Some(0);
        assert_eq!(round.needed(), PickKind::Fact);
        assert!(!round.picks_done());
        round.fact = Some(2);
        assert!(round.picks_done());
    }
}
