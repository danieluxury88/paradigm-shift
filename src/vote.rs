//! The voting minigame (`mode: Vote(...)`): a fictional community decides a
//! question. The player can hear each voice first (SHIFT moves to the next
//! one) and may vote at any moment; before the ballot the game asks "are you
//! ready to vote?" and says how many voices were heard.
//!
//! No option is the right one. After the vote the player sees what that
//! choice changes and for whom, and a mock assembly result that is always
//! labelled as sample data. What the card remembers is how the decision was
//! made (voices heard), never which option was chosen as correct.

use bevy::prelude::*;
use bevy_ui_widgets::Activate;
use serde::Deserialize;

use crate::AppState;
use crate::campaign::Current;
use crate::i18n::{Fonts, Language, Tr, Ui, ui};
use crate::level::Mode;
use crate::minigame::{
    Feedback, MinigameRoot, RoundSummary, finish, mode_is, paragraph, spawn_frame_with_footer,
};
use crate::player::LevelCompleted;
use crate::ui_kit::{big_button, button_row, quiet_button};

/// A vote as written in the level file.
#[derive(Debug, Clone, Deserialize)]
pub struct VoteData {
    /// What the community decides.
    pub question: Tr,
    pub voices: Vec<Voice>,
    pub options: Vec<VoteOption>,
    /// Shares of a mock assembly, in percent per option, shown after the vote
    /// and labelled as sample data.
    pub sample: Vec<u32>,
}

/// A fictional person with a stake in the question.
#[derive(Debug, Clone, Deserialize)]
pub struct Voice {
    pub name: Tr,
    pub says: Tr,
}

/// A choice on the ballot and what it changes.
#[derive(Debug, Clone, Deserialize)]
pub struct VoteOption {
    pub label: Tr,
    /// Who gains and who carries the cost: shown after voting.
    pub outcome: Tr,
}

impl VoteData {
    #[cfg(test)]
    pub fn texts(&self) -> Vec<&Tr> {
        let mut texts = vec![&self.question];
        for voice in &self.voices {
            texts.extend([&voice.name, &voice.says]);
        }
        for option in &self.options {
            texts.extend([&option.label, &option.outcome]);
        }
        texts
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.voices.is_empty() || self.voices.len() > 4 {
            return Err("a vote needs 1 to 4 voices".into());
        }
        if self.options.len() < 2 || self.options.len() > 4 {
            return Err("a vote needs 2 to 4 options".into());
        }
        if self.sample.len() != self.options.len() || self.sample.iter().sum::<u32>() != 100 {
            return Err("`sample` needs one share per option, adding up to 100".into());
        }
        Ok(())
    }
}

/// Where the player is in the vote.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Hearing voices.
    #[default]
    Listening,
    /// Asked whether they are ready, with the ballot open.
    Ballot,
    /// The vote is cast; its effects are on screen.
    Voted(usize),
}

/// The vote being played.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct VoteRound {
    /// The voice on screen.
    pub voice: Option<usize>,
    /// Which voices have been heard.
    pub heard: Vec<bool>,
    pub stage: Stage,
}

impl VoteRound {
    fn new(data: &VoteData) -> VoteRound {
        VoteRound {
            heard: vec![false; data.voices.len()],
            ..default()
        }
    }

    pub fn listen(&mut self, voice: usize) {
        self.voice = Some(voice);
        self.heard[voice] = true;
    }

    /// SHIFT: the next voice's perspective.
    pub fn next_voice(&mut self) {
        let next = self.voice.map_or(0, |v| (v + 1) % self.heard.len());
        self.listen(next);
    }

    pub fn heard_count(&self) -> usize {
        self.heard.iter().filter(|&&h| h).count()
    }
}

#[derive(Component)]
struct VoiceButton(usize);

#[derive(Component)]
struct OptionButton(usize);

#[derive(Component)]
struct ToBallotButton;

#[derive(Component)]
struct BackToVoicesButton;

#[derive(Component)]
struct DoneButton;

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
enum VoteInput {
    /// A number key or button: a voice while listening, an option on the ballot.
    Pick(usize),
    Shift,
    ToBallot,
    Back,
    Done,
}

pub struct VotePlugin;

fn is_vote(mode: &Mode) -> bool {
    matches!(mode, Mode::Vote(_))
}

