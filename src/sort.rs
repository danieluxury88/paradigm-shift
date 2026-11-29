//! The sorting minigame (`mode: Sort(...)`): statements arrive one at a
//! time and the player puts each into one of a few groups, such as the
//! fallacies collected so far, or "a fair argument".
//!
//! The level's two lenses become two ways of reading: a quick look (the
//! headline) and the full context. An item may carry its full context;
//! SHIFT shows it, and the right group is judged on it. Each answer explains
//! why. A few mistakes are allowed; one more loses the round, which simply
//! starts over. Every statement is spoken by a fictional person.

use bevy::prelude::*;
use bevy_ui_widgets::Activate;
use serde::Deserialize;

use crate::AppState;
use crate::campaign::Current;
use crate::i18n::{Fonts, Language, Tr, Ui, ui};
use crate::level::Mode;
use crate::minigame::{
    Feedback, MinigameRoot, RetryRound, RoundSummary, finish, mode_is, paragraph, spawn_frame,
    spawn_lost_panel,
};
use crate::player::LevelCompleted;
use crate::ui_kit::{big_button, button_row, quiet_button};

/// A sorting round as written in the level file.
#[derive(Debug, Clone, Deserialize)]
pub struct SortData {
    /// The groups, offered as buttons in this order.
    pub bins: Vec<Tr>,
    pub items: Vec<SortItem>,
    /// Insert a short pause after this many messages, if the round is long.
    #[serde(default)]
    pub break_after: Option<usize>,
    /// Wrong answers allowed; one more loses the round.
    #[serde(default = "default_mistakes")]
    pub mistakes: u32,
}

fn default_mistakes() -> u32 {
    2
}

/// One statement to sort.
#[derive(Debug, Clone, Deserialize)]
pub struct SortItem {
    /// Who says it: always a fictional person or group.
    pub speaker: Tr,
    /// What a quick look shows.
    pub text: Tr,
    /// The full context, shown with SHIFT; the right group is judged on it.
    #[serde(default)]
    pub full: Option<Tr>,
    /// Index into `bins` of the right group.
    pub bin: usize,
    /// Why it belongs there, shown after the answer.
    pub why: Tr,
}

impl SortData {
    #[cfg(test)]
    pub fn texts(&self) -> Vec<&Tr> {
        let mut texts: Vec<&Tr> = self.bins.iter().collect();
        for item in &self.items {
            texts.extend([&item.speaker, &item.text, &item.why]);
            texts.extend(item.full.as_ref());
        }
        texts
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.bins.len() < 2 || self.bins.len() > 4 {
            return Err("a sorting round needs 2 to 4 bins".into());
        }
        if self.items.is_empty() {
            return Err("a sorting round needs items".into());
        }
        if self.items.len() > 3 {
            return Err("a thematic sorting round can have at most three messages".into());
        }
        if self
            .break_after
            .is_some_and(|after| after == 0 || after >= self.items.len())
        {
            return Err("a sorting break must fall between items".into());
        }
        if let Some(item) = self.items.iter().find(|i| i.bin >= self.bins.len()) {
            return Err(format!("item {:?} names bin {}", item.text.en, item.bin));
        }
        // A group that is never the right answer is a dead button: it also
        // hides a bins mix-up (an item whose bin was set to the wrong group).
        if let Some(unused) =
            (0..self.bins.len()).find(|&bin| !self.items.iter().any(|item| item.bin == bin))
        {
            return Err(format!(
                "no message belongs to the group {:?}; every group needs at least one message",
                self.bins[unused].en
            ));
        }
        Ok(())
    }
}

/// The round being played.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct SortRound {
    /// The item on screen.
    pub index: usize,
    pub right: u32,
    pub mistakes: u32,
    /// Showing the full context (SHIFT) instead of the quick look.
    pub full: bool,
    /// The group chosen for the current item, while its explanation shows.
    pub answered: Option<usize>,
    /// A short intermission between two authored groups of messages.
    pub intermission: bool,
    pub lost: bool,
}

impl SortRound {
    /// Puts the current item into `bin`. Returns whether it was right.
    pub fn answer(&mut self, data: &SortData, bin: usize) -> bool {
        let right = data.items[self.index].bin == bin;
        if right {
            self.right += 1;
        } else {
            self.mistakes += 1;
        }
        self.answered = Some(bin);
        right
    }

    /// Leaves the explanation. Returns true when the round is won.
    pub fn next(&mut self, data: &SortData) -> bool {
        self.answered = None;
        self.full = false;
        if self.mistakes > data.mistakes {
            self.lost = true;
            return false;
        }
        self.index += 1;
        if data.break_after == Some(self.index) && self.index < data.items.len() {
            self.intermission = true;
            return false;
        }
        self.index >= data.items.len()
    }

