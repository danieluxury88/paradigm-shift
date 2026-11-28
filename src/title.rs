//! The title screen: the game's name, and either "start" or "continue" with
//! the saved level. BACKSPACE starts a new game when there is a save. On the
//! web it also gives the browser the key press it requires before any sound
//! may play.

use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::window::PrimaryWindow;
use bevy_ui_widgets::{Activate, ActivateOnPress, Button};

use crate::AppState;
use crate::campaign::{Campaign, Current, Progress};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::save::SaveFound;

#[derive(Component)]
struct TitleRoot;

#[derive(Component)]
struct StartGameButton;

pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Title), spawn_title)
            .add_systems(
                Update,
                (
                    rebuild_on_language_change,
                    rebuild_on_window_resize,
                    choose,
                    paint_start_button,
                )
                    .chain()
                    .run_if(in_state(AppState::Title)),
            )
            .add_observer(activate_start_button);
    }
}

/// Whether there is progress worth continuing from.
fn can_continue(found: SaveFound, progress: &Progress) -> bool {
    found.0 && *progress != Progress::default()
}

fn spawn_title(
    commands: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    current: Current,
    found: Res<SaveFound>,
    language: Res<Language>,
    fonts: Res<Fonts>,
) {
    let window_width = windows.single().map(Window::width).unwrap_or(800.0);
    spawn_title_with_width(commands, window_width, current, found, language, fonts);
}

fn spawn_title_with_width(
    mut commands: Commands,
    window_width: f32,
    current: Current,
    found: Res<SaveFound>,
    language: Res<Language>,
    fonts: Res<Fonts>,
) {
    let lang = *language;
    let compact = window_width < 600.0;
    let title_size = (window_width * 0.12).clamp(36.0, 64.0);
    let soft = TextColor(Color::srgb(0.72, 0.74, 0.70));
    let size = crate::hud::text_size;
    let start = if can_continue(*found, &current.progress) {
        format!(
            "ENTER: {} · {} {} · {}\nBACKSPACE: {}",
            ui(lang, Ui::Continue),
            ui(lang, Ui::Level),
            current.number(),
            current.text(&current.level().data.title, lang),
            ui(lang, Ui::NewGame),
        )
    } else {
        format!("ENTER: {}", ui(lang, Ui::Start))
    };
    let button_label = if can_continue(*found, &current.progress) {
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
            (
                Button,
                ActivateOnPress,
                StartGameButton,
                Node {
                    width: Val::Px((window_width * 0.72).clamp(220.0, 260.0)),
                    min_height: Val::Px(60.0),
                    padding: UiRect::horizontal(Val::Px(24.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.16, 0.48, 0.52)),
                children![(
                    Text::new(button_label),
                    TextFont {
                        font: fonts.bold.clone().into(),
                        ..size(if compact { 20.0 } else { 22.0 })
                    },
                    TextColor(Color::srgb(0.98, 0.98, 0.95)),
                )],
            ),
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
            ),
            (
                Text::new(format!(
                    "[L] {} · {}",
                    ui(lang, Ui::LanguageKey),
                    lang.code()
                )),
                size(if compact { 12.0 } else { 15.0 }),
                soft,
            ),
        ],
    ));
}

fn activate_start_button(
    activate: On<Activate>,
    buttons: Query<(), With<StartGameButton>>,
    campaign: Res<Campaign>,
    progress: ResMut<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    if buttons.get(activate.entity).is_ok() {
        next.set(progress.level_entry(&campaign));
    }
}

fn paint_start_button(mut buttons: Query<(&StartGameButton, Has<Pressed>, &mut BackgroundColor)>) {
    for (_, pressed, mut background) in &mut buttons {
        background.0 = if pressed {
            Color::srgb(0.20, 0.58, 0.62)
        } else {
            Color::srgb(0.16, 0.48, 0.52)
        };
    }
}

fn rebuild_on_language_change(
    mut commands: Commands,
    language: Res<Language>,
    roots: Query<Entity, With<TitleRoot>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    current: Current,
    found: Res<SaveFound>,
    fonts: Res<Fonts>,
) {
    if !language.is_changed() || language.is_added() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let window_width = windows.single().map(Window::width).unwrap_or(800.0);
    spawn_title_with_width(commands, window_width, current, found, language, fonts);
}

fn rebuild_on_window_resize(
    mut commands: Commands,
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    roots: Query<Entity, With<TitleRoot>>,
    current: Current,
    found: Res<SaveFound>,
    language: Res<Language>,
    fonts: Res<Fonts>,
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
    spawn_title_with_width(commands, window.width(), current, found, language, fonts);
}

fn choose(
    keys: Res<ButtonInput<KeyCode>>,
    found: Res<SaveFound>,
    campaign: Res<Campaign>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Backspace) && can_continue(*found, &progress) {
        *progress = Progress::default();
        next.set(progress.level_entry(&campaign));
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        next.set(progress.level_entry(&campaign));
    }
}
