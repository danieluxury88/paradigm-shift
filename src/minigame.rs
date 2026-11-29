//! What every minigame shares: the screen frame (world, level title, hint),
//! the right/wrong feedback that makes a sound, the lost-round panel with
//! its retry button, and finishing the level. Each mode (`sort.rs`,
//! `vote.rs`, `words.rs`) is its own plugin with its own rules; this module
//! holds only what all three really use.
//!
//! Screens are drawn "immediate mode": a mode keeps its round in a resource
//! and redraws its whole screen whenever that resource or the language
//! changes. For a few dozen UI nodes this is cheap and keeps the code free
//! of entity bookkeeping.

use bevy::prelude::*;
use bevy_ui_widgets::Activate;

use crate::AppState;
use crate::campaign::Current;
use crate::card::CardSlot;
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::level::Mode;
use crate::player::LevelCompleted;
use crate::ui_kit::{big_button, button_row};

/// Sent when the player's choice was right or wrong, for sound.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feedback {
    Right,
    Wrong,
}

/// Sent by the lost-round panel's button; the active mode starts over.
#[derive(Message)]
pub struct RetryRound;

/// Lines a finished minigame shows on the concept card (its score, the
/// vote cast). Cleared whenever a minigame starts.
#[derive(Resource, Debug, Default)]
pub struct RoundSummary(pub Vec<String>);

/// Marks the root of a minigame screen.
#[derive(Component)]
pub struct MinigameRoot;

#[derive(Component)]
struct RetryButton;

pub struct MinigamePlugin;

impl Plugin for MinigamePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Feedback>()
            .add_message::<RetryRound>()
            .init_resource::<RoundSummary>()
            .add_systems(OnEnter(AppState::Minigame), clear_summary)
            .add_systems(OnEnter(AppState::Playing), clear_summary)
            .add_systems(
                Update,
                show_summary_on_card.run_if(in_state(AppState::Card)),
            )
            // After the modes rebuild their screens, before the layout.
            .add_systems(
                PostUpdate,
                fit_short_screens
                    .run_if(in_state(AppState::Minigame))
                    .before(bevy::ui::UiSystems::Prepare),
            )
            .add_observer(retry_on_button);
    }
}

/// Below this window height (logical pixels) a challenge screen is compact:
/// the world line is hidden and its texts shrink, so the choices start
/// within the first screen of a phone instead of below the fold.
const SHORT_SCREEN: f32 = 740.0;
const SHORT_SCREEN_TEXT: f32 = 0.85;

/// A challenge text with its full size, scaled down on a short screen.
#[derive(Component, Clone, Copy)]
pub struct FitText(pub f32);

/// The frame's world line, hidden on a short screen.
#[derive(Component)]
struct WorldLine;

fn fit_short_screens(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut texts: Query<(Ref<FitText>, &mut TextFont)>,
    mut world_lines: Query<(Ref<WorldLine>, &mut Node)>,
    mut was_short: Local<Option<bool>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let short = window.height() < SHORT_SCREEN;
    let changed = *was_short != Some(short);
    *was_short = Some(short);
    let scale = if short { SHORT_SCREEN_TEXT } else { 1.0 };
    for (fit, mut font) in &mut texts {
        if changed || fit.is_added() {
            font.font_size = FontSize::Px(fit.0 * scale);
        }
    }
    for (line, mut node) in &mut world_lines {
        if changed || line.is_added() {
            node.display = if short { Display::None } else { Display::Flex };
        }
    }
}

/// Run condition: the current level is played in the given mode.
pub fn mode_is(wanted: fn(&Mode) -> bool) -> impl Fn(Current) -> bool + Clone {
    move |current: Current| wanted(&current.level().data.mode)
}

/// Spawns the frame of a minigame screen and returns the entity of its body,
/// where the mode puts its own content. The frame scrolls on a short phone
/// screen and goes away when the minigame ends.
pub fn spawn_frame(
    commands: &mut Commands,
    current: &Current,
    language: Language,
    fonts: &Fonts,
) -> Entity {
    spawn_frame_with_footer(commands, current, language, fonts, None)
}

const MINIGAME_FOOTER_HEIGHT: f32 = 72.0;

