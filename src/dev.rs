//! Development mode: shortcuts for testing the campaign, off by default.
//!
//! F2 turns it on and off (it is saved with the settings); on the web,
//! `?dev=1` in the address turns it on and `?dev=0` off, which is the way in
//! on a phone. While it is on:
//! - a small panel on the right edge, in a level, a challenge or on the card,
//!   moves to the previous or next level, or solves the current one;
//! - the keys `[` / `]` (or PAGE UP / PAGE DOWN) change level and N solves it;
//! - the route map opens every level, reached or not.
//!
//! Solving here marks the level as completed and shows its card, without a
//! best time, so the journal and the route map can be tested quickly.

use bevy::prelude::*;
use bevy_ui_widgets::{Activate, ActivateOnPress, Button};

use crate::AppState;
use crate::campaign::{Campaign, Progress};
use crate::i18n::{Fonts, Language, Ui, ui};
use crate::save::Settings;
use crate::ui_kit::Weight;

/// What a development shortcut does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Jump {
    Previous,
    Next,
    Solve,
}

#[derive(Component)]
struct DevPanel;

/// The language and screen the panel was built for, to rebuild it when
/// either changes (the card has no "solve" button).
#[derive(Component)]
struct PanelBuiltFor(Language, AppState);

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        // Read once at startup, after the save: the address wins over it.
        if let Some(on) = flag_from_environment()
            && let Some(mut settings) = app.world_mut().get_resource_mut::<Settings>()
        {
            settings.dev = on;
        }
        app.add_systems(Update, (toggle, sync_panel).chain())
            .add_systems(
                Update,
                jump_on_keys
                    .run_if(is_on)
                    .run_if(on_level_screen)
                    .run_if(crate::pause::not_paused),
            )
            .add_observer(jump_on_button);
    }
}

/// Run condition: development mode is on.
pub fn is_on(settings: Res<Settings>) -> bool {
    settings.dev
}

/// The screens where the shortcuts and the panel make sense.
fn is_level_screen(state: AppState) -> bool {
    matches!(
        state,
        AppState::Playing | AppState::Minigame | AppState::Card
    )
}

fn on_level_screen(state: Res<State<AppState>>) -> bool {
    is_level_screen(*state.get())
}

/// `?dev=1` / `?dev=0` on the web, `PARADIGM_DEV=1` / `0` natively.
fn flag_from_environment() -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    let value = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .and_then(|search| {
            search
                .trim_start_matches('?')
                .split('&')
                .find_map(|pair| pair.strip_prefix("dev=").map(str::to_string))
        });
    #[cfg(not(target_arch = "wasm32"))]
    let value = std::env::var("PARADIGM_DEV").ok();
    value.map(|value| parse_flag(&value))
}

/// "0", "false" and "off" turn it off; anything else (even empty) on.
fn parse_flag(value: &str) -> bool {
    !matches!(value, "0" | "false" | "off")
}

fn toggle(keys: Res<ButtonInput<KeyCode>>, mut settings: ResMut<Settings>) {
    if keys.just_pressed(KeyCode::F2) {
        settings.dev = !settings.dev;
    }
}

/// Keeps the panel in step with the mode, the screen and the language:
/// spawned when wanted and missing, removed when no longer wanted.
fn sync_panel(
    mut commands: Commands,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    language: Res<Language>,
    fonts: Res<Fonts>,
    panels: Query<(Entity, &PanelBuiltFor), With<DevPanel>>,
) {
    let wanted = settings.dev && is_level_screen(*state.get());
    let mut present = false;
    for (entity, built_in) in &panels {
        if wanted && built_in.0 == *language && built_in.1 == *state.get() {
            present = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    if wanted && !present {
        spawn_panel(&mut commands, *language, &fonts, *state.get());
    }
}

fn spawn_panel(commands: &mut Commands, lang: Language, fonts: &Fonts, state: AppState) {
    let mut jumps = vec![(Jump::Previous, Ui::DevPrev), (Jump::Next, Ui::DevNext)];
    // On the card the level is already solved.
    if state != AppState::Card {
        jumps.push((Jump::Solve, Ui::DevWin));
    }
    commands
        .spawn((
            DevPanel,
            PanelBuiltFor(lang, state),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(8.0),
                top: Val::Percent(30.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(6.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.40, 0.10, 0.30, 0.55)),
            // Above the level, its HUD and the card.
            GlobalZIndex(10),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new(ui(lang, Ui::DevMode)),
                TextFont {
                    font: fonts.bold.clone().into(),
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextLayout::justify(Justify::Center),
                TextColor(Color::srgb(1.0, 0.80, 0.95)),
            ));
            for (jump, label) in jumps {
                panel.spawn((
                    Button,
                    ActivateOnPress,
                    // The shared paint system colours it like a quiet button.
                    Weight::Quiet,
                    jump,
                    Node {
                        min_height: Val::Px(40.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    children![(
                        Text::new(ui(lang, label)),
                        TextFont {
                            font: fonts.bold.clone().into(),
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.98, 0.98, 0.95)),
                        Pickable::IGNORE,
                    )],
                ));
            }
        });
}

fn jump_on_keys(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    campaign: Res<Campaign>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    let jump = if keys.any_just_pressed([KeyCode::BracketLeft, KeyCode::PageUp]) {
        Jump::Previous
    } else if keys.any_just_pressed([KeyCode::BracketRight, KeyCode::PageDown]) {
        Jump::Next
    } else if keys.just_pressed(KeyCode::KeyN) && *state.get() != AppState::Card {
        Jump::Solve
    } else {
        return;
    };
    apply(jump, &campaign, &mut progress, &mut next);
}

fn jump_on_button(
    activate: On<Activate>,
    buttons: Query<&Jump>,
    settings: Res<Settings>,
    campaign: Res<Campaign>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    if let Ok(&jump) = buttons.get(activate.entity)
        && settings.dev
    {
        apply(jump, &campaign, &mut progress, &mut next);
    }
}

/// Moves to another level, or solves this one. Changing level enters it the
/// way the game does (its question first, if it has one); entering the same
/// state again rebuilds the level from scratch.
fn apply(jump: Jump, campaign: &Campaign, progress: &mut Progress, next: &mut NextState<AppState>) {
    let last = campaign.levels.len() - 1;
    match jump {
        Jump::Previous => progress.level = progress.level.saturating_sub(1),
        Jump::Next => progress.level = (progress.level + 1).min(last),
        Jump::Solve => {
            let id = campaign.levels[progress.level].id.clone();
            progress.completed.insert(id);
            next.set(AppState::Card);
            return;
        }
    }
    next.set(progress.level_entry(campaign));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_flag_turns_dev_mode_on_unless_it_says_off() {
        assert!(parse_flag("1"));
        assert!(parse_flag(""));
        assert!(parse_flag("true"));
        assert!(!parse_flag("0"));
        assert!(!parse_flag("off"));
    }
}
