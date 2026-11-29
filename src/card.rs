//! The concept card shown after a level: it names the idea the level made the
//! player experience. The continue button or ENTER goes to the next level;
//! L changes language.
//! Like the HUD, the card has an empty `CardSlot` where features add a line
//! (the level time, for example) from an `Added<CardSlot>` query.

use bevy::prelude::*;

use crate::AppState;
use crate::campaign::{Campaign, Current, Progress};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::ui_kit::{KeyHint, big_button, button_row};

#[derive(Component)]
pub(crate) struct CardRoot;

#[derive(Component)]
pub(crate) struct ContinueButton;

/// Marks the node on the concept card where features add their lines.
#[derive(Component)]
pub struct CardSlot;

pub struct CardPlugin;

impl Plugin for CardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Card), spawn_card)
            .add_systems(
                Update,
                (rebuild_on_language_change, continue_on_enter)
                    .run_if(in_state(AppState::Card))
                    .run_if(crate::pause::not_paused),
            )
            .add_observer(continue_on_button);
    }
}

fn spawn_card(
    mut commands: Commands,
    current: Current,
    language: Res<Language>,
    fonts: Res<Fonts>,
) {
    let lang = *language;
    let level = &current.level().data;
    let card = &level.card;
    let size = |px: f32| TextFont {
        font_size: FontSize::Px(px),
        ..default()
    };
    let soft = TextColor(Color::srgb(0.72, 0.74, 0.70));
    let last = current.progress.is_last(&current.campaign);
    let next = ui(lang, if last { Ui::PlayAgain } else { Ui::NextLevel });
    // The end of the content so far says that more is coming.
    let closing = if last { ui(lang, Ui::MoreWorlds) } else { "" };
    // The earlier concepts this one reuses, when it names any.
    let builds_on = current.campaign.builds_on(current.progress.level, lang);

    commands.spawn((
        CardRoot,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            overflow: Overflow::scroll_y(),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.94)),
        DespawnOnExit(AppState::Card),
        children![
            (
                Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    min_height: Val::Px(0.0),
                    align_items: AlignItems::Center,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                children![(
                    Node {
                        width: Val::Percent(100.0),
                        max_width: Val::Px(760.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        padding: UiRect::all(Val::Px(24.0)),
                        ..default()
                    },
                    children![
                        (
                            Text::new(current.world().name.get(lang)),
                            TextFont {
                                font: fonts.bold.clone().into(),
                                ..size(15.0)
                            },
                            TextColor(Color::srgb(0.65, 0.70, 0.70)),
                        ),
                        (
                            Text::new(ui(lang, Ui::ConceptUnlocked)),
                            TextFont {
                                font: fonts.bold.clone().into(),
                                ..size(15.0)
                            },
                            TextColor(Color::srgb(0.95, 0.85, 0.30)),
                        ),
                        (
                            Text::new(current.text(&card.term, lang)),
                            TextFont {
                                font: fonts.bold.clone().into(),
                                ..size(42.0)
                            },
                        ),
                        (
                            Text::new(current.text(&card.origin, lang)),
                            size(16.0),
                            soft
                        ),
                        (
                            Text::new(builds_on.clone().unwrap_or_default()),
                            Node {
                                display: if builds_on.is_some() {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                ..default()
                            },
                            size(16.0),
                            TextColor(Color::srgb(0.95, 0.85, 0.30)),
                        ),
                        (Text::new(current.text(&card.definition, lang)), size(21.0)),
                        (
                            Text::new(format!(
                                "{}: {}",
                                ui(lang, Ui::Example),
                                current.text(&card.example, lang)
                            )),
                            size(17.0),
                            soft
                        ),
                        (
                            Text::new(format!(
                                "{}: {}",
                                ui(lang, Ui::TryIt),
                                current.text(&card.practice, lang)
                            )),
                            size(17.0),
                            TextColor(Color::srgb(0.45, 0.80, 0.70)),
                        ),
                        (
                            Text::new(if current.progress.collectibles.is_empty() {
                                String::new()
                            } else {
                                format!(
                                    "{}: {}",
                                    ui(lang, Ui::Insights),
                                    current.progress.collectibles.len()
                                )
                            }),
                            Node {
                                display: if current.progress.collectibles.is_empty() {
                                    Display::None
                                } else {
                                    Display::Flex
                                },
                                ..default()
                            },
                            size(15.0),
                            TextColor(Color::srgb(1.0, 0.88, 0.42)),
                        ),
                        (
                            CardSlot,
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(6.0),
                                ..default()
                            },
                        ),
                        (
                            Text::new(closing),
                            size(17.0),
                            TextColor(Color::srgb(0.95, 0.85, 0.30)),
                        ),
                    ]
                )],
            ),
            (
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(760.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.98)),
                children![
                    (
                        // Features can add optional controls next to the main one.
                        CardButtons,
                        button_row(),
                        children![big_button(next, &fonts, ContinueButton)],
                    ),
                    (
                        Text::new(format!(
                            "ENTER: {next}   ·   [L] {} · {}",
                            ui(lang, Ui::LanguageKey),
                            lang.code()
                        )),
                        size(15.0),
                        soft,
                        KeyHint,
                    ),
                ]
            ),
        ],
    ));
}

fn rebuild_on_language_change(
    mut commands: Commands,
    language: Res<Language>,
    roots: Query<Entity, With<CardRoot>>,
    current: Current,
    fonts: Res<Fonts>,
) {
    if !language.is_changed() || language.is_added() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    spawn_card(commands, current, language, fonts);
}

/// Marks the row of buttons on the card; features add theirs as children
/// from an `Added<CardButtons>` query.
#[derive(Component)]
pub struct CardButtons;

fn continue_on_enter(
    keys: Res<ButtonInput<KeyCode>>,
    campaign: Res<Campaign>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        advance(&campaign, &mut progress, &mut next);
    }
}

fn continue_on_button(
    activate: On<bevy_ui_widgets::Activate>,
    buttons: Query<(), With<ContinueButton>>,
    state: Res<State<AppState>>,
    campaign: Res<Campaign>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    if buttons.get(activate.entity).is_ok() && *state.get() == AppState::Card {
        advance(&campaign, &mut progress, &mut next);
    }
}

fn advance(campaign: &Campaign, progress: &mut Progress, next: &mut NextState<AppState>) {
    progress.advance(campaign);
    next.set(progress.level_entry(campaign));
}
