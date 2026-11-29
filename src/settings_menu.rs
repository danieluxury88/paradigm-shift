//! The settings screen, opened from the title (button or S): sound and
//! language as large buttons, so a phone can change them without a keyboard.
//! M and L stay their keyboard shortcuts everywhere. ESC, BACKSPACE or
//! "back" return to the title. The choices are saved with the progress.

use bevy::prelude::*;
use bevy_ui_widgets::Activate;

use crate::AppState;
use crate::audio::AudioTestButton;
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::save::Settings;
use crate::ui_kit::{KeyHint, big_button, quiet_button};

#[derive(Component)]
struct SettingsRoot;

#[derive(Component)]
pub(crate) struct MusicButton;

#[derive(Component)]
pub(crate) struct EffectsButton;

#[derive(Component)]
pub(crate) struct LanguageButton;

#[derive(Component)]
struct BackButton;

/// The title's button that opens this screen.
#[derive(Component)]
pub struct OpenSettingsButton;

pub struct SettingsMenuPlugin;

impl Plugin for SettingsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Settings), spawn)
            .add_systems(
                Update,
                (leave, rebuild)
                    .chain()
                    .run_if(in_state(AppState::Settings)),
            )
            .add_observer(activate_buttons);
    }
}

fn spawn(
    mut commands: Commands,
    settings: Res<Settings>,
    language: Res<Language>,
    fonts: Res<Fonts>,
) {
    let lang = *language;
    let size = crate::hud::text_size;
    let switch = |on: bool| ui(lang, if on { Ui::On } else { Ui::Off });
    commands.spawn((
        SettingsRoot,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(16.0),
            padding: UiRect::horizontal(Val::Px(16.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.07, 0.08, 0.10)),
        DespawnOnExit(AppState::Settings),
        children![
            (
                Text::new(ui(lang, Ui::Settings)),
                TextFont {
                    font: fonts.bold.clone().into(),
                    ..size(36.0)
                },
            ),
            big_button(
                format!(
                    "{} · {}",
                    ui(lang, Ui::Music),
                    switch(!settings.music_muted)
                ),
                &fonts,
                MusicButton,
            ),
            big_button(
                format!(
                    "{} · {}",
                    ui(lang, Ui::Effects),
                    switch(!settings.effects_muted)
                ),
                &fonts,
                EffectsButton,
            ),
            quiet_button(ui(lang, Ui::TestSound), &fonts, AudioTestButton),
            big_button(
                format!("{} · {}", ui(lang, Ui::LanguageKey), lang.code()),
                &fonts,
                LanguageButton,
            ),
            quiet_button(format!("‹ {}", ui(lang, Ui::Back)), &fonts, BackButton),
            (
                Text::new(format!(
                    "[M] {} · [L] {} · [ESC] {}",
                    ui(lang, Ui::Sound),
                    ui(lang, Ui::LanguageKey),
                    ui(lang, Ui::Back),
                )),
                size(15.0),
                TextColor(Color::srgb(0.72, 0.74, 0.70)),
                KeyHint,
            ),
        ],
    ));
}

fn leave(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::Backspace]) {
        next.set(AppState::Title);
    }
}

/// The labels show the current choices, so a change (by button, M or L)
/// rebuilds the screen.
fn rebuild(
    mut commands: Commands,
    roots: Query<Entity, With<SettingsRoot>>,
    settings: Res<Settings>,
    language: Res<Language>,
    fonts: Res<Fonts>,
) {
    if !settings.is_changed() && !language.is_changed() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    spawn(commands, settings, language, fonts);
}

#[allow(clippy::too_many_arguments)]
fn activate_buttons(
    activate: On<Activate>,
    opener: Query<(), With<OpenSettingsButton>>,
    music: Query<(), With<MusicButton>>,
    effects: Query<(), With<EffectsButton>>,
    language_button: Query<(), With<LanguageButton>>,
    back: Query<(), With<BackButton>>,
    mut settings: ResMut<Settings>,
    mut language: ResMut<Language>,
    mut next: ResMut<NextState<AppState>>,
) {
    let entity = activate.entity;
    if opener.get(entity).is_ok() {
        next.set(AppState::Settings);
    } else if music.get(entity).is_ok() {
        settings.music_muted = !settings.music_muted;
    } else if effects.get(entity).is_ok() {
        settings.effects_muted = !settings.effects_muted;
    } else if language_button.get(entity).is_ok() {
        *language = language.next();
    } else if back.get(entity).is_ok() {
        next.set(AppState::Title);
    }
}