impl Plugin for VotePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VoteRound>()
            .add_message::<VoteInput>()
            .add_systems(OnEnter(AppState::Minigame), start.run_if(mode_is(is_vote)))
            .add_systems(
                Update,
                (read_keys, play, redraw)
                    .chain()
                    // A finished round is recorded in the same frame,
                    // before the state changes to the card.
                    .before(crate::campaign::record_completion)
                    .run_if(in_state(AppState::Minigame))
                    .run_if(crate::pause::not_paused)
                    // Each system checks the mode itself: a level change
                    // (the dev keys) inside the chain must not reach the rest.
                    .distributive_run_if(mode_is(is_vote)),
            )
            .add_observer(read_buttons)
            .add_observer(shift_on_button);
    }
}

fn data<'a>(current: &'a Current) -> &'a VoteData {
    match &current.level().data.mode {
        Mode::Vote(data) => data,
        _ => unreachable!("run only in voting levels"),
    }
}

fn start(current: Current, mut round: ResMut<VoteRound>) {
    *round = VoteRound::new(data(&current));
}

fn read_keys(keys: Res<ButtonInput<KeyCode>>, mut input: MessageWriter<VoteInput>) {
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    for (index, key) in digits.into_iter().enumerate() {
        if keys.just_pressed(key) {
            input.write(VoteInput::Pick(index));
        }
    }
    if keys.any_just_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        input.write(VoteInput::Shift);
    }
    if keys.just_pressed(KeyCode::KeyV) {
        input.write(VoteInput::ToBallot);
    }
    if keys.just_pressed(KeyCode::Escape) {
        input.write(VoteInput::Back);
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        input.write(VoteInput::Done);
    }
}

