//! A pause overlay that keeps the current screen mounted while the player
//! opens settings or leaves the level.

use bevy::input_focus::{FocusCause, InputFocus, tab_navigation::TabIndex};
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::{Activate, ActivateOnPress, Button, ScrollArea, TextInput};
#[cfg(target_arch = "wasm32")]
use serde::Serialize;
use std::sync::{Mutex, mpsc};

use crate::AppState;
use crate::audio::AudioTestButton;
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::save::Settings;
use crate::ui_kit::{TouchFirst, big_button, quiet_button};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum PausePage {
    #[default]
    Menu,
    Settings,
    About,
    Feedback,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum FeedbackKind {
    Bug,
    #[default]
    Suggestion,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum FeedbackStatus {
    #[default]
    Idle,
    Sending,
    Sent,
    Failed,
    TooShort,
}

#[derive(Resource)]
struct FeedbackTransport {
    #[cfg(target_arch = "wasm32")]
    sender: mpsc::Sender<Result<(), ()>>,
    receiver: Mutex<mpsc::Receiver<Result<(), ()>>>,
    kind: FeedbackKind,
    status: FeedbackStatus,
}

#[cfg(target_arch = "wasm32")]
#[derive(Serialize)]
struct FeedbackPayload<'a> {
    category: &'static str,
    message: &'a str,
    version: &'static str,
    language: &'static str,
    screen: &'static str,
    level: &'a str,
}

#[derive(Component)]
struct FeedbackMessageInput;

#[derive(Component)]
struct FeedbackStatusText;

#[derive(Component)]
struct OpenPauseFeedbackButton;

#[derive(Component)]
struct FeedbackBugButton;

#[derive(Component)]
struct FeedbackSuggestionButton;

#[derive(Component)]
struct FeedbackSubmitButton;

#[derive(Resource, Default)]
pub(crate) struct PauseMenu {
    open: bool,
    page: PausePage,
    return_focus: Option<Entity>,
    feedback_sent: bool,
}

#[derive(Component)]
pub(crate) struct PauseButton;

#[derive(Component)]
struct PauseButtonBuiltFor(Language, bool);

#[derive(Component)]
struct PauseMenuRoot;

#[derive(Component)]
struct PauseMenuBuiltFor(Language, PausePage, bool, bool, FeedbackKind);

#[derive(Component)]
struct ResumeButton;

#[derive(Component)]
struct OpenPauseSettingsButton;

#[derive(Component)]
struct OpenAboutButton;

/// The About page's SeriousDesign block, covered by a native link on the web.
#[derive(Component)]
struct AboutLink;

/// Shown under the wordmark; the link itself lives in `index.html`.
const ABOUT_URL_LABEL: &str = "seriousdesign.net";

#[derive(Component)]
struct PauseRouteButton;

#[derive(Component)]
struct PauseTitleButton;

#[derive(Component)]
struct PauseBackButton;

#[derive(Component)]
struct PauseMusicButton;

#[derive(Component)]
struct PauseEffectsButton;

#[derive(Component)]
struct PauseLanguageButton;

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        let (_sender, receiver) = mpsc::channel();
        #[cfg(target_arch = "wasm32")]
        let sender = _sender;
        app.init_resource::<PauseMenu>()
            .insert_resource(FeedbackTransport {
                #[cfg(target_arch = "wasm32")]
                sender,
                receiver: Mutex::new(receiver),
                kind: FeedbackKind::default(),
                status: FeedbackStatus::Idle,
            })
            .add_systems(
                Update,
                (
                    handle_keys,
                    sync_pause_button,
                    receive_feedback,
                    sync_pause_menu,
                    sync_feedback_status,
                    sync_feedback_web_input,
                    sync_about_web_link,
                )
                    .chain(),
            )
            .add_observer(activate_pause_buttons)
            .add_observer(activate_pause_settings_buttons)
            .add_observer(activate_pause_feedback_buttons);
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
    // The presentation owns Escape to return to its previous screen.
    if escape && *state.get() == AppState::Intro && !pause.open {
        return;
    }
    // P is a valid letter while the profile prompt is focused.
    let pause_key = *state.get() != AppState::Prompt && keys.just_pressed(KeyCode::KeyP);
    if !escape && !pause_key {
        return;
    }

    if pause.open {
        if escape && matches!(pause.page, PausePage::Settings | PausePage::About) {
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
    pause.feedback_sent = false;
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
    touch: Res<TouchFirst>,
    buttons: Query<(Entity, &PauseButtonBuiltFor), With<PauseButton>>,
) {
    let wanted = can_pause(*state.get());
    let mut present = false;
    for (entity, built_for) in &buttons {
        if wanted && built_for.0 == *language && built_for.1 == touch.0 {
            present = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    if !wanted || present {
        return;
    }

    let lang = *language;
    let compact = touch.0;
    commands.spawn((
        Button,
        ActivateOnPress,
        PauseButton,
        PauseButtonBuiltFor(lang, compact),
        Node {
            position_type: PositionType::Absolute,
            // Keep the pause control clearly above the touch buttons, with
            // extra room for the optional Steelman button on small screens.
            bottom: Val::Px(if compact { 156.0 } else { 16.0 }),
            right: Val::Px(16.0),
            width: Val::Px(if compact { 36.0 } else { 40.0 }),
            height: Val::Px(if compact { 36.0 } else { 40.0 }),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgba(0.07, 0.11, 0.14, 0.94)),
        BorderColor::all(Color::srgb(0.48, 0.82, 0.80)),
        GlobalZIndex(10),
        children![(
            Node {
                width: Val::Px(12.0),
                height: Val::Px(14.0),
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            children![
                (pause_bar(), BackgroundColor(Color::srgb(0.98, 0.98, 0.95))),
                (pause_bar(), BackgroundColor(Color::srgb(0.98, 0.98, 0.95))),
            ],
        )],
    ));
}

fn pause_bar() -> Node {
    Node {
        width: Val::Px(4.0),
        height: Val::Px(14.0),
        border_radius: BorderRadius::all(Val::Px(2.0)),
        ..default()
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_pause_menu(
    mut commands: Commands,
    pause: Res<PauseMenu>,
    feedback: Res<FeedbackTransport>,
    language: Res<Language>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    roots: Query<(Entity, &PauseMenuBuiltFor), With<PauseMenuRoot>>,
    fonts: Res<Fonts>,
    current: crate::campaign::Current,
) {
    let wanted = pause.open && can_pause(*state.get());
    let mut present = false;
    for (entity, built_for) in &roots {
        if wanted
            && built_for.0 == *language
            && built_for.1 == pause.page
            && built_for.2 == settings.music_muted
            && built_for.3 == settings.effects_muted
            && built_for.4 == feedback.kind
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
            settings.music_muted,
            settings.effects_muted,
            feedback.kind,
            pause.feedback_sent,
            &current,
            *state.get(),
            &fonts,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_pause_menu(
    commands: &mut Commands,
    language: Language,
    page: PausePage,
    music_muted: bool,
    effects_muted: bool,
    feedback_kind: FeedbackKind,
    feedback_sent: bool,
    current: &crate::campaign::Current,
    state: AppState,
    fonts: &Fonts,
) {
    let root = commands
        .spawn((
            PauseMenuRoot,
            PauseMenuBuiltFor(language, page, music_muted, effects_muted, feedback_kind),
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
        let mut panel = parent.spawn((
            Node {
                width: Val::Px(390.0),
                max_width: Val::Percent(90.0),
                max_height: Val::Percent(100.0),
                overflow: if page == PausePage::Feedback {
                    Overflow::visible()
                } else {
                    Overflow::scroll_y()
                },
                padding: UiRect::all(Val::Px(24.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(12.0),
                border_radius: BorderRadius::all(Val::Px(18.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.07, 0.08, 0.10)),
            Pickable::default(),
        ));
        if page != PausePage::Feedback {
            panel.insert(ScrollArea);
        }
        panel.with_children(|panel| {
            let title = match page {
                PausePage::Menu => ui(language, Ui::Pause),
                PausePage::Settings => ui(language, Ui::Settings),
                PausePage::About => ui(language, Ui::About),
                PausePage::Feedback => ui(language, Ui::Feedback),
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
                    if feedback_sent {
                        panel.spawn((
                            Text::new(ui(language, Ui::FeedbackSent)),
                            size(15.0),
                            TextColor(Color::srgb(0.45, 0.80, 0.70)),
                        ));
                    }
                    panel.spawn(big_button(ui(language, Ui::Continue), fonts, ResumeButton));
                    panel.spawn(big_button(
                        ui(language, Ui::Settings),
                        fonts,
                        OpenPauseSettingsButton,
                    ));
                    #[cfg(target_arch = "wasm32")]
                    panel.spawn(quiet_button(
                        ui(language, Ui::Feedback),
                        fonts,
                        OpenPauseFeedbackButton,
                    ));
                    panel.spawn(quiet_button(
                        ui(language, Ui::About),
                        fonts,
                        OpenAboutButton,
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
                        format!("{} · {}", ui(language, Ui::Music), switch(!music_muted)),
                        fonts,
                        PauseMusicButton,
                    ));
                    panel.spawn(big_button(
                        format!("{} · {}", ui(language, Ui::Effects), switch(!effects_muted)),
                        fonts,
                        PauseEffectsButton,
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
                PausePage::About => {
                    // On the web a native link is laid over this block (see
                    // `sync_about_web_link`): a browser only opens a page from
                    // a real link the player taps.
                    panel.spawn((
                        AboutLink,
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(2.0),
                            ..default()
                        },
                        children![
                            (
                                Text::new("SeriousDesign"),
                                TextFont {
                                    font: fonts.brand.clone().into(),
                                    ..size(34.0)
                                },
                                TextLayout::justify(Justify::Center),
                                TextColor(Color::srgb(0.95, 0.78, 0.34)),
                            ),
                            (
                                Text::new(format!("{ABOUT_URL_LABEL} ›")),
                                size(15.0),
                                TextColor(Color::srgb(0.48, 0.82, 0.80)),
                            ),
                        ],
                    ));
                    panel.spawn((
                        Text::new("© 2026"),
                        size(16.0),
                        TextLayout::justify(Justify::Center),
                    ));
                    panel.spawn(quiet_button(ui(language, Ui::Back), fonts, PauseBackButton));
                }
                PausePage::Feedback => {
                    panel.spawn((
                        Text::new(ui(
                            language,
                            match feedback_kind {
                                FeedbackKind::Bug => Ui::FeedbackBugPrompt,
                                FeedbackKind::Suggestion => Ui::FeedbackSuggestionPrompt,
                            },
                        )),
                        crate::hud::text_size(17.0),
                        TextColor(Color::srgb(0.83, 0.87, 0.88)),
                    ));
                    panel.spawn((
                        Text::new(ui(language, Ui::FeedbackPrivacy)),
                        crate::hud::text_size(13.0),
                        TextColor(Color::srgb(0.60, 0.67, 0.69)),
                    ));
                    panel.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                        children![
                            big_button(ui(language, Ui::FeedbackBug), fonts, FeedbackBugButton),
                            big_button(
                                ui(language, Ui::FeedbackSuggestion),
                                fonts,
                                FeedbackSuggestionButton
                            ),
                        ],
                    ));
                    panel.spawn((
                        Text::new(format!(
                            "{}: {}",
                            ui(language, Ui::FeedbackLevel),
                            current.text(&current.level().data.title, language)
                        )),
                        size(13.0),
                        TextColor(Color::srgb(0.95, 0.78, 0.34)),
                    ));
                    panel.spawn((
                        Node {
                            min_height: Val::Px(112.0),
                            max_height: Val::Px(160.0),
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(10.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        TextInput,
                        EditableText {
                            visible_lines: Some(5.0),
                            allow_newlines: true,
                            ..default()
                        },
                        TextLayout {
                            linebreak: LineBreak::WordOrCharacter,
                            ..default()
                        },
                        TextCursorStyle::default(),
                        TextFont {
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.98, 0.98, 0.95)),
                        BackgroundColor(Color::srgb(0.11, 0.14, 0.17)),
                        BorderColor::all(Color::srgb(0.25, 0.70, 0.75)),
                        if cfg!(target_arch = "wasm32") {
                            Visibility::Hidden
                        } else {
                            Visibility::Inherited
                        },
                        FeedbackMessageInput,
                        TabIndex(0),
                    ));
                    panel.spawn((
                        Text::new(""),
                        crate::hud::text_size(14.0),
                        TextColor(Color::srgb(0.95, 0.78, 0.34)),
                        FeedbackStatusText,
                    ));
                    panel.spawn(big_button(
                        ui(language, Ui::FeedbackSend),
                        fonts,
                        FeedbackSubmitButton,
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
    open_about: Query<(), With<OpenAboutButton>>,
    route: Query<(), With<PauseRouteButton>>,
    title: Query<(), With<PauseTitleButton>>,
    back: Query<(), With<PauseBackButton>>,
    state: Res<State<AppState>>,
    mut pause: ResMut<PauseMenu>,
    mut time: ResMut<Time<Virtual>>,
    mut input_focus: ResMut<InputFocus>,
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
    } else if open_about.get(entity).is_ok() {
        pause.page = PausePage::About;
    } else if route.get(entity).is_ok() {
        close(&mut pause, &mut time, &mut input_focus, false);
        next.set(AppState::Route);
    } else if title.get(entity).is_ok() {
        close(&mut pause, &mut time, &mut input_focus, false);
        next.set(AppState::Title);
    } else if back.get(entity).is_ok() {
        pause.page = PausePage::Menu;
    }

    if !can_pause(*state.get()) {
        close(&mut pause, &mut time, &mut input_focus, false);
    }
}

fn activate_pause_settings_buttons(
    activate: On<Activate>,
    music: Query<(), With<PauseMusicButton>>,
    effects: Query<(), With<PauseEffectsButton>>,
    language_button: Query<(), With<PauseLanguageButton>>,
    mut settings: ResMut<Settings>,
    mut language: ResMut<Language>,
) {
    let entity = activate.entity;
    if music.get(entity).is_ok() {
        settings.music_muted = !settings.music_muted;
    } else if effects.get(entity).is_ok() {
        settings.effects_muted = !settings.effects_muted;
    } else if language_button.get(entity).is_ok() {
        *language = language.next();
    }
}

#[allow(clippy::too_many_arguments)]
fn activate_pause_feedback_buttons(
    activate: On<Activate>,
    open_feedback: Query<(), With<OpenPauseFeedbackButton>>,
    feedback_bug: Query<(), With<FeedbackBugButton>>,
    feedback_suggestion: Query<(), With<FeedbackSuggestionButton>>,
    feedback_submit_button: Query<(), With<FeedbackSubmitButton>>,
    _feedback_input: Query<&EditableText, With<FeedbackMessageInput>>,
    state: Res<State<AppState>>,
    mut pause: ResMut<PauseMenu>,
    mut time: ResMut<Time<Virtual>>,
    mut input_focus: ResMut<InputFocus>,
    language: Res<Language>,
    mut feedback: ResMut<FeedbackTransport>,
    current: crate::campaign::Current,
) {
    let entity = activate.entity;
    if open_feedback.get(entity).is_ok() {
        if feedback.status != FeedbackStatus::Sending {
            feedback.kind = FeedbackKind::Suggestion;
            feedback.status = FeedbackStatus::Idle;
        }
        pause.feedback_sent = false;
        pause.page = PausePage::Feedback;
    } else if feedback_bug.get(entity).is_ok() && feedback.status != FeedbackStatus::Sending {
        feedback.kind = FeedbackKind::Bug;
        feedback.status = FeedbackStatus::Idle;
    } else if feedback_suggestion.get(entity).is_ok() && feedback.status != FeedbackStatus::Sending
    {
        feedback.kind = FeedbackKind::Suggestion;
        feedback.status = FeedbackStatus::Idle;
    } else if feedback_submit_button.get(entity).is_ok() {
        if feedback.status == FeedbackStatus::Sending {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        let message = web_feedback_input().map_or_else(String::new, |input| input.value());
        #[cfg(not(target_arch = "wasm32"))]
        let message = _feedback_input
            .single()
            .map_or_else(|_| String::new(), |text| text.editor.text().to_string());
        if message.trim().chars().count() < 8 {
            feedback.status = FeedbackStatus::TooShort;
        } else {
            feedback.status = FeedbackStatus::Sending;
            #[cfg(target_arch = "wasm32")]
            submit_feedback(
                &message,
                feedback.kind,
                *language,
                *state.get(),
                current.level().id.as_str(),
                feedback.sender.clone(),
            );
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (&message, current);
                feedback.status = FeedbackStatus::Failed;
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = &language;

    if !can_pause(*state.get()) {
        close(&mut pause, &mut time, &mut input_focus, false);
    }
}

fn receive_feedback(mut feedback: ResMut<FeedbackTransport>, mut pause: ResMut<PauseMenu>) {
    let result = feedback
        .receiver
        .get_mut()
        .ok()
        .and_then(|receiver| receiver.try_recv().ok());
    let Some(result) = result else {
        return;
    };
    feedback.status = if result.is_ok() {
        #[cfg(target_arch = "wasm32")]
        if let Some(input) = web_feedback_input() {
            input.set_value("");
        };
        if pause.open && pause.page == PausePage::Feedback {
            pause.feedback_sent = true;
            pause.page = PausePage::Menu;
        }
        FeedbackStatus::Sent
    } else {
        FeedbackStatus::Failed
    };
}

fn sync_feedback_web_input(
    pause: Res<PauseMenu>,
    state: Res<State<AppState>>,
    #[cfg(target_arch = "wasm32")] fields: Query<
        (&ComputedNode, &UiGlobalTransform),
        With<FeedbackMessageInput>,
    >,
) {
    #[cfg(target_arch = "wasm32")]
    if let Some(input) = web_feedback_input() {
        let visible = pause.open && pause.page == PausePage::Feedback && can_pause(*state.get());
        if visible
            && let Ok((node, transform)) = fields.single()
            && node.size().min_element() > 0.0
            && let Some(window) = web_sys::window()
        {
            let center = bevy::math::Affine2::from(*transform).translation;
            let size = node.size();
            let dpr = window.device_pixel_ratio() as f32;
            let style = format!(
                "left:{:.2}px;top:{:.2}px;width:{:.2}px;height:{:.2}px",
                center.x / dpr,
                center.y / dpr,
                size.x / dpr,
                size.y / dpr
            );
            if input.get_attribute("style").as_deref() != Some(&style) {
                let _ = input.set_attribute("style", &style);
            }
        }
        if input.hidden() == visible {
            input.set_hidden(!visible);
            if !visible {
                let _ = input.blur();
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (pause, state);
}

/// Lays the page's native SeriousDesign link over the About block while the
/// About page is open, and hides it otherwise.
fn sync_about_web_link(
    pause: Res<PauseMenu>,
    state: Res<State<AppState>>,
    #[cfg(target_arch = "wasm32")] blocks: Query<
        (&ComputedNode, &UiGlobalTransform),
        With<AboutLink>,
    >,
) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;

        let Some(link) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("about-link"))
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return;
        };
        let mut visible = pause.open && pause.page == PausePage::About && can_pause(*state.get());
        if visible {
            match (blocks.single(), web_sys::window()) {
                (Ok((node, transform)), Some(window)) if node.size().min_element() > 0.0 => {
                    let center = bevy::math::Affine2::from(*transform).translation;
                    let size = node.size();
                    let dpr = window.device_pixel_ratio() as f32;
                    let style = format!(
                        "left:{:.2}px;top:{:.2}px;width:{:.2}px;height:{:.2}px",
                        center.x / dpr,
                        center.y / dpr,
                        size.x / dpr,
                        size.y / dpr
                    );
                    if link.get_attribute("style").as_deref() != Some(&style) {
                        let _ = link.set_attribute("style", &style);
                    }
                }
                // Not laid out yet: wait a frame rather than show it misplaced.
                _ => visible = false,
            }
        }
        if link.hidden() == visible {
            link.set_hidden(!visible);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (pause, state);
}

#[cfg(target_arch = "wasm32")]
fn web_feedback_input() -> Option<web_sys::HtmlTextAreaElement> {
    use wasm_bindgen::JsCast;

    web_sys::window()?
        .document()?
        .get_element_by_id("feedback-input")?
        .dyn_into()
        .ok()
}

fn sync_feedback_status(
    feedback: Res<FeedbackTransport>,
    language: Res<Language>,
    mut status: Query<&mut Text, With<FeedbackStatusText>>,
) {
    if !feedback.is_changed() && !language.is_changed() {
        return;
    }
    let message = match feedback.status {
        FeedbackStatus::Idle => "",
        FeedbackStatus::Sending => ui(*language, Ui::FeedbackSending),
        FeedbackStatus::Sent => ui(*language, Ui::FeedbackSent),
        FeedbackStatus::Failed => ui(*language, Ui::FeedbackFailed),
        FeedbackStatus::TooShort => ui(*language, Ui::FeedbackTooShort),
    };
    for mut text in &mut status {
        text.0 = message.to_owned();
    }
}

#[cfg(target_arch = "wasm32")]
fn submit_feedback(
    message: &str,
    kind: FeedbackKind,
    language: Language,
    state: AppState,
    level: &str,
    sender: mpsc::Sender<Result<(), ()>>,
) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{Request, RequestInit, RequestMode, Response};

    let payload = FeedbackPayload {
        category: match kind {
            FeedbackKind::Bug => "bug",
            FeedbackKind::Suggestion => "suggestion",
        },
        message,
        version: env!("CARGO_PKG_VERSION"),
        language: language.code(),
        screen: match state {
            AppState::Playing => "playing",
            AppState::Minigame => "minigame",
            AppState::Card => "card",
            AppState::Prompt => "prompt",
            AppState::Journal => "journal",
            AppState::GameOver => "game_over",
            AppState::Route => "route",
            AppState::Intro => "intro",
            AppState::Settings => "settings",
            AppState::Title => "title",
        },
        level,
    };
    let Ok(body) = serde_json::to_string(&payload) else {
        let _ = sender.send(Err(()));
        return;
    };

    wasm_bindgen_futures::spawn_local(async move {
        let result = async {
            let host = web_sys::window()
                .and_then(|window| window.location().hostname().ok())
                .unwrap_or_default();
            let endpoint = if host == "paradigm-shift.seriousdesign.net"
                || host.ends_with(".itch.io")
                || host == "itch.io"
                || host.ends_with(".itch.zone")
                || host == "itch.zone"
            {
                "https://paradigm-shift.seriousdesign.net/feedback.php"
            } else {
                "./feedback.php"
            };
            let options = RequestInit::new();
            options.set_method("POST");
            options.set_mode(RequestMode::Cors);
            options.set_body(&JsValue::from_str(&body));
            let request = Request::new_with_str_and_init(endpoint, &options).map_err(|_| ())?;
            let window = web_sys::window().ok_or(())?;
            let response = JsFuture::from(window.fetch_with_request(&request))
                .await
                .map_err(|_| ())?
                .dyn_into::<Response>()
                .map_err(|_| ())?;
            if response.ok() { Ok(()) } else { Err(()) }
        }
        .await;
        let _ = sender.send(result);
    });
}
