//! A pause overlay that keeps the current screen mounted while the player
//! opens settings or leaves the level.

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ActivateOnPress, Button};

use crate::AppState;
use crate::audio::AudioTestButton;
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::save::Settings;
use crate::ui_kit::{big_button, quiet_button};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum PausePage {
    #[default]
    Menu,
    Settings,
}

#[derive(Resource, Default)]
pub(crate) struct PauseMenu {
    open: bool,
    page: PausePage,
    return_focus: Option<Entity>,
}

#[derive(Component)]
struct PauseButton;

#[derive(Component)]
struct PauseButtonBuiltFor(Language);

#[derive(Component)]
struct PauseMenuRoot;

#[derive(Component)]
struct PauseMenuBuiltFor(Language, PausePage, bool);

#[derive(Component)]
struct ResumeButton;

#[derive(Component)]
struct OpenPauseSettingsButton;

#[derive(Component)]
struct PauseRouteButton;

#[derive(Component)]
struct PauseTitleButton;

#[derive(Component)]
struct PauseBackButton;

#[derive(Component)]
struct PauseSoundButton;

#[derive(Component)]
struct PauseLanguageButton;

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PauseMenu>()
            .add_systems(
                Update,
                (handle_keys, sync_pause_button, sync_pause_menu).chain(),
            )
            .add_observer(activate_pause_buttons);
    }
}

/// Run condition used by gameplay systems so keyboard input cannot keep
/// moving the player or advancing a challenge behind the pause overlay.
pub(crate) fn not_paused(pause: Option<Res<PauseMenu>>) -> bool {
    pause.is_none_or(|pause| !pause.open)
}

fn can_pause(state: AppState) -> bool {
    !matches!(state, AppState::Title | AppState::Settings)
}

fn handle_keys(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    mut pause: ResMut<PauseMenu>,
    mut time: ResMut<Time<Virtual>>,
    mut input_focus: ResMut<InputFocus>,
) {
    if !can_pause(*state.get()) {
        close(&mut pause, &mut time, &mut input_focus, false);
        return;
    }

    let escape = keys.just_pressed(KeyCode::Escape);
    // P is a valid letter while the profile prompt is focused.
    let pause_key = *state.get() != AppState::Prompt && keys.just_pressed(KeyCode::KeyP);
    if !escape && !pause_key {
        return;
    }

    if pause.open {
        if escape && pause.page == PausePage::Settings {
            pause.page = PausePage::Menu;
        } else {
            close(&mut pause, &mut time, &mut input_focus, true);
        }
    } else {
        open(&mut pause, &mut time, &mut input_focus);
    }
}

fn open(pause: &mut PauseMenu, time: &mut Time<Virtual>, input_focus: &mut InputFocus) {
    pause.open = true;
    pause.page = PausePage::Menu;
    pause.return_focus = input_focus.get();
    time.pause();
    input_focus.clear();
}

fn close(
    pause: &mut PauseMenu,
    time: &mut Time<Virtual>,
    input_focus: &mut InputFocus,
    restore_focus: bool,
) {
    pause.open = false;
    pause.page = PausePage::Menu;
    time.unpause();
    if let Some(entity) = pause.return_focus.take()
        && restore_focus
    {
        input_focus.set(entity, FocusCause::Navigated);
    }
}

