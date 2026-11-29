//! The question screen: before a level that asks something (`ask:` in
//! `levels/worlds.ron`), the player types an answer that goes into the
//! profile, is saved, and fills `{name}` / `{city}` in later texts.
//!
//! Once the name is known, a small widget in the HUD's traveler slot shows
//! it (and the city, later on).
//!
//! The editable field receives pointer and keyboard focus, including the
//! browser's virtual keyboard on touch devices. The answer is saved when the
//! player presses Enter or the visible confirm button.

use bevy::input::keyboard::KeyCode;
use bevy::input_focus::{AutoFocus, tab_navigation::TabIndex};
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::TextInput;

#[cfg(test)]
use bevy::input::keyboard::Key;

use crate::AppState;
use crate::campaign::{Campaign, ProfileField, Progress};
use crate::hud::{HudSlot, Slot, new_slot};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::ui_kit::big_button;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

#[derive(Component)]
pub(crate) struct ConfirmButton;

/// Longest answer, in characters. Long enough for "Ciudad de México".
pub const MAX_CHARS: usize = 24;

/// The profile field shown on the question screen.
#[derive(Component)]
struct NameInput;

pub struct PromptPlugin;

impl Plugin for PromptPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Prompt), spawn_prompt)
            .add_systems(
                Update,
                confirm_on_enter
                    .run_if(in_state(AppState::Prompt))
                    .run_if(crate::pause::not_paused),
            )
            .add_systems(Update, spawn_traveler_widget)
            .add_observer(confirm_on_button);
        #[cfg(target_arch = "wasm32")]
        app.add_systems(OnEnter(AppState::Prompt), show_web_profile_input)
            .add_systems(OnExit(AppState::Prompt), hide_web_profile_input)
            .add_systems(
                Update,
                sync_web_profile_input.run_if(in_state(AppState::Prompt)),
            );
    }
}

fn spawn_prompt(
    mut commands: Commands,
    campaign: Res<Campaign>,
    progress: Res<Progress>,
    language: Res<Language>,
    fonts: Res<Fonts>,
) {
    let lang = *language;
    let (question, why) = match progress.pending_question(&campaign) {
        Some(ProfileField::City) => (Ui::AskCity, Ui::AskCityWhy),
        _ => (Ui::AskName, Ui::AskNameWhy),
    };
    let size = crate::hud::text_size;
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(18.0),
            ..default()
        },
        BackgroundColor(Color::srgb(0.07, 0.08, 0.10)),
        DespawnOnExit(AppState::Prompt),
        children![
            (
                Text::new(ui(lang, question)),
                TextFont {
                    font: fonts.bold.clone().into(),
                    ..size(34.0)
                },
                TextLayout::justify(Justify::Center),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Percent(92.0),
                    ..default()
                },
            ),
            (
                Text::new(ui(lang, why)),
                size(18.0),
                TextLayout::justify(Justify::Center),
                TextColor(Color::srgb(0.72, 0.74, 0.70)),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Percent(92.0),
                    ..default()
                },
            ),
            (
                Text::new(ui(lang, Ui::TapToType)),
                size(18.0),
                TextColor(Color::srgb(0.72, 0.74, 0.70)),
            ),
            (
                NameInput,
                TextInput,
                AutoFocus,
                TabIndex(0),
                EditableText {
                    max_characters: Some(MAX_CHARS),
                    visible_width: Some(24.0),
                    allow_newlines: false,
                    ..default()
                },
                TextCursorStyle::default(),
                web_field_visibility(),
                size(30.0),
                TextColor(Color::srgb(0.98, 0.98, 0.95)),
                Node {
                    width: Val::Px(360.0),
                    min_height: Val::Px(58.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderColor::all(Color::srgb(0.25, 0.70, 0.75)),
                BackgroundColor(Color::srgb(0.12, 0.14, 0.17)),
            ),
            big_button(ui(lang, Ui::Confirm), &fonts, ConfirmButton),
            (
                Text::new(format!("ENTER · {}", ui(lang, Ui::Confirm))),
                size(15.0),
                TextColor(Color::srgb(0.55, 0.57, 0.55)),
            ),
        ],
    ));
}

/// Legacy input helper retained for the focused unit tests below.
#[cfg(test)]
pub fn apply_key(answer: &mut String, code: KeyCode, key: &Key) -> bool {
    let enter = matches!(key, Key::Enter) || matches!(code, KeyCode::Enter | KeyCode::NumpadEnter);
    let backspace = matches!(key, Key::Backspace) || code == KeyCode::Backspace;
    if enter {
        return !answer.trim().is_empty();
    }
    if backspace {
        answer.pop();
        return false;
    }
    match key {
        Key::Space => push(answer, " "),
        Key::Character(text) => push(answer, text),
        _ => {}
    }
    false
}

#[cfg(test)]
fn push(answer: &mut String, text: &str) {
    for c in text.chars().filter(|c| !c.is_control()) {
        // No leading spaces: an answer starts with a visible character.
        if c.is_whitespace() && answer.is_empty() {
            continue;
        }
        if answer.chars().count() < MAX_CHARS {
            answer.push(c);
        }
    }
}

fn confirm_on_enter(
    keys: Res<ButtonInput<KeyCode>>,
    fields: Query<&EditableText, With<NameInput>>,
    campaign: Res<Campaign>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    if (keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) || web_enter_requested())
        && let Ok(field) = fields.single()
    {
        let answer = current_answer(field);
        if !answer.trim().is_empty() {
            save_answer(&answer, &campaign, &mut progress, &mut next);
        }
    }
}