    pub fn continue_after_break(&mut self) {
        self.intermission = false;
    }
}

#[derive(Component)]
struct BinButton(usize);

#[derive(Component)]
struct ShiftButton;

#[derive(Component)]
struct NextButton;

/// What the player asked for this frame, from buttons or keys.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
enum SortInput {
    Bin(usize),
    Shift,
    Next,
}

pub struct SortPlugin;

fn is_sort(mode: &Mode) -> bool {
    matches!(mode, Mode::Sort(_))
}

impl Plugin for SortPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SortRound>()
            .add_message::<SortInput>()
            .add_systems(OnEnter(AppState::Minigame), start.run_if(mode_is(is_sort)))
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
                    .distributive_run_if(mode_is(is_sort)),
            )
            .add_observer(read_buttons);
    }
}

fn data<'a>(current: &'a Current) -> &'a SortData {
    match &current.level().data.mode {
        Mode::Sort(data) => data,
        _ => unreachable!("run only in sorting levels"),
    }
}

fn start(mut round: ResMut<SortRound>) {
    *round = SortRound::default();
}

fn read_keys(keys: Res<ButtonInput<KeyCode>>, mut input: MessageWriter<SortInput>) {
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    for (bin, key) in digits.into_iter().enumerate() {
        if keys.just_pressed(key) {
            input.write(SortInput::Bin(bin));
        }
    }
    if keys.any_just_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        input.write(SortInput::Shift);
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        input.write(SortInput::Next);
    }
}