fn sync_pause_button(
    mut commands: Commands,
    state: Res<State<AppState>>,
    language: Res<Language>,
    buttons: Query<(Entity, &PauseButtonBuiltFor), With<PauseButton>>,
    fonts: Res<Fonts>,
) {
    let wanted = can_pause(*state.get());
    let mut present = false;
    for (entity, built_for) in &buttons {
        if wanted && built_for.0 == *language {
            present = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    if !wanted || present {
        return;
    }

    let lang = *language;
    commands.spawn((
        Button,
        ActivateOnPress,
        PauseButton,
        PauseButtonBuiltFor(lang),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            right: Val::Px(12.0),
            min_width: Val::Px(96.0),
            height: Val::Px(52.0),
            padding: UiRect::horizontal(Val::Px(14.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(12.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.12, 0.18, 0.22, 0.88)),
        BorderColor::all(Color::srgb(0.25, 0.70, 0.75)),
        GlobalZIndex(10),
        children![(
            Text::new(format!("II  {}", ui(lang, Ui::Pause))),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(17.0),
                ..default()
            },
            TextColor(Color::srgb(0.98, 0.98, 0.95)),
        )],
    ));
}

fn sync_pause_menu(
    mut commands: Commands,
    pause: Res<PauseMenu>,
    language: Res<Language>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    roots: Query<(Entity, &PauseMenuBuiltFor), With<PauseMenuRoot>>,
    fonts: Res<Fonts>,
) {
    let wanted = pause.open && can_pause(*state.get());
    let mut present = false;
    for (entity, built_for) in &roots {
        if wanted
            && built_for.0 == *language
            && built_for.1 == pause.page
            && built_for.2 == settings.muted
        {
            present = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    if wanted && !present {
        spawn_pause_menu(
            &mut commands,
            *language,
            pause.page,
            settings.muted,
            *state.get(),
            &fonts,
        );
    }
}

fn spawn_pause_menu(
    commands: &mut Commands,
    language: Language,
    page: PausePage,
    muted: bool,
    state: AppState,
    fonts: &Fonts,
) {
    let root = commands
        .spawn((
            PauseMenuRoot,
            PauseMenuBuiltFor(language, page, muted),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.04, 0.82)),
            GlobalZIndex(30),
            Pickable::default(),
        ))
        .id();
    let size = crate::hud::text_size;
    let switch = |on: bool| ui(language, if on { Ui::On } else { Ui::Off });
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                Node {
                    width: Val::Px(390.0),
                    max_width: Val::Percent(90.0),
                    padding: UiRect::all(Val::Px(24.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: Val::Px(12.0),
                    border_radius: BorderRadius::all(Val::Px(18.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.08, 0.10)),
                Pickable::default(),
            ))
            .with_children(|panel| {
                let title = match page {
                    PausePage::Menu => ui(language, Ui::Pause),
                    PausePage::Settings => ui(language, Ui::Settings),
                };
                panel.spawn((
                    Text::new(title),
                    TextFont {
                        font: fonts.bold.clone().into(),
                        ..size(32.0)
                    },
                    TextColor(Color::srgb(0.98, 0.98, 0.95)),
                    Node {
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ));

                match page {
                    PausePage::Menu => {
                        panel.spawn(big_button(ui(language, Ui::Continue), fonts, ResumeButton));
                        panel.spawn(big_button(
                            ui(language, Ui::Settings),
                            fonts,
                            OpenPauseSettingsButton,
                        ));
                        if state != AppState::Route {
                            panel.spawn(quiet_button(
                                ui(language, Ui::Route),
                                fonts,
                                PauseRouteButton,
                            ));
                        }
                        panel.spawn(quiet_button(
                            ui(language, Ui::ToTitle),
                            fonts,
                            PauseTitleButton,
                        ));
                    }
                    PausePage::Settings => {
                        panel.spawn(big_button(
                            format!("{} · {}", ui(language, Ui::Sound), switch(!muted)),
                            fonts,
                            PauseSoundButton,
                        ));
                        panel.spawn(quiet_button(
                            ui(language, Ui::TestSound),
                            fonts,
                            AudioTestButton,
                        ));
                        panel.spawn(big_button(
                            format!("{} · {}", ui(language, Ui::LanguageKey), language.code()),
                            fonts,
                            PauseLanguageButton,
                        ));
                        panel.spawn(quiet_button(
                            format!("‹ {}", ui(language, Ui::Back)),
                            fonts,
                            PauseBackButton,
                        ));
                    }
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn activate_pause_buttons(
    activate: On<Activate>,
    pause_button: Query<(), With<PauseButton>>,
    resume: Query<(), With<ResumeButton>>,
    open_settings: Query<(), With<OpenPauseSettingsButton>>,
    route: Query<(), With<PauseRouteButton>>,
    title: Query<(), With<PauseTitleButton>>,
    back: Query<(), With<PauseBackButton>>,
    sound: Query<(), With<PauseSoundButton>>,
    language_button: Query<(), With<PauseLanguageButton>>,
    state: Res<State<AppState>>,
    mut pause: ResMut<PauseMenu>,
    mut time: ResMut<Time<Virtual>>,
    mut input_focus: ResMut<InputFocus>,
    mut settings: ResMut<Settings>,
    mut language: ResMut<Language>,
    mut next: ResMut<NextState<AppState>>,
) {
    let entity = activate.entity;
    if pause_button.get(entity).is_ok() {
        if pause.open {
            close(&mut pause, &mut time, &mut input_focus, true);
        } else {
            open(&mut pause, &mut time, &mut input_focus);
        }
    } else if resume.get(entity).is_ok() {
        close(&mut pause, &mut time, &mut input_focus, true);
    } else if open_settings.get(entity).is_ok() {
        pause.page = PausePage::Settings;
    } else if route.get(entity).is_ok() {
        close(&mut pause, &mut time, &mut input_focus, false);
        next.set(AppState::Route);
    } else if title.get(entity).is_ok() {
        close(&mut pause, &mut time, &mut input_focus, false);
        next.set(AppState::Title);
    } else if back.get(entity).is_ok() {
        pause.page = PausePage::Menu;
    } else if sound.get(entity).is_ok() {
        settings.muted = !settings.muted;
    } else if language_button.get(entity).is_ok() {
        *language = language.next();
    }

    if !can_pause(*state.get()) {
        close(&mut pause, &mut time, &mut input_focus, false);
    }
}