/// Reserve a fixed row at the bottom for a primary action.
pub fn spawn_frame_with_footer(
    commands: &mut Commands,
    current: &Current,
    language: Language,
    fonts: &Fonts,
    footer: Option<Entity>,
) -> Entity {
    let level = &current.level().data;
    let size = crate::hud::text_size;
    let body = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(14.0),
            width: Val::Percent(100.0),
            ..default()
        })
        .id();
    let scroll = commands
        .spawn((
            bevy_ui_widgets::ScrollArea,
            Node {
                width: Val::Percent(100.0),
                position_type: if footer.is_some() {
                    PositionType::Absolute
                } else {
                    PositionType::Relative
                },
                top: Val::Px(0.0),
                bottom: if footer.is_some() {
                    Val::Px(MINIGAME_FOOTER_HEIGHT)
                } else {
                    Val::Auto
                },
                height: if footer.is_some() {
                    Val::Auto
                } else {
                    Val::Percent(100.0)
                },
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(16.0), Val::Px(20.0)),
                row_gap: Val::Px(14.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.07, 0.08, 0.10)),
        ))
        .with_children(|root| {
            root.spawn((
                WorldLine,
                Text::new(current.world().name.get(language)),
                TextFont {
                    font: fonts.bold.clone().into(),
                    ..size(15.0)
                },
                TextColor(Color::srgb(0.65, 0.70, 0.70)),
            ));
            root.spawn((
                Text::new(format!(
                    "{} · {}",
                    current.number(language),
                    current.text(&level.title, language)
                )),
                TextFont {
                    font: fonts.bold.clone().into(),
                    ..size(26.0)
                },
                FitText(26.0),
                TextLayout::justify(Justify::Center),
            ));
            root.spawn((
                Text::new(current.text(&level.hint, language)),
                size(17.0),
                FitText(17.0),
                TextLayout::justify(Justify::Center),
                TextColor(Color::srgb(0.75, 0.75, 0.72)),
                Node {
                    max_width: Val::Px(720.0),
                    ..default()
                },
            ));
        })
        .add_child(body)
        .id();
    if let Some(action) = footer {
        let footer = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Px(MINIGAME_FOOTER_HEIGHT),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.09, 0.11, 0.14)),
            ))
            .add_child(action)
            .id();
        commands
            .spawn((
                MinigameRoot,
                DespawnOnExit(AppState::Minigame),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
            ))
            .add_children(&[scroll, footer]);
    } else {
        commands
            .entity(scroll)
            .insert((MinigameRoot, DespawnOnExit(AppState::Minigame)));
    }
    body
}

/// A text block for a minigame body, wrapped to a readable width.
pub fn paragraph(text: impl Into<String>, px: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        crate::hud::text_size(px),
        FitText(px),
        TextColor(color),
        TextLayout::justify(Justify::Center),
        Node {
            width: Val::Percent(100.0),
            max_width: Val::Px(720.0),
            ..default()
        },
    )
}

/// The panel shown when a round is lost: what happened and a retry button.
/// Retrying restarts the round; campaign progress is never lost here.
pub fn spawn_lost_panel(
    commands: &mut Commands,
    body: Entity,
    message: &str,
    language: Language,
    fonts: &Fonts,
) {
    commands.entity(body).with_children(|panel| {
        panel.spawn(paragraph(message, 22.0, Color::srgb(0.95, 0.40, 0.35)));
        panel.spawn((
            button_row(),
            children![big_button(ui(language, Ui::TryAgain), fonts, RetryButton)],
        ));
    });
}

fn clear_summary(mut summary: ResMut<RoundSummary>) {
    summary.0.clear();
}

fn retry_on_button(
    activate: On<Activate>,
    buttons: Query<(), With<RetryButton>>,
    mut retry: MessageWriter<RetryRound>,
) {
    if buttons.get(activate.entity).is_ok() {
        retry.write(RetryRound);
    }
}

/// Ends the level as solved: the concept card comes next, and the level
/// counts as completed (journal, progress) exactly like reaching a goal.
pub fn finish(
    summary: Vec<String>,
    round_summary: &mut RoundSummary,
    completed: &mut MessageWriter<LevelCompleted>,
    next: &mut NextState<AppState>,
) {
    round_summary.0 = summary;
    completed.write(LevelCompleted);
    next.set(AppState::Card);
}

fn show_summary_on_card(
    mut commands: Commands,
    slots: Query<Entity, Added<CardSlot>>,
    summary: Res<RoundSummary>,
) {
    let Ok(slot) = slots.single() else {
        return;
    };
    commands.entity(slot).with_children(|parent| {
        for line in &summary.0 {
            parent.spawn((
                Text::new(line.clone()),
                crate::hud::text_size(17.0),
                TextColor(Color::srgb(0.95, 0.85, 0.30)),
            ));
        }
    });
}