fn read_buttons(
    activate: On<Activate>,
    bins: Query<&BinButton>,
    shift: Query<(), With<ShiftButton>>,
    next: Query<(), With<NextButton>>,
    mut input: MessageWriter<SortInput>,
) {
    let entity = activate.entity;
    if let Ok(bin) = bins.get(entity) {
        input.write(SortInput::Bin(bin.0));
    } else if shift.get(entity).is_ok() {
        input.write(SortInput::Shift);
    } else if next.get(entity).is_ok() {
        input.write(SortInput::Next);
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut input: MessageReader<SortInput>,
    mut retry: MessageReader<RetryRound>,
    current: Current,
    language: Res<Language>,
    mut round: ResMut<SortRound>,
    mut feedback: MessageWriter<Feedback>,
    mut summary: ResMut<RoundSummary>,
    mut completed: MessageWriter<LevelCompleted>,
    mut next: ResMut<NextState<AppState>>,
) {
    let data = data(&current);
    if retry.read().count() > 0 {
        *round = SortRound::default();
    }
    for action in input.read() {
        if round.lost {
            continue;
        }
        match (*action, round.answered) {
            (SortInput::Next, None) if round.intermission => {
                round.continue_after_break();
            }
            (SortInput::Bin(bin), None) if bin < data.bins.len() => {
                let right = round.answer(data, bin);
                feedback.write(if right {
                    Feedback::Right
                } else {
                    Feedback::Wrong
                });
            }
            (SortInput::Shift, None) if data.items[round.index].full.is_some() => {
                round.full = !round.full;
            }
            (SortInput::Next, Some(_)) => {
                let won = round.next(data);
                if !won {
                    continue;
                }
                let line = format!(
                    "{}: {} / {}",
                    ui(*language, Ui::Sorted),
                    round.right,
                    data.items.len()
                );
                finish(vec![line], &mut summary, &mut completed, &mut next);
                return;
            }
            _ => {}
        }
    }
}

fn redraw(
    mut commands: Commands,
    roots: Query<Entity, With<MinigameRoot>>,
    round: Res<SortRound>,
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
    let soft = Color::srgb(0.72, 0.74, 0.70);

    if round.lost {
        spawn_lost_panel(
            &mut commands,
            body,
            ui(lang, Ui::TooManyMistakes),
            lang,
            &fonts,
        );
        return;
    }
    if round.intermission {
        commands.entity(body).with_children(|body| {
            body.spawn(paragraph(
                ui(lang, Ui::HalfwayTitle),
                26.0,
                Color::srgb(0.95, 0.85, 0.30),
            ));
            body.spawn(paragraph(ui(lang, Ui::HalfwayText), 19.0, soft));
            body.spawn(paragraph(
                format!(
                    "{}: {} / {}",
                    ui(lang, Ui::Sorted),
                    round.right,
                    data.break_after.unwrap_or(0)
                ),
                16.0,
                soft,
            ));
            body.spawn((
                button_row(),
                children![big_button(ui(lang, Ui::NextRound), &fonts, NextButton)],
            ));
        });
        return;
    }
    let Some(item) = data.items.get(round.index) else {
        return;
    };
    let lens = |second: bool| -> String {
        let level = &current.level().data;
        let lens = if second {
            crate::lens::Lens::Second
        } else {
            crate::lens::Lens::First
        };
        level.lens_name(lens, lang).to_string()
    };
    let showing_full = round.full || round.answered.is_some();
    let quote = match (&item.full, showing_full) {
        (Some(full), true) => current.text(full, lang),
        _ => current.text(&item.text, lang),
    };
    let mistakes_left = data.mistakes.saturating_sub(round.mistakes);

    commands.entity(body).with_children(|body| {
        body.spawn(paragraph(
            format!(
                "{} / {}   ·   {}: {}",
                round.index + 1,
                data.items.len(),
                ui(lang, Ui::MistakesLeft),
                mistakes_left
            ),
            15.0,
            soft,
        ));
        if item.full.is_some() {
            let view = lens(showing_full);
            body.spawn(paragraph(
                view,
                15.0,
                if showing_full {
                    crate::lens::Lens::Second.color()
                } else {
                    crate::lens::Lens::First.color()
                },
            ));
        }
        body.spawn(paragraph(current.text(&item.speaker, lang), 16.0, soft));
        body.spawn((
            Node {
                width: Val::Percent(100.0),
                max_width: Val::Px(680.0),
                padding: UiRect::all(Val::Px(18.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
            children![(
                Text::new(format!("«{quote}»")),
                TextFont {
                    font: fonts.bold.clone().into(),
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                crate::minigame::FitText(22.0),
                TextLayout::justify(Justify::Center),
            )],
        ));

        match round.answered {
            None => {
                body.spawn(button_row()).with_children(|row| {
                    for (index, bin) in data.bins.iter().enumerate() {
                        row.spawn(big_button(
                            format!("{} · {}", index + 1, current.text(bin, lang)),
                            &fonts,
                            BinButton(index),
                        ));
                    }
                });
                if item.full.is_some() {
                    let label = format!("SHIFT · {}", lens(!round.full));
                    body.spawn((
                        button_row(),
                        children![quiet_button(label, &fonts, ShiftButton)],
                    ));
                }
            }
            Some(chosen) => {
                let right = chosen == item.bin;
                let verdict = if right {
                    ui(lang, Ui::Right).to_string()
                } else {
                    format!(
                        "{} {}",
                        ui(lang, Ui::NotQuite),
                        current.text(&data.bins[item.bin], lang)
                    )
                };
                body.spawn(paragraph(
                    verdict,
                    22.0,
                    if right {
                        Color::srgb(0.45, 0.80, 0.70)
                    } else {
                        Color::srgb(0.95, 0.55, 0.35)
                    },
                ));
                body.spawn(paragraph(current.text(&item.why, lang), 18.0, Color::WHITE));
                body.spawn((
                    button_row(),
                    children![big_button(ui(lang, Ui::NextItem), &fonts, NextButton)],
                ));
            }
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

    fn data() -> SortData {
        let item = |bin| SortItem {
            speaker: tr("s"),
            text: tr("t"),
            full: None,
            bin,
            why: tr("w"),
        };
        SortData {
            bins: vec![tr("a"), tr("b")],
            items: vec![item(0), item(1), item(0)],
            break_after: None,
            mistakes: 1,
        }
    }

    #[test]
    fn a_round_is_won_after_the_last_item() {
        let data = data();
        let mut round = SortRound::default();
        for bin in [0, 1] {
            assert!(round.answer(&data, bin));
            assert!(!round.next(&data));
        }
        assert!(!round.answer(&data, 1), "a wrong answer still counts");
        assert!(round.next(&data), "one mistake is allowed");
        assert_eq!((round.right, round.mistakes), (2, 1));
    }

    #[test]
    fn one_mistake_too_many_loses_the_round() {
        let data = data();
        let mut round = SortRound::default();
        round.answer(&data, 1);
        round.next(&data);
        round.answer(&data, 0);
        assert!(!round.next(&data));
        assert!(round.lost);
    }

    #[test]
    fn thematic_rounds_are_limited_to_three_messages() {
        let mut data = data();
        data.items.push(data.items[0].clone());
        assert!(data.validate().unwrap_err().contains("at most three"));
    }

    #[test]
    fn every_group_is_the_right_answer_for_at_least_one_message() {
        // c6 once shipped a round whose fallacy button was never correct.
        let mut data = data();
        data.items[1].bin = 0;
        let error = data.validate().unwrap_err();
        assert!(
            error.contains("group \"b\""),
            "the message names the unused group: {error}"
        );
    }
}
