//! The route map: every world and level in play order, with the ones solved,
//! the one the player is on and the ones still ahead. Opened from the title.
//!
//! A level the player has reached (see `Progress::reached`) can be chosen and
//! played again; in development mode every level can. Tapping a level selects
//! it and shows its name; the play button (or ENTER) starts it. LEFT and
//! RIGHT move the selection, ESC goes back.
//!
//! Like the challenge screens, it is "immediate mode": the whole screen is
//! rebuilt whenever the selection or the language changes.

use bevy::prelude::*;
use bevy_ui_widgets::{Activate, ActivateOnPress, Button};

use crate::AppState;
use crate::campaign::{Campaign, Progress};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::save::Settings;
use crate::ui_kit::{big_button, button_row, quiet_button};

/// The level selected on the map, as an index into `Campaign::levels`.
#[derive(Resource, Debug, Default)]
pub struct RouteView {
    pub selected: usize,
}

#[derive(Component)]
struct RouteRoot;

/// A level on the map; `.0` is its index in `Campaign::levels`.
#[derive(Component)]
struct LevelNode(usize);

#[derive(Component)]
struct PlayButton;

#[derive(Component)]
struct BackButton;

/// The title's button that opens the map.
#[derive(Component)]
pub struct OpenRouteButton;

const SOLVED: Color = Color::srgb(0.16, 0.48, 0.52);
const AHEAD: Color = Color::srgb(0.20, 0.22, 0.26);
const LOCKED: Color = Color::srgba(0.20, 0.22, 0.26, 0.35);
const CURRENT: Color = Color::srgb(0.95, 0.85, 0.30);
const SELECTED: Color = Color::srgb(0.98, 0.98, 0.95);
const SOFT: Color = Color::srgb(0.72, 0.74, 0.70);

pub struct RoutePlugin;

impl Plugin for RoutePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RouteView>()
            .add_systems(OnEnter(AppState::Route), (point_at_frontier, spawn).chain())
            .add_systems(
                Update,
                (navigate, rebuild)
                    .chain()
                    .run_if(in_state(AppState::Route))
                    .run_if(crate::pause::not_paused),
            )
            .add_observer(route_buttons);
    }
}

/// Whether the player may play level `index` from the map.
fn open(campaign: &Campaign, progress: &Progress, settings: &Settings, index: usize) -> bool {
    settings.dev || progress.reached(campaign, index)
}

/// Opens the map on the first level not solved yet.
fn point_at_frontier(
    campaign: Res<Campaign>,
    progress: Res<Progress>,
    mut view: ResMut<RouteView>,
) {
    view.selected = progress.frontier(&campaign);
}

/// Starts the selected level the way every screen does: its question first.
fn play(
    campaign: &Campaign,
    progress: &mut Progress,
    index: usize,
    next: &mut NextState<AppState>,
) {
    progress.level = index;
    next.set(progress.level_entry(campaign));
}

fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    campaign: Res<Campaign>,
    settings: Res<Settings>,
    mut progress: ResMut<Progress>,
    mut view: ResMut<RouteView>,
    mut next: ResMut<NextState<AppState>>,
) {
    let last = campaign.levels.len() - 1;
    if keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::ArrowDown]) {
        view.selected = (view.selected + 1).min(last);
    }
    if keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::ArrowUp]) {
        view.selected = view.selected.saturating_sub(1);
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        && open(&campaign, &progress, &settings, view.selected)
    {
        play(&campaign, &mut progress, view.selected, &mut next);
    }
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::Backspace]) {
        next.set(AppState::Title);
    }
}

#[allow(clippy::too_many_arguments)]
fn route_buttons(
    activate: On<Activate>,
    nodes: Query<&LevelNode>,
    play_button: Query<(), With<PlayButton>>,
    back: Query<(), With<BackButton>>,
    opener: Query<(), With<OpenRouteButton>>,
    campaign: Res<Campaign>,
    settings: Res<Settings>,
    mut progress: ResMut<Progress>,
    mut view: ResMut<RouteView>,
    mut next: ResMut<NextState<AppState>>,
) {
    let entity = activate.entity;
    if let Ok(node) = nodes.get(entity) {
        // A second tap on the selected level plays it.
        if view.selected == node.0 && open(&campaign, &progress, &settings, node.0) {
            play(&campaign, &mut progress, node.0, &mut next);
        } else {
            view.selected = node.0;
        }
    } else if play_button.get(entity).is_ok()
        && open(&campaign, &progress, &settings, view.selected)
    {
        play(&campaign, &mut progress, view.selected, &mut next);
    } else if back.get(entity).is_ok() {
        next.set(AppState::Title);
    } else if opener.get(entity).is_ok() {
        next.set(AppState::Route);
    }
}

#[allow(clippy::too_many_arguments)]
fn rebuild(
    mut commands: Commands,
    view: Res<RouteView>,
    language: Res<Language>,
    roots: Query<Entity, With<RouteRoot>>,
    campaign: Res<Campaign>,
    progress: Res<Progress>,
    settings: Res<Settings>,
    fonts: Res<Fonts>,
) {
    let changed = view.is_changed() || language.is_changed() || settings.is_changed();
    if !changed || roots.is_empty() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    spawn(
        commands, view, language, campaign, progress, settings, fonts,
    );
}

