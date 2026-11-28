//! The title screen: the game's name, and either "start" or "continue" with
//! the saved level. BACKSPACE starts a new game when there is a save. On the
//! web it also gives the browser the key press it requires before any sound
//! may play. The game's version sits at the bottom, so a tester can tell
//! which build is running; the lines that name keys are hidden on a touch
//! screen.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_ui_widgets::Activate;

use crate::AppState;
use crate::campaign::{Campaign, Current, Progress};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::intro::{IntroView, OpenIntroButton};
use crate::route::OpenRouteButton;
use crate::save::{SaveFound, Settings};
use crate::settings_menu::OpenSettingsButton;
use crate::ui_kit::{KeyHint, big_button, button_row, quiet_button};

#[derive(Component)]
struct TitleRoot;

#[derive(Component)]
struct StartGameButton;

#[derive(Component)]
struct NewGameButton;

#[derive(Component)]
struct LanguageButton;

pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Title), spawn_title)
            .add_systems(
                Update,
                (rebuild_on_language_change, rebuild_on_window_resize, choose)
                    .chain()
                    .run_if(in_state(AppState::Title)),
            )
            .add_observer(activate_title_buttons);
    }
}

/// Whether there is progress worth continuing from.
fn can_continue(found: SaveFound, progress: &Progress) -> bool {
    found.0 && *progress != Progress::default()
}

/// Everything the title screen shows, read in one system parameter.
#[derive(bevy::ecs::system::SystemParam)]
struct TitleInputs<'w> {
    current: Current<'w>,
    found: Res<'w, SaveFound>,
    language: Res<'w, Language>,
    settings: Res<'w, Settings>,
    fonts: Res<'w, Fonts>,
}

fn spawn_title(
    commands: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    inputs: TitleInputs,
) {
    let window_width = windows.single().map(Window::width).unwrap_or(800.0);
    spawn_title_with_width(commands, window_width, &inputs);
}

