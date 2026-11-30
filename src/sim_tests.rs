//! Headless simulation tests: the real game plugins run without a window or
//! renderer, with simulated key presses and a fixed 60 fps clock. They check
//! that levels play as designed, not just that their files parse.

use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use crate::AppState;
use crate::campaign::{Campaign, Progress};
use crate::i18n::Language;
use crate::lens::ActiveLens;
use crate::level::{Cell, LevelGrid};
use crate::lives::Lives;
use crate::player::Player;
use crate::save::Store;
use crate::solver;

const FRAME: Duration = Duration::from_micros(16_667);

/// A game without rendering, starting at the given level (0-based).
fn game(level: usize) -> App {
    game_with_store(level, Box::new(crate::save::MemoryStore::default()))
}

/// Like `game`, with the save kept in the given store.
fn game_with_store(level: usize, store: Box<dyn crate::save::Store>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .init_resource::<ButtonInput<KeyCode>>()
        // The word search reads the mouse and touches directly.
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<bevy::input::touch::Touches>()
        .init_resource::<ClearColor>()
        .init_resource::<bevy::input_focus::InputFocus>()
        // Screens need a language and a bold font; no text is rendered here.
        .init_resource::<crate::i18n::Language>()
        .insert_resource(crate::i18n::Fonts {
            bold: Handle::default(),
            brand: Handle::default(),
        })
        // Pictures are never drawn here; empty handles are enough.
        .init_resource::<crate::art::ArtBank>()
        .init_state::<AppState>()
        .insert_resource(crate::save::SaveStore(store))
        .add_plugins((
            crate::campaign::CampaignPlugin,
            crate::save::SavePlugin,
            crate::level::LevelPlugin,
            crate::lens::LensPlugin,
            crate::player::PlayerPlugin,
            crate::straw::StrawPlugin,
            crate::hazards::HazardsPlugin,
            crate::lives::LivesPlugin,
            crate::card::CardPlugin,
            crate::prompt::PromptPlugin,
            crate::timer::TimerPlugin,
            crate::journal::JournalPlugin,
            crate::gadgets::GadgetsPlugin,
        ))
        .add_plugins((
            crate::minigame::MinigamePlugin,
            crate::aim::AimPlugin,
            crate::planes::PlanesPlugin,
            crate::values::ValuesPlugin,
            crate::sort::SortPlugin,
            crate::vote::VotePlugin,
            crate::words::WordsPlugin,
            crate::dev::DevPlugin,
            crate::route::RoutePlugin,
            crate::intro::IntroPlugin,
            crate::settings_menu::SettingsMenuPlugin,
            crate::pause::PausePlugin,
            crate::title::TitlePlugin,
            crate::ui_kit::UiKitPlugin,
        ));
    app.world_mut().resource_mut::<Progress>().level = level;
    // Straight into the level, past any question it would ask first.
    let platform = app.world().resource::<Campaign>().levels[level]
        .data
        .mode
        .is_platform();
    // Initialize the title state before forcing a direct level entry. This
    // mirrors a user starting after the app's first frame without letting
    // the initial-state transition overwrite the test's requested screen.
    app.update();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(if platform {
            AppState::Playing
        } else {
            AppState::Minigame
        });
    app.update();
    app.update();
    let expected = if platform {
        AppState::Playing
    } else {
        AppState::Minigame
    };
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        expected,
        "test fixture did not enter its requested level"
    );
    app
}

fn player_position(app: &mut App) -> Vec2 {
    let mut query = app.world_mut().query_filtered::<&Transform, With<Player>>();
    query
        .single(app.world())
        .expect("one player")
        .translation
        .truncate()
}

fn straw_cells(app: &App) -> usize {
    let grid = app.world().resource::<LevelGrid>();
    grid.cells
        .iter()
        .flatten()
        .filter(|&&c| c == Cell::Straw)
        .count()
}

fn hold(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
}

fn release(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(key);
}

/// Runs `frames` updates. `just_pressed` is cleared after each frame, as
/// Bevy's input plugin would do, so a press acts once.
fn run(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
    }
}

#[test]
fn holding_right_moves_right_steadily() {
    let mut app = game(level_index("01-two-ways-of-seeing"));
    run(&mut app, 30); // land on the ground first
    let mut previous = player_position(&mut app);
    hold(&mut app, KeyCode::ArrowRight);
    for _ in 0..60 {
        run(&mut app, 1);
        let now = player_position(&mut app);
        assert!(now.x >= previous.x, "moved left: {previous} -> {now}");
        previous = now;
    }
    // One second at 220 px/s, minus nothing: the first stretch is flat.
    assert!(previous.x > -300.0, "too slow: {previous}");
}

#[test]
fn jumping_into_the_level_one_wall_does_not_pass_through() {
    let mut app = game(level_index("01-two-ways-of-seeing"));
    run(&mut app, 30);

    hold(&mut app, KeyCode::ArrowRight);
    run(&mut app, 85);
    tap(&mut app, KeyCode::Space);
    run(&mut app, 120);

    let position = player_position(&mut app);
    assert!(
        position.x < 0.0,
        "jumping must not pass the vertical wall; ended at {position}"
    );
}

