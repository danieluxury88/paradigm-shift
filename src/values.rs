//! Timed, reusable selection of desirable qualities from a mixed pool.

use std::collections::BTreeSet;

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

/// A localized, authored values challenge.
#[derive(Debug, Clone, Deserialize)]
pub struct ValuesData {
    /// Time available to choose desirable qualities.
    pub duration: f32,
    pub scenario: Tr,
    pub gather_hint: Tr,
    /// Each run samples and shuffles a list of this size from `options`.
    pub min_visible: usize,
    pub max_visible: usize,
    pub options: Vec<ValueOption>,
}

/// A possible quality. Negative choices are red flags, not selectable strengths.
#[derive(Debug, Clone, Deserialize)]
pub struct ValueOption {
    pub text: Tr,
    pub desirable: bool,
}

impl ValuesData {
    #[cfg(test)]
    pub fn texts(&self) -> Vec<&Tr> {
        let mut texts = vec![&self.scenario, &self.gather_hint];
        texts.extend(self.options.iter().map(|option| &option.text));
        texts
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(8.0..=60.0).contains(&self.duration) {
            return Err("a values round needs 8 to 60 seconds".into());
        }
        if !(4..=12).contains(&self.min_visible)
            || self.max_visible < self.min_visible
            || self.max_visible > 10
            || self.max_visible > self.options.len()
        {
            return Err(
                "a values round needs a visible range from 4 to 10 within its option pool".into(),
            );
        }
        if self.options.len() > 24
            || self
                .options
                .iter()
                .filter(|option| option.desirable)
                .count()
                < 2
            || self
                .options
                .iter()
                .filter(|option| !option.desirable)
                .count()
                < 2
        {
            return Err("a values round needs up to 24 options, including at least two strengths and two red flags".into());
        }
        Ok(())
    }
}

/// Temporary choices for one play attempt.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct ValuesRound {
    visible_options: Vec<usize>,
    selected_values: BTreeSet<usize>,
    touched_red_flags: BTreeSet<usize>,
}

#[derive(Resource, Debug, Default)]
struct ValuesSession {
    runs: u64,
}

#[derive(Resource, Debug, Default)]
struct ValuesClock {
    elapsed: f32,
}

#[derive(Component)]
pub(crate) struct OptionButton(pub usize);

#[derive(Component)]
struct PickedCount;

#[derive(Component)]
struct TimerDisplay(u32);

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
enum ValuesInput {
    ToggleValue(usize),
}

fn next_random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn shuffled_options(data: &ValuesData, mut seed: u64) -> Vec<usize> {
    if seed == 0 {
        seed = 0x9e37_79b9_7f4a_7c15;
    }
    let mut pool: Vec<usize> = (0..data.options.len()).collect();
    for index in (1..pool.len()).rev() {
        let other = (next_random(&mut seed) as usize) % (index + 1);
        pool.swap(index, other);
    }
    let count = data.min_visible
        + (next_random(&mut seed) as usize) % (data.max_visible - data.min_visible + 1);
    let mut visible = pool[..count].to_vec();
    for desirable in [true, false] {
        if !visible
            .iter()
            .any(|&index| data.options[index].desirable == desirable)
        {
            let replacement = pool[count..]
                .iter()
                .copied()
                .find(|&index| data.options[index].desirable == desirable)
                .expect("validated option pool contains both kinds");
            visible[count - 1] = replacement;
        }
    }
    for index in (1..visible.len()).rev() {
        let other = (next_random(&mut seed) as usize) % (index + 1);
        visible.swap(index, other);
    }
    visible
}

pub struct ValuesPlugin;

fn is_values(mode: &Mode) -> bool {
    matches!(mode, Mode::Values(_))
}