fn spawn(
    mut commands: Commands,
    view: Res<RouteView>,
    language: Res<Language>,
    campaign: Res<Campaign>,
    progress: Res<Progress>,
    settings: Res<Settings>,
    fonts: Res<Fonts>,
) {
    let lang = *language;
    let size = crate::hud::text_size;
    let bold = |px: f32| TextFont {
        font: fonts.bold.clone().into(),
        ..size(px)
    };
    let selected = view.selected;
    let level = &campaign.levels[selected];
    let solved_count = campaign
        .levels
        .iter()
        .filter(|l| progress.completed.contains(&l.id))
        .count();

    // The selected level, described under the map: its name, and the
    // concept it taught once solved.
    let name = if level.data.mode.is_platform() {
        format!(
            "{} {} · {}",
            ui(lang, Ui::Level),
            campaign.number(selected, lang),
            level.data.title.get(lang)
        )
    } else {
        format!(
            "{} · {}",
            campaign.number(selected, lang),
            level.data.title.get(lang)
        )
    };
    let detail = if progress.completed.contains(&level.id) {
        crate::campaign::fill(level.data.card.term.get(lang), &progress.profile, lang)
    } else if open(&campaign, &progress, &settings, selected) {
        String::new()
    } else {
        ui(lang, Ui::NotReached).to_string()
    };
    let playable = open(&campaign, &progress, &settings, selected);

    commands
        .spawn((
            RouteRoot,
            bevy_ui_widgets::ScrollArea,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(16.0)),
                row_gap: Val::Px(14.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.07, 0.08, 0.10)),
            DespawnOnExit(AppState::Route),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(format!(
                    "{} · {solved_count}/{}",
                    ui(lang, Ui::Route).to_uppercase(),
                    campaign.levels.len()
                )),
                bold(24.0),
            ));
            root.spawn((
                Text::new(ui(lang, Ui::RouteHowTo)),
                size(15.0),
                TextLayout::justify(Justify::Center),
                TextColor(SOFT),
            ));
            if settings.dev {
                root.spawn((
                    Text::new(ui(lang, Ui::DevKeys)),
                    size(13.0),
                    TextLayout::justify(Justify::Center),
                    TextColor(Color::srgb(1.0, 0.80, 0.95)),
                ));
            }

            for (world_index, world) in campaign.worlds.iter().enumerate() {
                root.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    children![(Text::new(world.name.get(lang)), bold(16.0), TextColor(SOFT)),],
                ))
                .with_children(|column| {
                    column
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|path| {
                            let levels = campaign
                                .levels
                                .iter()
                                .enumerate()
                                .filter(|(_, l)| l.world == world_index);
                            for (position, (index, _)) in levels.enumerate() {
                                if position > 0 {
                                    // The road between two levels.
                                    path.spawn((
                                        Node {
                                            width: Val::Px(8.0),
                                            height: Val::Px(3.0),
                                            ..default()
                                        },
                                        BackgroundColor(SOFT.with_alpha(0.4)),
                                    ));
                                }
                                path.spawn(level_node(
                                    index, &campaign, &progress, &settings, selected, lang, &fonts,
                                ));
                            }
                        });
                });
            }

            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    padding: UiRect::top(Val::Px(6.0)),
                    ..default()
                },
                children![
                    (
                        Text::new(name),
                        bold(18.0),
                        TextLayout::justify(Justify::Center)
                    ),
                    (
                        Text::new(detail),
                        size(15.0),
                        TextLayout::justify(Justify::Center),
                        TextColor(CURRENT),
                    ),
                ],
            ));

            root.spawn(button_row()).with_children(|row| {
                row.spawn(quiet_button(
                    format!("‹ {}", ui(lang, Ui::Back)),
                    &fonts,
                    BackButton,
                ));
                if crate::journal::available(&campaign, &progress) {
                    row.spawn(quiet_button(
                        ui(lang, Ui::Journal),
                        &fonts,
                        crate::journal::OpenJournalButton,
                    ));
                }
                if playable {
                    row.spawn(big_button(
                        format!("{} ›", ui(lang, Ui::Play)),
                        &fonts,
                        PlayButton,
                    ));
                }
            });
        });
}

/// One level on the map: a round button with its number ("?" for a
/// challenge). Solved levels are filled, the current one has a yellow ring,
/// the selected one a white ring, and levels not reached are faded.
fn level_node(
    index: usize,
    campaign: &Campaign,
    progress: &Progress,
    settings: &Settings,
    selected: usize,
    lang: Language,
    fonts: &Fonts,
) -> impl Bundle {
    let level = &campaign.levels[index];
    let solved = progress.completed.contains(&level.id);
    let reachable = open(campaign, progress, settings, index);
    let label = if level.data.mode.is_platform() {
        campaign.number(index, lang)
    } else {
        "?".to_string()
    };
    let fill = if solved {
        SOLVED
    } else if reachable {
        AHEAD
    } else {
        LOCKED
    };
    let ring = if index == selected {
        SELECTED
    } else if index == progress.frontier(campaign) {
        CURRENT
    } else {
        Color::NONE
    };
    (
        Button,
        ActivateOnPress,
        LevelNode(index),
        Node {
            width: Val::Px(40.0),
            height: Val::Px(40.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Px(20.0)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(ring),
        children![(
            Text::new(label),
            TextFont {
                font: fonts.bold.clone().into(),
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(if reachable {
                SELECTED
            } else {
                SOFT.with_alpha(0.5)
            }),
            Pickable::IGNORE,
        )],
    )
}