#[test]
fn straw_collapses_under_the_player_and_returns_after_respawn() {
    let mut app = game(level_index("03-straw-men"));
    let original = straw_cells(&app);
    assert!(original > 0, "level 3 has straw");

    run(&mut app, 30);
    hold(&mut app, KeyCode::ArrowRight);
    let mut collapsed = false;
    for _ in 0..240 {
        run(&mut app, 1);
        if straw_cells(&app) == 0 {
            collapsed = true;
            break;
        }
    }
    assert!(
        collapsed,
        "walking onto the straw bridge should collapse it"
    );
    release(&mut app, KeyCode::ArrowRight);

    // The player falls through and is put back at the start with the straw restored.
    let mut restored = false;
    for _ in 0..240 {
        run(&mut app, 1);
        if straw_cells(&app) == original {
            restored = true;
            break;
        }
    }
    assert!(restored, "straw comes back after the respawn");
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Playing
    );
}

fn in_card(app: &App) -> bool {
    *app.world().resource::<State<AppState>>().get() == AppState::Card
}

fn tap(app: &mut App, key: KeyCode) {
    hold(app, key);
    run(app, 1);
    release(app, key);
}

/// Finds a route with the solver, then plays it in the real app: every
/// plugin, every system order, the same fixed clock.
fn assert_solvable(level: usize) -> App {
    let (mut app, problem, start) = landed_start(level);
    let steel = app
        .world()
        .resource::<Campaign>()
        .is_unlocked(crate::campaign::Feature::Steelman, level);
    let options = solver::Options { shift: true, steel };
    let plan = solver::solve(&problem, start, options)
        .unwrap_or_else(|| panic!("level {}: the solver found no route", level + 1));

    for (i, action) in plan.iter().enumerate() {
        release(&mut app, KeyCode::ArrowLeft);
        release(&mut app, KeyCode::ArrowRight);
        match action.direction {
            1 => hold(&mut app, KeyCode::ArrowRight),
            -1 => hold(&mut app, KeyCode::ArrowLeft),
            _ => {}
        }
        if action.jump {
            hold(&mut app, KeyCode::Space);
        }
        if action.shift {
            hold(&mut app, KeyCode::ShiftLeft);
        }
        if action.steel {
            hold(&mut app, KeyCode::KeyE);
        }
        for _ in 0..solver::FRAMES_PER_ACTION {
            run(&mut app, 1);
            release(&mut app, KeyCode::Space);
            release(&mut app, KeyCode::ShiftLeft);
            release(&mut app, KeyCode::KeyE);
            if in_card(&app) {
                return app;
            }
        }
        if i + 1 == plan.len() {
            // Touching the goal sets the next state, which applies at the
            // start of the following update.
            run(&mut app, 1);
        }
    }
    assert!(
        in_card(&app),
        "level {}: the replayed route missed the goal, ended at {}",
        level + 1,
        player_position(&mut app)
    );
    app
}

/// A level after the player has landed, with what the solver needs: the
/// grid, the level's physics, the frame time the app uses and the exact
/// start state.
fn landed_start(level: usize) -> (App, solver::Problem, solver::State) {
    let mut app = game(level);
    run(&mut app, 30);
    let mut query = app.world_mut().query::<(&Player, &Transform)>();
    let (player, transform) = query.single(app.world()).expect("one player");
    let state = solver::State {
        position: transform.translation.truncate(),
        player: player.clone(),
        lens: app.world().resource::<ActiveLens>().0,
        steel: None,
        time: app.world().resource::<crate::hazards::Pressure>().0,
    };
    let campaign = app.world().resource::<Campaign>();
    let problem = solver::Problem {
        grid: app.world().resource::<LevelGrid>().clone(),
        physics: *app.world().resource::<crate::player::Physics>(),
        rules: campaign.levels[level].data.rules,
        delta: app.world().resource::<Time>().delta_secs(),
    };
    (app, problem, state)
}

/// Levels solvable in one lens, by id. A level may leave SHIFT optional on
/// purpose (level 2 is a gentle introduction); a new level only goes here
/// when its design intends it.
const SHIFT_OPTIONAL: &[&str] = &["02-inside-and-outside"];

/// Levels that cannot be solved without the Steelman, by id: the tests
/// prove it, so the gadget is a real tool and not only a shortcut.
const NEEDS_STEELMAN: &[&str] = &[
    "13-thinking-together",
    "17-the-nearby-need",
    "18-the-overlapping-ground",
];

/// The core promise of the game: no single lens reaches the goal, except
/// where the design says SHIFT is optional.
#[test]
fn only_the_listed_levels_are_solvable_in_one_lens() {
    let campaign = Campaign::load();
    let one_lens = solver::Options {
        shift: false,
        steel: false,
    };
    let mut single_lens = Vec::new();
    for index in platform_levels() {
        let level = &campaign.levels[index];
        let (_, problem, start) = landed_start(index);
        if solver::solve(&problem, start, one_lens).is_some() {
            single_lens.push(level.id.as_str());
        }
    }
    assert_eq!(
        single_lens, SHIFT_OPTIONAL,
        "levels solvable without SHIFT (update SHIFT_OPTIONAL only when that is the design)"
    );
}