fn read_buttons(
    activate: On<Activate>,
    voices: Query<&VoiceButton>,
    options: Query<&OptionButton>,
    to_ballot: Query<(), With<ToBallotButton>>,
    back: Query<(), With<BackToVoicesButton>>,
    done: Query<(), With<DoneButton>>,
    mut input: MessageWriter<VoteInput>,
) {
    let entity = activate.entity;
    if let Ok(voice) = voices.get(entity) {
        input.write(VoteInput::Pick(voice.0));
    } else if let Ok(option) = options.get(entity) {
        input.write(VoteInput::Pick(option.0));
    } else if to_ballot.get(entity).is_ok() {
        input.write(VoteInput::ToBallot);
    } else if back.get(entity).is_ok() {
        input.write(VoteInput::Back);
    } else if done.get(entity).is_ok() {
        input.write(VoteInput::Done);
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut input: MessageReader<VoteInput>,
    current: Current,
    language: Res<Language>,
    mut round: ResMut<VoteRound>,
    mut feedback: MessageWriter<Feedback>,
    mut summary: ResMut<RoundSummary>,
    mut completed: MessageWriter<LevelCompleted>,
    mut next: ResMut<NextState<AppState>>,
) {
    let data = data(&current);
    let lang = *language;
    for action in input.read() {
        match (round.stage, *action) {
            (Stage::Listening, VoteInput::Pick(voice)) if voice < data.voices.len() => {
                round.listen(voice);
            }
            (Stage::Listening, VoteInput::Shift) => round.next_voice(),
            (Stage::Listening, VoteInput::ToBallot | VoteInput::Done) => {
                round.stage = Stage::Ballot;
            }
            (Stage::Ballot, VoteInput::Back) => round.stage = Stage::Listening,
            (Stage::Ballot, VoteInput::Pick(option)) if option < data.options.len() => {
                round.stage = Stage::Voted(option);
                feedback.write(Feedback::Right);
            }
            (Stage::Voted(option), VoteInput::Done) => {
                let lines = vec![
                    format!(
                        "{}: {}",
                        ui(lang, Ui::YourVote),
                        current.text(&data.options[option].label, lang)
                    ),
                    format!(
                        "{} {} / {}",
                        ui(lang, Ui::VotedAfterHearing),
                        round.heard_count(),
                        data.voices.len()
                    ),
                ];
                finish(lines, &mut summary, &mut completed, &mut next);
                return;
            }
            _ => {}
        }
    }
}

fn redraw(
    mut commands: Commands,
    roots: Query<Entity, With<MinigameRoot>>,
    round: Res<VoteRound>,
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
    let footer = (round.stage == Stage::Listening).then(|| {
        commands
            .spawn(big_button(ui(lang, Ui::GoVote), &fonts, ToBallotButton))
            .id()
    });
    let body = spawn_frame_with_footer(&mut commands, &current, lang, &fonts, footer);
    let soft = Color::srgb(0.72, 0.74, 0.70);
    let accent = Color::srgb(0.95, 0.85, 0.30);
    let text = |tr: &Tr| current.text(tr, lang);

    commands.entity(body).with_children(|body| {
        body.spawn((
            Text::new(text(&data.question)),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(22.0),
                ..default()
            },
            crate::minigame::FitText(22.0),
            TextLayout::justify(Justify::Center),
            Node {
                max_width: Val::Px(680.0),
                ..default()
            },
        ));
        match round.stage {
            Stage::Listening => {
                body.spawn(paragraph(
                    format!(
                        "{} {} / {}",
                        ui(lang, Ui::VoicesHeard),
                        round.heard_count(),
                        data.voices.len()
                    ),
                    15.0,
                    soft,
                ));
                body.spawn(button_row()).with_children(|row| {
                    for (index, voice) in data.voices.iter().enumerate() {
                        let mark = if round.heard[index] { "• " } else { "" };
                        let label = format!("{mark}{}", text(&voice.name));
                        if round.voice == Some(index) {
                            row.spawn(big_button(label, &fonts, VoiceButton(index)));
                        } else {
                            row.spawn(quiet_button(label, &fonts, VoiceButton(index)));
                        }
                    }
                });
                if let Some(voice) = round.voice {
                    let voice = &data.voices[voice];
                    body.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            max_width: Val::Px(680.0),
                            padding: UiRect::all(Val::Px(18.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(8.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
                        children![
                            (
                                Text::new(text(&voice.name)),
                                TextFont {
                                    font: fonts.bold.clone().into(),
                                    font_size: FontSize::Px(17.0),
                                    ..default()
                                },
                                TextColor(accent),
                            ),
                            (
                                Text::new(format!("«{}»", text(&voice.says))),
                                crate::hud::text_size(19.0),
                                crate::minigame::FitText(19.0)
                            ),
                        ],
                    ));
                } else {
                    body.spawn(paragraph(ui(lang, Ui::PickAVoice), 17.0, soft));
                }
                body.spawn((
                    button_row(),
                    children![quiet_button(
                        format!("SHIFT · {}", ui(lang, Ui::NextVoice)),
                        &fonts,
                        VoiceShift
                    )],
                ));
            }
            Stage::Ballot => {
                body.spawn(paragraph(ui(lang, Ui::ReadyToVote), 26.0, accent));
                body.spawn(paragraph(
                    format!(
                        "{} {} / {}",
                        ui(lang, Ui::VoicesHeard),
                        round.heard_count(),
                        data.voices.len()
                    ),
                    17.0,
                    soft,
                ));
                body.spawn(button_row()).with_children(|row| {
                    for (index, option) in data.options.iter().enumerate() {
                        row.spawn(big_button(
                            format!("{} · {}", index + 1, text(&option.label)),
                            &fonts,
                            OptionButton(index),
                        ));
                    }
                });
                body.spawn((
                    button_row(),
                    children![quiet_button(
                        ui(lang, Ui::ListenMore),
                        &fonts,
                        BackToVoicesButton
                    )],
                ));
            }
            Stage::Voted(option) => {
                body.spawn(paragraph(
                    format!(
                        "{}: {}",
                        ui(lang, Ui::YourVote),
                        text(&data.options[option].label)
                    ),
                    22.0,
                    accent,
                ));
                body.spawn(paragraph(
                    text(&data.options[option].outcome),
                    18.0,
                    Color::WHITE,
                ));
                body.spawn(paragraph(
                    format!(
                        "{} {} / {}",
                        ui(lang, Ui::VotedAfterHearing),
                        round.heard_count(),
                        data.voices.len()
                    ),
                    16.0,
                    soft,
                ));
                body.spawn(paragraph(ui(lang, Ui::SampleAssembly), 15.0, soft));
                for (index, share) in data.sample.iter().enumerate() {
                    body.spawn(paragraph(
                        format!("{} · {share}%", text(&data.options[index].label)),
                        16.0,
                        if index == option { accent } else { soft },
                    ));
                }
                body.spawn((
                    button_row(),
                    children![big_button(ui(lang, Ui::NextItem), &fonts, DoneButton)],
                ));
            }
        }
    });
}

/// The quiet SHIFT button among the voices.
#[derive(Component)]
struct VoiceShift;

fn shift_on_button(
    activate: On<Activate>,
    buttons: Query<(), With<VoiceShift>>,
    mut input: MessageWriter<VoteInput>,
) {
    if buttons.get(activate.entity).is_ok() {
        input.write(VoteInput::Shift);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_walks_through_every_voice() {
        let mut round = VoteRound {
            heard: vec![false; 3],
            ..default()
        };
        for _ in 0..3 {
            round.next_voice();
        }
        assert_eq!(round.heard_count(), 3);
        round.next_voice();
        assert_eq!(round.voice, Some(0), "it wraps around");
    }
}