impl Plugin for ValuesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ValuesRound>()
            .init_resource::<ValuesSession>()
            .init_resource::<ValuesClock>()
            .add_message::<ValuesInput>()
            .add_systems(
                OnEnter(AppState::Minigame),
                start.run_if(mode_is(is_values)),
            )
            .add_systems(
                Update,
                (advance_clock, update_timer_display, read_keys, play, redraw)
                    .chain()
                    .before(crate::campaign::record_completion)
                    .run_if(in_state(AppState::Minigame))
                    .run_if(crate::pause::not_paused)
                    .distributive_run_if(mode_is(is_values)),
            )
            .add_observer(read_buttons);
    }
}

fn data<'a>(current: &'a Current) -> &'a ValuesData {
    match &current.level().data.mode {
        Mode::Values(data) => data,
        _ => unreachable!("run only in values challenges"),
    }
}

fn start(
    current: Current,
    time: Res<Time>,
    mut session: ResMut<ValuesSession>,
    mut round: ResMut<ValuesRound>,
    mut clock: ResMut<ValuesClock>,
) {
    session.runs = session.runs.wrapping_add(1);
    let seed = time.elapsed().as_nanos() as u64 ^ session.runs.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    *round = ValuesRound {
        visible_options: shuffled_options(data(&current), seed),
        ..default()
    };
    clock.elapsed = 0.0;
}

fn advance_clock(time: Res<Time>, mut clock: ResMut<ValuesClock>) {
    clock.elapsed += time.delta_secs();
}

fn update_timer_display(
    current: Current,
    clock: Res<ValuesClock>,
    language: Res<Language>,
    mut timers: Query<(&mut Text, &mut TimerDisplay)>,
) {
    let remaining = (data(&current).duration - clock.elapsed).ceil().max(0.0) as u32;
    for (mut text, mut display) in &mut timers {
        if display.0 != remaining || language.is_changed() {
            text.0 = format!("{}: {remaining}s", ui(*language, Ui::TimeLeft));
            display.0 = remaining;
        }
    }
}

fn read_keys(
    keys: Res<ButtonInput<KeyCode>>,
    round: Res<ValuesRound>,
    mut input: MessageWriter<ValuesInput>,
) {
    let count = round.visible_options.len();
    let number_keys = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
    ];
    for (index, key) in number_keys.into_iter().take(count).enumerate() {
        if keys.just_pressed(key) {
            input.write(ValuesInput::ToggleValue(round.visible_options[index]));
        }
    }
}