#[test]
fn the_steelman_levels_cannot_be_solved_without_it() {
    let shift_only = solver::Options {
        shift: true,
        steel: false,
    };
    for id in NEEDS_STEELMAN {
        let (_, problem, start) = landed_start(level_index(id));
        assert!(
            solver::solve(&problem, start, shift_only).is_none(),
            "{id} is solvable without the Steelman"
        );
    }
}

#[test]
fn every_platform_level_is_solvable() {
    for level in platform_levels() {
        let _ = assert_solvable(level);
    }
}

/// Indices of the platform levels: the ones the solver plays.
fn platform_levels() -> Vec<usize> {
    let campaign = Campaign::load();
    (0..campaign.levels.len())
        .filter(|&i| campaign.levels[i].data.mode.is_platform())
        .collect()
}

fn state(app: &App) -> AppState {
    *app.world().resource::<State<AppState>>().get()
}

fn lives_left(app: &App) -> Option<u32> {
    app.world().resource::<Lives>().left
}

/// Moves to another level the way the game does: set the progress, then
/// re-enter `Playing`.
fn go_to_level(app: &mut App, level: usize) {
    app.world_mut().resource_mut::<Progress>().level = level;
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    run(app, 2);
}

#[test]
fn lives_unlock_at_level_4() {
    assert_eq!(
        lives_left(&game(level_index("03-straw-men"))),
        None,
        "level 3 has no lives yet"
    );
    assert_eq!(lives_left(&game(level_index("04-either-or"))), Some(5));
}

#[test]
fn restarting_costs_a_life_and_running_out_restarts_the_level_in_world_1() {
    let level_4 = level_index("04-either-or");
    let mut app = game(level_4);
    for expected in (1..5).rev() {
        tap(&mut app, KeyCode::KeyR);
        assert_eq!(lives_left(&app), Some(expected));
    }
    tap(&mut app, KeyCode::KeyR);
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::GameOver);

    tap(&mut app, KeyCode::Enter);
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Playing);
    assert_eq!(app.world().resource::<Progress>().level, level_4);
    assert_eq!(lives_left(&app), Some(5));
}

#[test]
fn running_out_in_world_2_returns_to_its_first_level() {
    let mut app = game(level_index("10-the-silent-reply"));
    assert_eq!(lives_left(&app), Some(5));
    for _ in 0..5 {
        tap(&mut app, KeyCode::KeyR);
    }
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::GameOver);
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 1);
    assert_eq!(
        app.world().resource::<Progress>().level,
        level_index("09-signal-and-noise")
    );
    assert_eq!(lives_left(&app), Some(5));
}

#[test]
fn lives_carry_over_within_a_world_and_refill_in_the_next() {
    let mut app = game(level_index("04-either-or"));
    tap(&mut app, KeyCode::KeyR);
    go_to_level(&mut app, level_index("06-the-unfitting-star"));
    assert_eq!(lives_left(&app), Some(4), "same world keeps the budget");
    go_to_level(&mut app, level_index("14-the-borrowed-answer"));
    assert_eq!(lives_left(&app), Some(4), "a new world refills it");
}

#[test]
fn progress_is_saved_and_restored_in_the_next_session() {
    let store = std::sync::Arc::new(crate::save::MemoryStore::default());
    let mut first = game_with_store(
        level_index("01-two-ways-of-seeing"),
        Box::new(store.clone()),
    );
    assert!(store.load().is_none(), "loading alone writes nothing");
    go_to_level(&mut first, 5);
    assert!(store.load().is_some(), "the new level was saved");

    // A new session: build without forcing a level, as the real game does.
    let mut second = App::new();
    second
        .add_plugins((MinimalPlugins, StatesPlugin))
        .init_resource::<crate::i18n::Language>()
        .insert_resource(crate::save::SaveStore(Box::new(store)))
        .add_plugins((crate::campaign::CampaignPlugin, crate::save::SavePlugin));
    assert_eq!(second.world().resource::<Progress>().level, 5);
    assert!(second.world().resource::<crate::save::SaveFound>().0);
}

#[test]
fn level_6_asks_for_the_name_and_the_texts_use_it() {
    let level_6 = level_index("06-the-unfitting-star");
    let mut app = game(level_index("05-what-fits"));
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Card);
    run(&mut app, 2);
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Prompt);

    let mut fields = app.world_mut().query::<&mut bevy::text::EditableText>();
    fields
        .single_mut(app.world_mut())
        .expect("one editable profile field")
        .editor_mut()
        .set_text("Ada");
    let confirm = app
        .world_mut()
        .query_filtered::<Entity, With<crate::prompt::ConfirmButton>>()
        .single(app.world())
        .expect("visible confirm button");
    app.world_mut()
        .trigger(bevy_ui_widgets::Activate { entity: confirm });
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Playing);
    run(&mut app, 2);
    let tiles = app
        .world_mut()
        .query::<&crate::level::Tile>()
        .iter(app.world())
        .count();
    assert!(
        tiles > 0,
        "the level's tiles are spawned after the question"
    );
    player_position(&mut app); // panics unless exactly one player exists

    let progress = app.world().resource::<Progress>().clone();
    assert_eq!(progress.level, level_6);
    assert_eq!(progress.profile.name.as_deref(), Some("Ada"));
    let campaign = app.world().resource::<Campaign>();
    let example = &campaign.levels[level_6].data.card.example;
    let text = crate::campaign::fill(example.get(Language::En), &progress.profile, Language::En);
    assert!(text.starts_with("Ada "), "{text}");
}