fn spawn_title_with_width(mut commands: Commands, window_width: f32, inputs: &TitleInputs) {
    let TitleInputs {
        current,
        found,
        language,
        settings,
        fonts,
    } = inputs;
    let lang = **language;
    // The route map is worth opening once something is solved, or to test.
    let show_route = settings.dev || !current.progress.completed.is_empty();
    let compact = window_width < 600.0;
    let title_size = (window_width * 0.12).clamp(36.0, 64.0);
    let soft = TextColor(Color::srgb(0.72, 0.74, 0.70));
    let size = crate::hud::text_size;
    let start = if can_continue(**found, &current.progress) {
        format!(
            "ENTER: {} · {} · {}\nBACKSPACE: {}",
            ui(lang, Ui::Continue),
            current.label(lang),
            current.text(&current.level().data.title, lang),
            ui(lang, Ui::NewGame),
        )
    } else {
        format!("ENTER: {}", ui(lang, Ui::Start))
    };
    let button_label = if can_continue(**found, &current.progress) {
        ui(lang, Ui::Continue)
    } else {
        ui(lang, Ui::Start)
    };
    commands.spawn((
        TitleRoot,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(if compact { 12.0 } else { 18.0 }),
            ..default()
        },
        BackgroundColor(Color::srgb(0.07, 0.08, 0.10)),
        DespawnOnExit(AppState::Title),
        children![
            (
                Text::new("Paradigm Shift"),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::horizontal(Val::Px(12.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                TextFont {
                    font: fonts.bold.clone().into(),
                    ..size(title_size)
                },
                TextLayout::justify(Justify::Center),
            ),
            (
                Text::new(ui(lang, Ui::Tagline)),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::horizontal(Val::Px(16.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                size(if compact { 16.0 } else { 20.0 }),
                TextLayout::justify(Justify::Center),
                TextColor(Color::srgb(0.25, 0.70, 0.75)),
            ),
            (
                Text::new(ui(lang, Ui::IntroLine)),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::horizontal(Val::Px(16.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                size(if compact { 14.0 } else { 18.0 }),
                TextLayout::justify(Justify::Center),
                TextColor(Color::srgb(0.88, 0.89, 0.86)),
            ),
            (button_row(), {
                let continuing = can_continue(**found, &current.progress);
                Children::spawn((
                    Spawn(big_button(button_label, fonts, StartGameButton)),
                    SpawnIter(
                        show_route
                            .then(|| quiet_button(ui(lang, Ui::Route), fonts, OpenRouteButton))
                            .into_iter(),
                    ),
                    SpawnIter(
                        continuing
                            .then(|| quiet_button(ui(lang, Ui::NewGame), fonts, NewGameButton))
                            .into_iter(),
                    ),
                    Spawn(quiet_button(
                        ui(lang, Ui::Presentation),
                        fonts,
                        OpenIntroButton,
                    )),
                    Spawn(quiet_button(
                        format!("{} · {}", ui(lang, Ui::LanguageKey), lang.code()),
                        fonts,
                        LanguageButton,
                    )),
                    Spawn(quiet_button(
                        ui(lang, Ui::Settings),
                        fonts,
                        OpenSettingsButton,
                    )),
                ))
            }),
            (
                Text::new(start),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::horizontal(Val::Px(16.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                size(if compact { 13.0 } else { 18.0 }),
                TextLayout::justify(Justify::Center),
                KeyHint,
            ),
            (
                Text::new(format!(
                    "[L] {} · {}{} · [S] {}",
                    ui(lang, Ui::LanguageKey),
                    lang.code(),
                    if show_route {
                        format!(" · [R] {}", ui(lang, Ui::Route))
                    } else {
                        String::new()
                    },
                    ui(lang, Ui::Settings),
                )),
                size(if compact { 12.0 } else { 15.0 }),
                soft,
                KeyHint,
            ),
            (
                Text::new(if settings.dev {
                    ui(lang, Ui::DevKeys)
                } else {
                    ""
                }),
                size(if compact { 12.0 } else { 14.0 }),
                TextLayout::justify(Justify::Center),
                TextColor(Color::srgb(1.0, 0.80, 0.95)),
                KeyHint,
            ),
            (
                Text::new(version()),
                size(12.0),
                TextColor(Color::srgb(0.50, 0.52, 0.50)),
            ),
        ],
    ));
}

/// The version from Cargo.toml, as the title shows it.
pub fn version() -> &'static str {
    concat!("v", env!("CARGO_PKG_VERSION"))
}

#[allow(clippy::too_many_arguments)]
fn activate_title_buttons(
    activate: On<Activate>,
    start: Query<(), With<StartGameButton>>,
    new_game: Query<(), With<NewGameButton>>,
    language_button: Query<(), With<LanguageButton>>,
    campaign: Res<Campaign>,
    found: Res<SaveFound>,
    mut progress: ResMut<Progress>,
    mut language: ResMut<Language>,
    mut intro: ResMut<IntroView>,
    mut next: ResMut<NextState<AppState>>,
) {
    let entity = activate.entity;
    if start.get(entity).is_ok() {
        start_or_continue(*found, &campaign, &progress, &mut intro, &mut next);
    } else if new_game.get(entity).is_ok() {
        *progress = Progress::default();
        crate::intro::open(&mut intro, false, &mut next);
    } else if language_button.get(entity).is_ok() {
        *language = language.next();
    }
}

/// A new game starts with the presentation; a saved one goes straight on.
fn start_or_continue(
    found: SaveFound,
    campaign: &Campaign,
    progress: &Progress,
    intro: &mut IntroView,
    next: &mut NextState<AppState>,
) {
    if can_continue(found, progress) {
        next.set(progress.level_entry(campaign));
    } else {
        crate::intro::open(intro, false, next);
    }
}

/// Rebuilds the title when the language or the settings (development mode)
/// change.
fn rebuild_on_language_change(
    mut commands: Commands,
    roots: Query<Entity, With<TitleRoot>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    inputs: TitleInputs,
) {
    let language = &inputs.language;
    let settings = &inputs.settings;
    let changed = language.is_changed() || settings.is_changed();
    if !changed || (language.is_added() && settings.is_added()) {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let window_width = windows.single().map(Window::width).unwrap_or(800.0);
    spawn_title_with_width(commands, window_width, &inputs);
}

fn rebuild_on_window_resize(
    mut commands: Commands,
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    roots: Query<Entity, With<TitleRoot>>,
    inputs: TitleInputs,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if roots.is_empty() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    spawn_title_with_width(commands, window.width(), &inputs);
}

fn choose(
    keys: Res<ButtonInput<KeyCode>>,
    found: Res<SaveFound>,
    campaign: Res<Campaign>,
    settings: Res<Settings>,
    mut progress: ResMut<Progress>,
    mut intro: ResMut<IntroView>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Backspace) && can_continue(*found, &progress) {
        *progress = Progress::default();
        crate::intro::open(&mut intro, false, &mut next);
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        start_or_continue(*found, &campaign, &progress, &mut intro, &mut next);
    } else if keys.just_pressed(KeyCode::KeyR) && (settings.dev || !progress.completed.is_empty()) {
        next.set(AppState::Route);
    } else if keys.just_pressed(KeyCode::KeyI) {
        crate::intro::open(&mut intro, true, &mut next);
    } else if keys.just_pressed(KeyCode::KeyS) {
        next.set(AppState::Settings);
    }
}