fn read_buttons(
    activate: On<Activate>,
    values: Query<&OptionButton>,
    mut input: MessageWriter<ValuesInput>,
) {
    let entity = activate.entity;
    if let Ok(button) = values.get(entity) {
        input.write(ValuesInput::ToggleValue(button.0));
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut input: MessageReader<ValuesInput>,
    current: Current,
    language: Res<Language>,
    clock: Res<ValuesClock>,
    mut round: ResMut<ValuesRound>,
    mut summary: ResMut<RoundSummary>,
    mut feedback: MessageWriter<Feedback>,
    mut completed: MessageWriter<LevelCompleted>,
    mut next: ResMut<NextState<AppState>>,
) {
    let data = data(&current);
    if clock.elapsed >= data.duration {
        let selected = round
            .visible_options
            .iter()
            .filter(|index| round.selected_values.contains(index))
            .map(|&index| current.text(&data.options[index].text, *language))
            .collect::<Vec<_>>();
        let selected = if selected.is_empty() {
            ui(*language, Ui::ValuesNone).to_string()
        } else {
            selected.join(", ")
        };
        finish(
            vec![
                format!("{}: {selected}", ui(*language, Ui::ValuesPicked)),
                format!(
                    "{}: {}",
                    ui(*language, Ui::ValuesRedFlags),
                    round.touched_red_flags.len()
                ),
            ],
            &mut summary,
            &mut completed,
            &mut next,
        );
        return;
    }
    for action in input.read() {
        match *action {
            ValuesInput::ToggleValue(index) if round.visible_options.contains(&index) => {
                if data.options[index].desirable {
                    if round.selected_values.insert(index) {
                        feedback.write(Feedback::Right);
                    } else {
                        round.selected_values.remove(&index);
                    }
                } else if round.touched_red_flags.insert(index) {
                    feedback.write(Feedback::Wrong);
                }
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn redraw(
    mut commands: Commands,
    roots: Query<Entity, With<MinigameRoot>>,
    round: Res<ValuesRound>,
    clock: Res<ValuesClock>,
    language: Res<Language>,
    current: Current,
    fonts: Res<Fonts>,
    buttons: Query<(&OptionButton, &Children)>,
    mut labels: Query<&mut Text, Without<PickedCount>>,
    mut counts: Query<&mut Text, With<PickedCount>>,
) {
    let first = roots.is_empty();
    let locale_changed = language.is_changed();
    if !first && !round.is_changed() && !locale_changed {
        return;
    }
    let level_data = data(&current);
    if !first && !locale_changed {
        for (button, children) in &buttons {
            let Some(label_entity) = children.first() else {
                continue;
            };
            let prefix = if round.selected_values.contains(&button.0) {
                Some(Ui::OptionSelected)
            } else if round.touched_red_flags.contains(&button.0) {
                Some(Ui::ValuesFlagged)
            } else {
                None
            };
            if let Ok(mut label) = labels.get_mut(*label_entity) {
                let option = current.text(&level_data.options[button.0].text, *language);
                label.0 = match prefix {
                    Some(status) => format!("{} · {option}", ui(*language, status)),
                    None => option,
                };
            }
        }
        for mut count in &mut counts {
            count.0 = format!(
                "{}: {}",
                ui(*language, Ui::ValuesPicked),
                round.selected_values.len()
            );
        }
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let lang = *language;
    let data = level_data;
    let body = spawn_frame(&mut commands, &current, lang, &fonts);
    commands.entity(body).with_children(|body| {
        let remaining = (data.duration - clock.elapsed).ceil().max(0.0) as u32;
        body.spawn((
            Text::new(format!("{}: {remaining}s", ui(lang, Ui::TimeLeft))),
            crate::hud::text_size(22.0),
            TextColor(Color::srgb(1.0, 0.88, 0.42)),
            TimerDisplay(remaining),
        ));
        body.spawn(paragraph(
            current.text(&data.scenario, lang),
            19.0,
            Color::WHITE,
        ));
        body.spawn(paragraph(
            current.text(&data.gather_hint, lang),
            16.0,
            Color::srgb(0.72, 0.74, 0.70),
        ));
        body.spawn((
            paragraph(
                format!(
                    "{}: {}",
                    ui(lang, Ui::ValuesPicked),
                    round.selected_values.len()
                ),
                16.0,
                Color::srgb(0.45, 0.80, 0.70),
            ),
            PickedCount,
        ));
        body.spawn(button_row()).with_children(|row| {
            for &index in &round.visible_options {
                row.spawn(big_button(
                    current.text(&data.options[index].text, lang),
                    &fonts,
                    OptionButton(index),
                ));
            }
        });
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

    fn data() -> ValuesData {
        ValuesData {
            duration: 12.0,
            scenario: tr("candidate"),
            gather_hint: tr("choose"),
            min_visible: 4,
            max_visible: 6,
            options: [true, true, true, false, false, false, true, false]
                .into_iter()
                .enumerate()
                .map(|(index, desirable)| ValueOption {
                    text: tr(&format!("option {index}")),
                    desirable,
                })
                .collect(),
        }
    }

    #[test]
    fn each_run_samples_a_variable_mixed_list_from_the_authored_pool() {
        let data = data();
        data.validate().unwrap();
        let first = shuffled_options(&data, 1);
        let second = shuffled_options(&data, 2);
        for visible in [&first, &second] {
            assert!((4..=6).contains(&visible.len()));
            assert!(visible.iter().any(|&index| data.options[index].desirable));
            assert!(visible.iter().any(|&index| !data.options[index].desirable));
        }
        assert_ne!(first, second, "different run seeds should change the list");
    }
}