#[test]
fn the_question_is_not_asked_again_once_answered() {
    let mut app = game(level_index("04-either-or"));
    app.world_mut().resource_mut::<Progress>().profile.name = Some("Ada".into());
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Card);
    run(&mut app, 2);
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Playing);
}

fn best_time(app: &App, level: usize) -> Option<f32> {
    let id = &app.world().resource::<Campaign>().levels[level].id;
    app.world()
        .resource::<Progress>()
        .best_times
        .get(id)
        .copied()
}

#[test]
fn the_timer_records_best_times_once_unlocked() {
    let level_7 = level_index("07-the-shared-crossing");
    let app = assert_solvable(level_7);
    assert_eq!(best_time(&app, level_7), None, "level 7 has no timer yet");

    let level_9 = level_index("09-signal-and-noise");
    let app = assert_solvable(level_9);
    let time = best_time(&app, level_9).expect("level 9 records a time");
    assert!(time > 1.0 && time < 60.0, "plausible time: {time}");
    let last = app
        .world()
        .resource::<crate::timer::LastRun>()
        .0
        .expect("a run");
    assert!(last.is_record());
}

#[test]
fn solved_levels_go_into_the_journal_which_j_opens_from_the_card() {
    let mut app = assert_solvable(level_index("01-two-ways-of-seeing"));
    assert_eq!(app.world().resource::<Progress>().completed.len(), 1);
    // Level 1 has no journal yet: J does nothing on its card.
    run(&mut app, 1);
    tap(&mut app, KeyCode::KeyJ);
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Card);

    let mut app = assert_solvable(level_index("03-straw-men"));
    run(&mut app, 1);
    tap(&mut app, KeyCode::KeyJ);
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Journal);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Escape);
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Card, "ESC returns to the card");
}

#[test]
fn the_steelman_reinforces_the_other_lens_platform_once_per_level() {
    use crate::gadgets::Charges;
    let cell =
        |app: &App, col: usize, row: usize| app.world().resource::<LevelGrid>().cells[row][col];

    // Level 10 has no gadget yet.
    let mut app = game(level_index("10-the-silent-reply"));
    tap(&mut app, KeyCode::KeyE);
    assert_eq!(
        app.world().resource::<Charges>().0,
        0,
        "locked before level 12"
    );

    // Level 12: walk left under the "B" platform at row 9, columns 12-13.
    let mut app = game(level_index("12-a-fair-reading"));
    run(&mut app, 30);
    hold(&mut app, KeyCode::ArrowLeft);
    while player_position(&mut app).x > -48.0 {
        run(&mut app, 1);
    }
    release(&mut app, KeyCode::ArrowLeft);
    assert_eq!(cell(&app, 13, 9), Cell::LensOnly(crate::lens::Lens::Second));

    tap(&mut app, KeyCode::KeyE);
    run(&mut app, 1);
    assert_eq!(cell(&app, 13, 9), Cell::Steel);
    assert_eq!(cell(&app, 12, 9), Cell::Steel, "the whole platform");
    let painted = app
        .world_mut()
        .query::<(&crate::level::GridPos, &Sprite)>()
        .iter(app.world())
        .find(|(pos, _)| pos.0 == 13 && pos.1 == 9)
        .map(|(_, sprite)| sprite.color);
    assert_eq!(painted, Some(crate::lens::STEEL), "the steel is visible");
    assert_eq!(app.world().resource::<Charges>().0, 0);

    tap(&mut app, KeyCode::KeyE);
    assert_eq!(
        cell(&app, 9, 8),
        Cell::LensOnly(crate::lens::Lens::Second),
        "no charge left for a second platform"
    );

    tap(&mut app, KeyCode::KeyR);
    run(&mut app, 1);
    assert_eq!(cell(&app, 13, 9), Cell::LensOnly(crate::lens::Lens::Second));
    assert_eq!(
        app.world().resource::<Charges>().0,
        1,
        "a respawn resets the level"
    );
}

/// The index of a level by its file name, so tests survive new levels.
fn level_index(id: &str) -> usize {
    Campaign::load()
        .levels
        .iter()
        .position(|level| level.id == id)
        .unwrap_or_else(|| panic!("no level {id}"))
}