/// Stores a confirmed answer and moves on to the level.
fn save_answer(
    answer: &str,
    campaign: &Campaign,
    progress: &mut Progress,
    next: &mut NextState<AppState>,
) {
    let Some(field) = progress.pending_question(campaign) else {
        return;
    };
    progress.profile.set(field, answer.trim().to_string());
    next.set(progress.level_entry(campaign));
}

fn confirm_on_button(
    activate: On<bevy_ui_widgets::Activate>,
    buttons: Query<(), With<ConfirmButton>>,
    fields: Query<&EditableText, With<NameInput>>,
    campaign: Res<Campaign>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    if buttons.get(activate.entity).is_err() {
        return;
    }
    if let Ok(field) = fields.single() {
        let answer = current_answer(field);
        if !answer.trim().is_empty() {
            save_answer(&answer, &campaign, &mut progress, &mut next);
        }
    }
}

fn current_answer(field: &EditableText) -> String {
    #[cfg(target_arch = "wasm32")]
    if let Some(input) = web_profile_input() {
        return input.value();
    }
    field.value().to_string()
}

fn web_enter_requested() -> bool {
    #[cfg(target_arch = "wasm32")]
    if let Some(input) = web_profile_input()
        && input.get_attribute("data-confirm").as_deref() == Some("true")
    {
        let _ = input.remove_attribute("data-confirm");
        return true;
    }
    false
}

fn web_field_visibility() -> Visibility {
    #[cfg(target_arch = "wasm32")]
    {
        Visibility::Hidden
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Visibility::Inherited
    }
}

#[cfg(target_arch = "wasm32")]
fn web_profile_input() -> Option<web_sys::HtmlInputElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id("profile-input")?
        .dyn_into()
        .ok()
}

/// Shows a real DOM input so mobile browsers can open their native keyboard.
#[cfg(target_arch = "wasm32")]
fn show_web_profile_input(progress: Res<Progress>, campaign: Res<Campaign>) {
    let Some(input) = web_profile_input() else {
        return;
    };
    let existing = match progress.pending_question(&campaign) {
        Some(ProfileField::Name) => progress.profile.name.as_deref(),
        Some(ProfileField::City) => progress.profile.city.as_deref(),
        None => None,
    };
    input.set_value(existing.unwrap_or_default());
    let _ = input.remove_attribute("data-confirm");
    input.set_hidden(false);
}

#[cfg(target_arch = "wasm32")]
fn hide_web_profile_input() {
    if let Some(input) = web_profile_input() {
        input.set_hidden(true);
        input.blur().ok();
    }
}

/// Keeps Bevy's profile state synchronized with the browser's native input.
/// The DOM field sits above the canvas, so it is hidden (and loses focus,
/// closing the keyboard) while the pause menu is open, keeping its value.
#[cfg(target_arch = "wasm32")]
fn sync_web_profile_input(
    mut fields: Query<&mut EditableText, With<NameInput>>,
    pause: Option<Res<crate::pause::PauseMenu>>,
) {
    let (Some(input), Ok(mut field)) = (web_profile_input(), fields.single_mut()) else {
        return;
    };
    let paused = !crate::pause::not_paused(pause);
    if input.hidden() != paused {
        input.set_hidden(paused);
        if paused {
            input.blur().ok();
        }
    }
    let value = input.value();
    if field.value().to_string() != value {
        *field = EditableText::new(value);
    }
}

/// Fills the HUD's traveler slot with "name · city", once there is a name.
fn spawn_traveler_widget(
    mut commands: Commands,
    slots: Query<(Entity, &HudSlot), Added<HudSlot>>,
    progress: Res<Progress>,
) {
    let Some(slot) = new_slot(&slots, Slot::Traveler) else {
        return;
    };
    let profile = &progress.profile;
    let Some(name) = profile.name.as_deref() else {
        return;
    };
    let label = match profile.city.as_deref() {
        Some(city) => format!("{name} · {city}"),
        None => name.to_string(),
    };
    commands.entity(slot).with_children(|parent| {
        parent.spawn((
            Text::new(label),
            crate::hud::text_size(16.0),
            TextColor(Color::srgb(0.85, 0.85, 0.80)),
        ));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(keys: &[Key]) -> (String, bool) {
        let mut answer = String::new();
        let mut confirmed = false;
        for key in keys {
            confirmed = apply_key(&mut answer, KeyCode::KeyA, key);
        }
        (answer, confirmed)
    }

    #[test]
    fn enter_and_backspace_also_work_by_physical_code() {
        let mut answer = String::from("Ab");
        let newline = Key::Character("\n".into());
        assert!(!apply_key(&mut answer, KeyCode::Backspace, &newline));
        assert_eq!(answer, "A");
        assert!(apply_key(&mut answer, KeyCode::Enter, &newline));
        assert_eq!(answer, "A", "the control character is not typed");
    }

    fn ch(s: &str) -> Key {
        Key::Character(s.into())
    }

    #[test]
    fn types_accents_spaces_and_deletes() {
        let keys = [
            ch("J"),
            ch("o"),
            ch("s"),
            ch("é"),
            Key::Space,
            ch("x"),
            Key::Backspace,
        ];
        assert_eq!(typed(&keys), ("José ".to_string(), false));
    }

    #[test]
    fn enter_confirms_only_a_non_empty_answer() {
        assert!(
            !typed(&[Key::Space, Key::Enter]).1,
            "a leading space is ignored"
        );
        assert!(typed(&[ch("A"), Key::Enter]).1);
    }

    #[test]
    fn answers_are_capped() {
        let keys = vec![ch("a"); MAX_CHARS + 5];
        assert_eq!(typed(&keys).0.chars().count(), MAX_CHARS);
    }
}