#[test]
fn level_5_jumps_farther_than_its_pit_and_the_ordinary_jump_does_not() {
    use crate::player::Physics;
    let campaign = Campaign::load();
    let star = &campaign.levels[level_index("06-the-unfitting-star")];
    let grid = LevelGrid::parse(&star.data.map).unwrap();
    // The pit: the longest run of empty cells in the bottom row.
    let bottom = &grid.cells[grid.height - 1];
    let (mut pit, mut run) = (0, 0);
    for cell in bottom {
        run = if *cell == Cell::Empty { run + 1 } else { 0 };
        pit = pit.max(run);
    }
    // A jump must carry the player's box from one edge to the other.
    let needed = pit as f32 * crate::TILE - Player::HALF_SIZE.x * 2.0;
    let ordinary = Physics::default().jump_distance();
    let anomaly = Physics::for_rules(&star.data.rules).jump_distance();
    assert!(
        ordinary < needed,
        "the ordinary jump ({ordinary}) must fall short of {needed}"
    );
    // A comfortable margin for a phone: about a fifth of a second of running.
    assert!(
        anomaly > needed + 40.0,
        "level 5's jump ({anomaly}) must clear {needed} with room to spare"
    );
}

#[test]
fn only_the_anomaly_levels_change_the_jump() {
    // The anomaly's long jump, and world 1's closing level that reuses it.
    const LONG_JUMP: &[&str] = &["06-the-unfitting-star", "08-the-shift"];
    for level in Campaign::load().levels {
        if !LONG_JUMP.contains(&level.id.as_str()) {
            assert_eq!(
                level.data.rules.jump, 1.0,
                "level {} changes the jump; list it here if that is intended",
                level.id
            );
        }
    }
}

#[test]
fn the_noise_catches_a_player_who_waits_and_restarts_the_level() {
    let mut app = game(level_index("09-signal-and-noise"));
    let start = player_position(&mut app);
    let pressure = |app: &App| app.world().resource::<crate::hazards::Pressure>().0;
    // Stand still on the ground: the noise reaches it after six seconds.
    run(&mut app, 60 * 5);
    assert!(pressure(&app) > 4.9, "no respawn yet");
    run(&mut app, 60 * 2);
    assert!(pressure(&app) < 2.0, "caught and restarted");
    assert_eq!(player_position(&mut app).x, start.x);
}

#[test]
fn the_countdown_sends_the_player_back_when_it_runs_out() {
    let mut app = game(level_index("16-the-unassigned-seat"));
    run(&mut app, 60 * 14);
    let lives = lives_left(&app);
    run(&mut app, 60 * 2);
    assert_eq!(
        lives_left(&app),
        lives.map(|l| l - 1),
        "running out of time costs a life"
    );
}

fn sort_data(app: &App) -> crate::sort::SortData {
    let campaign = app.world().resource::<Campaign>();
    let level = &campaign.levels[app.world().resource::<Progress>().level];
    match &level.data.mode {
        crate::level::Mode::Sort(data) => data.clone(),
        _ => panic!("not a sorting level"),
    }
}

const DIGITS: [KeyCode; 4] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
];

#[test]
fn the_campaign_square_is_won_by_sorting_every_message() {
    let id = "c2-the-campaign-square";
    let mut app = game(level_index(id));
    assert_eq!(state(&app), AppState::Minigame);
    let data = sort_data(&app);
    for item in &data.items {
        if item.full.is_some() {
            tap(&mut app, KeyCode::ShiftLeft);
            assert!(app.world().resource::<crate::sort::SortRound>().full);
        }
        tap(&mut app, DIGITS[item.bin]);
        tap(&mut app, KeyCode::Enter);
    }
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Card);
    assert!(app.world().resource::<Progress>().completed.contains(id));
    let summary = &app.world().resource::<crate::minigame::RoundSummary>().0;
    assert!(
        summary[0].ends_with(&format!("{0} / {0}", data.items.len())),
        "{summary:?}"
    );
}

#[test]
fn too_many_wrong_groups_lose_the_round_without_leaving_it() {
    let mut app = game(level_index("c2-the-campaign-square"));
    let data = sort_data(&app);
    for item in data.items.iter().take(data.mistakes as usize + 1) {
        tap(&mut app, DIGITS[(item.bin + 1) % data.bins.len()]);
        tap(&mut app, KeyCode::Enter);
    }
    assert!(app.world().resource::<crate::sort::SortRound>().lost);
    assert_eq!(state(&app), AppState::Minigame);
    app.world_mut().write_message(crate::minigame::RetryRound);
    run(&mut app, 1);
    assert_eq!(
        *app.world().resource::<crate::sort::SortRound>(),
        crate::sort::SortRound::default(),
        "retry starts the round over"
    );
}

#[test]
fn voting_records_how_many_voices_were_heard_not_a_right_answer() {
    let id = "c3-ready-to-vote";
    let mut app = game(level_index(id));
    tap(&mut app, KeyCode::Digit1);
    tap(&mut app, KeyCode::ShiftLeft);
    tap(&mut app, KeyCode::KeyV);
    tap(&mut app, KeyCode::Digit2);
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Card);
    assert!(app.world().resource::<Progress>().completed.contains(id));
    let summary = &app.world().resource::<crate::minigame::RoundSummary>().0;
    assert!(summary[1].ends_with("2 / 4"), "{summary:?}");
}

#[test]
fn the_word_search_builds_its_grid_in_the_current_language() {
    let mut app = game(level_index("c1-map-and-territory"));
    let round = app.world().resource::<crate::words::WordsRound>().clone();
    let grid = round.grid.expect("a grid");
    assert!(
        grid.words.contains(&"TERRENO".to_string()),
        "{:?}",
        grid.words
    );
    assert_eq!(round.found, vec![false; 6]);
    run(&mut app, 5);
    assert_eq!(state(&app), AppState::Minigame);
}

#[test]
fn challenges_are_named_without_renumbering_the_levels() {
    let mut app = game(level_index("06-the-unfitting-star"));
    run(&mut app, 1);
    let current = app
        .world_mut()
        .run_system_once(|current: crate::campaign::Current| current.number(Language::En))
        .unwrap();
    assert_eq!(current, "6");
    let mut app = game(level_index("c1-map-and-territory"));
    let current = app
        .world_mut()
        .run_system_once(|current: crate::campaign::Current| current.number(Language::Es))
        .unwrap();
    assert_eq!(current, "Reto");
}

fn set_dev(app: &mut App, on: bool) {
    app.world_mut().resource_mut::<crate::save::Settings>().dev = on;
}

#[test]
fn dev_mode_moves_between_levels_and_rebuilds_them() {
    let mut app = game(level_index("01-two-ways-of-seeing"));
    let first = level_index("01-two-ways-of-seeing");
    // Off by default: the keys do nothing.
    tap(&mut app, KeyCode::BracketRight);
    run(&mut app, 2);
    assert_eq!(app.world().resource::<Progress>().level, first);

    set_dev(&mut app, true);
    run(&mut app, 1);
    let start = player_position(&mut app);
    tap(&mut app, KeyCode::BracketRight);
    run(&mut app, 2);
    assert_eq!(app.world().resource::<Progress>().level, first + 1);
    assert_eq!(state(&app), AppState::Playing);
    // Entering `Playing` again rebuilt the level: one player, on level 2's
    // start, not level 1's.
    let second = player_position(&mut app);
    assert_ne!(start, second, "the level was not rebuilt");

    tap(&mut app, KeyCode::BracketLeft);
    run(&mut app, 2);
    assert_eq!(app.world().resource::<Progress>().level, first);
    // Back on level 1's start cell (the player may still be landing).
    assert!(player_position(&mut app).distance(start) < crate::TILE / 2.0);

    // Into a challenge and out again.
    let challenge = level_index("c1-map-and-territory");
    app.world_mut().resource_mut::<Progress>().level = challenge - 1;
    tap(&mut app, KeyCode::PageDown);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Minigame);
}

#[test]
fn dev_mode_solves_a_level_without_recording_a_time() {
    let mut app = game(level_index("09-signal-and-noise"));
    set_dev(&mut app, true);
    tap(&mut app, KeyCode::KeyN);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Card);
    let progress = app.world().resource::<Progress>();
    assert!(progress.completed.contains("09-signal-and-noise"));
    assert!(progress.best_times.is_empty());
    // On the card, ] goes on like the continue button.
    tap(&mut app, KeyCode::BracketRight);
    run(&mut app, 2);
    assert_eq!(
        app.world().resource::<Progress>().level,
        level_index("10-the-silent-reply")
    );
}

#[test]
fn the_route_map_opens_only_the_levels_reached() {
    let campaign = Campaign::load();
    let mut progress = Progress::default();
    assert!(progress.reached(&campaign, 0));
    assert!(!progress.reached(&campaign, 1));
    for level in &campaign.levels[..3] {
        progress.completed.insert(level.id.clone());
    }
    progress.level = 3;
    assert!(progress.reached(&campaign, 2), "solved");
    assert!(progress.reached(&campaign, 3), "the next step");
    assert!(!progress.reached(&campaign, 4), "beyond the next step");
    assert_eq!(progress.frontier(&campaign), 3);
}

#[test]
fn the_route_map_replays_a_solved_level() {
    let mut app = game(level_index("01-two-ways-of-seeing"));
    {
        let campaign = Campaign::load();
        let mut progress = app.world_mut().resource_mut::<Progress>();
        for level in &campaign.levels[..3] {
            progress.completed.insert(level.id.clone());
        }
        progress.level = 3;
    }
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Route);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Route);
    // It opens on the frontier; going right past it selects a level not
    // reached, and ENTER does nothing there.
    assert_eq!(
        app.world().resource::<crate::route::RouteView>().selected,
        3
    );
    tap(&mut app, KeyCode::ArrowRight);
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Route);
    // Back to level 2, solved: ENTER plays it.
    for _ in 0..3 {
        tap(&mut app, KeyCode::ArrowLeft);
    }
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Playing);
    assert_eq!(app.world().resource::<Progress>().level, 1);

    // In development mode, any level opens.
    set_dev(&mut app, true);
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Route);
    run(&mut app, 2);
    for _ in 0..5 {
        tap(&mut app, KeyCode::ArrowRight);
    }
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 2);
    assert_eq!(app.world().resource::<Progress>().level, 8);
}

#[test]
fn the_presentation_leads_into_level_1_or_back_to_the_title() {
    let mut app = game(level_index("01-two-ways-of-seeing"));
    {
        let world = app.world_mut();
        world.resource_scope(|world, mut view: Mut<crate::intro::IntroView>| {
            crate::intro::open(
                &mut view,
                false,
                &mut world.resource_mut::<NextState<AppState>>(),
            );
        });
    }
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Intro);
    for _ in 0..4 {
        tap(&mut app, KeyCode::Enter);
        run(&mut app, 1);
        assert_eq!(state(&app), AppState::Intro);
    }
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Playing);

    // Opened from the title, ESC returns there.
    {
        let world = app.world_mut();
        world.resource_scope(|world, mut view: Mut<crate::intro::IntroView>| {
            crate::intro::open(
                &mut view,
                true,
                &mut world.resource_mut::<NextState<AppState>>(),
            );
        });
    }
    run(&mut app, 2);
    tap(&mut app, KeyCode::Escape);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Title);
}

#[test]
fn the_opening_aim_challenge_spawns_its_controls() {
    let mut app = game(level_index("c0-aim-for-the-good"));
    assert_eq!(state(&app), AppState::Minigame);
    let buttons = app
        .world_mut()
        .query_filtered::<Entity, With<bevy_ui_widgets::Button>>()
        .iter(app.world())
        .count();
    assert_eq!(
        buttons, 3,
        "the aim challenge should offer fire, retry, and the persistent pause controls"
    );
}

#[test]
fn a_long_concept_card_scrolls_to_its_continue_button() {
    let mut app = game(level_index("c9-emotional-and-rational"));
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Card);
    run(&mut app, 2);

    let root = app
        .world_mut()
        .query_filtered::<&Node, With<crate::card::CardRoot>>()
        .single(app.world())
        .unwrap();
    assert_eq!(root.overflow, Overflow::scroll_y());
    assert_eq!(root.width, Val::Percent(100.0));
    assert_eq!(
        app.world_mut()
            .query_filtered::<Entity, With<crate::card::ContinueButton>>()
            .iter(app.world())
            .count(),
        1,
        "the continue control stays in the scrollable card"
    );
}

#[test]
fn the_phone_pause_icon_sits_below_the_lives_hud_and_above_touch_controls() {
    let mut app = game(level_index("04-either-or"));
    app.world_mut()
        .resource_mut::<crate::ui_kit::TouchFirst>()
        .0 = true;
    run(&mut app, 2);

    let pause = app
        .world_mut()
        .query_filtered::<&Node, With<crate::pause::PauseButton>>()
        .single(app.world())
        .unwrap();
    assert_eq!(pause.width, Val::Px(36.0));
    assert_eq!(pause.height, Val::Px(36.0));
    assert_eq!(pause.bottom, Val::Px(156.0));
    assert_eq!(pause.right, Val::Px(16.0));
    assert!(app.world().resource::<Lives>().left.is_some());
}

#[test]
fn the_emotional_and_rational_planes_are_both_seen_before_the_vote_reflection() {
    let mut app = game(level_index("c9-emotional-and-rational"));
    assert_eq!(state(&app), AppState::Minigame);

    tap(&mut app, KeyCode::Enter);
    run(&mut app, 1);
    assert_eq!(
        state(&app),
        AppState::Minigame,
        "ready is hidden until both planes are seen"
    );

    tap(&mut app, KeyCode::ShiftLeft);
    run(&mut app, 1);

    let level = app.world().resource::<Progress>().level;
    let crate::level::Mode::Planes(data) =
        &app.world().resource::<Campaign>().levels[level].data.mode
    else {
        panic!("expected the planes mode");
    };
    let data = data.clone();
    let pick_button = |app: &mut App, kind| {
        let mut query = app
            .world_mut()
            .query::<(Entity, &crate::planes::PickButton)>();
        query
            .iter(app.world())
            .find(|(_, button)| data.picks[button.0].kind == kind)
            .expect("each plane round offers a stake and a fact")
            .0
    };

    // A fact cannot satisfy the first prompt, which asks for a human stake.
    let wrong = pick_button(&mut app, crate::planes::PickKind::Fact);
    app.world_mut()
        .trigger(bevy_ui_widgets::Activate { entity: wrong });
    run(&mut app, 1);
    assert_eq!(state(&app), AppState::Minigame);

    let stake = pick_button(&mut app, crate::planes::PickKind::Stake);
    app.world_mut()
        .trigger(bevy_ui_widgets::Activate { entity: stake });
    run(&mut app, 1);
    let fact = pick_button(&mut app, crate::planes::PickKind::Fact);
    app.world_mut()
        .trigger(bevy_ui_widgets::Activate { entity: fact });
    run(&mut app, 1);
    tap(&mut app, KeyCode::Enter);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Card);
    assert!(!app.world().resource::<crate::minigame::RoundSummary>().0[0].is_empty());
}

#[test]
fn the_values_round_mixes_choices_and_finishes_when_its_timer_expires() {
    let mut app = game(level_index("c10-choose-the-qualities"));
    assert_eq!(state(&app), AppState::Minigame);
    let level = app.world().resource::<Progress>().level;
    let crate::level::Mode::Values(data) =
        &app.world().resource::<Campaign>().levels[level].data.mode
    else {
        panic!("expected the reusable values mode");
    };
    let data = data.clone();
    let options: Vec<(Entity, usize)> = app
        .world_mut()
        .query::<(Entity, &crate::values::OptionButton)>()
        .iter(app.world())
        .map(|(entity, option)| (entity, option.0))
        .collect();
    assert!((data.min_visible..=data.max_visible).contains(&options.len()));
    let desirable = options
        .iter()
        .find(|(_, index)| data.options[*index].desirable)
        .expect("the mixed list includes a virtue")
        .0;
    app.world_mut()
        .trigger(bevy_ui_widgets::Activate { entity: desirable });
    run(&mut app, 1);
    let after_pick: Vec<(Entity, usize)> = app
        .world_mut()
        .query::<(Entity, &crate::values::OptionButton)>()
        .iter(app.world())
        .map(|(entity, option)| (entity, option.0))
        .collect();
    assert_eq!(
        after_pick, options,
        "selection must update in place without rebuilding the list"
    );
    let red_flag = app
        .world_mut()
        .query::<(Entity, &crate::values::OptionButton)>()
        .iter(app.world())
        .find(|(_, option)| !data.options[option.0].desirable)
        .expect("the mixed list includes a red flag")
        .0;
    app.world_mut()
        .trigger(bevy_ui_widgets::Activate { entity: red_flag });
    run(&mut app, 1);
    run(&mut app, 1_300);
    assert_eq!(state(&app), AppState::Card);
    let summary = &app.world().resource::<crate::minigame::RoundSummary>().0;
    assert!(!summary[0].is_empty());
    assert!(summary[1].ends_with("1"));
}

#[test]
fn the_title_menu_only_shows_start_and_settings() {
    let mut app = game(level_index("c0-aim-for-the-good"));
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Title);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Title);
    let buttons = app
        .world_mut()
        .query_filtered::<Entity, With<bevy_ui_widgets::Button>>()
        .iter(app.world())
        .count();
    assert_eq!(buttons, 2, "a fresh title shows Start and Settings only");
}

#[test]
fn the_settings_screen_controls_music_and_effects_separately() {
    let mut app = game(level_index("01-two-ways-of-seeing"));
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Settings);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Settings);
    let settings = |app: &App| *app.world().resource::<crate::save::Settings>();
    let before = settings(&app);

    // Each button changes only its own saved preference.
    for expected in [!before.music_muted, before.music_muted] {
        let button = app
            .world_mut()
            .query_filtered::<Entity, With<crate::settings_menu::MusicButton>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .trigger(bevy_ui_widgets::Activate { entity: button });
        run(&mut app, 2);
        assert_eq!(settings(&app).music_muted, expected);
        assert_eq!(settings(&app).effects_muted, before.effects_muted);
    }
    for expected in [!before.effects_muted, before.effects_muted] {
        let button = app
            .world_mut()
            .query_filtered::<Entity, With<crate::settings_menu::EffectsButton>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .trigger(bevy_ui_widgets::Activate { entity: button });
        run(&mut app, 2);
        assert_eq!(settings(&app).effects_muted, expected);
        assert_eq!(settings(&app).music_muted, before.music_muted);
    }

    let language_before = *app.world().resource::<crate::i18n::Language>();
    let language_button = app
        .world_mut()
        .query_filtered::<Entity, With<crate::settings_menu::LanguageButton>>()
        .single(app.world())
        .unwrap();
    app.world_mut().trigger(bevy_ui_widgets::Activate {
        entity: language_button,
    });
    run(&mut app, 2);
    assert_eq!(
        *app.world().resource::<crate::i18n::Language>(),
        language_before.next()
    );

    tap(&mut app, KeyCode::Escape);
    run(&mut app, 2);
    assert_eq!(state(&app), AppState::Title);
}

#[test]
fn key_hints_hide_on_a_touch_screen() {
    let mut app = game(level_index("01-two-ways-of-seeing"));
    let hint = app
        .world_mut()
        .spawn((Text::new("[M] sound"), crate::ui_kit::KeyHint))
        .id();
    let display = |app: &App| app.world().get::<Node>(hint).unwrap().display;
    run(&mut app, 1);
    assert_eq!(display(&app), Display::Flex);
    app.insert_resource(crate::ui_kit::TouchFirst(true));
    run(&mut app, 1);
    assert_eq!(display(&app), Display::None);
    // A key press means a keyboard is there after all.
    tap(&mut app, KeyCode::ArrowLeft);
    run(&mut app, 1);
    assert_eq!(display(&app), Display::Flex);
}

/// For level design: reports whether one level is solvable in one lens, with
/// SHIFT, and with SHIFT and the Steelman, then replays the route in the app.
/// `LEVEL=05-what-fits cargo test --features dev check_one_level -- --ignored --nocapture`
#[test]
#[ignore]
fn check_one_level() {
    let id = std::env::var("LEVEL").expect("set LEVEL to a level id");
    let index = level_index(&id);
    for (name, shift, steel) in [
        ("one lens", false, false),
        ("shift", true, false),
        ("shift and steel", true, true),
    ] {
        let (_, problem, start) = landed_start(index);
        let found = solver::solve(&problem, start, solver::Options { shift, steel }).is_some();
        println!("{id}: {name}: {}", if found { "route" } else { "no route" });
    }
    let _ = assert_solvable(index);
    println!("{id}: replayed in the app");
}
