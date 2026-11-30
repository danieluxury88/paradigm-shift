//! Paradigm Shift: a puzzle platformer about seeing the same world through
//! different paradigms. Entry point: builds the Bevy app and wires the plugins.

mod aim;
mod art;
mod audio;
#[cfg(feature = "brp")]
mod brp;
mod camera;
mod campaign;
mod card;
mod controls;
mod dev;
mod draw;
mod effects;
mod external;
mod gadgets;
mod hazards;
mod hud;
mod i18n;
mod intro;
mod journal;
mod lens;
mod level;
mod lives;
mod minigame;
mod particles;
mod pause;
mod planes;
mod player;
mod prompt;
mod route;
mod save;
mod scroll;
mod settings_menu;
#[cfg(test)]
mod sim_tests;
#[cfg(test)]
mod solver;
mod sort;
mod straw;
mod synth;
mod timer;
mod title;
mod ui_kit;
mod values;
mod vote;
mod words;

use bevy::prelude::*;

/// Size of one map cell in world units (pixels at 1:1 zoom).
pub const TILE: f32 = 32.0;

/// The screens of the game: the title, then the loop of playing a level and
/// reading the concept card that names what the level taught. `GameOver`
/// opens when the player runs out of lives, once lives are unlocked.
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Title,
    Playing,
    Card,
    GameOver,
    /// A question before a level (the player's name, their city).
    Prompt,
    /// The concepts collected so far, opened from the card or the title.
    Journal,
    /// A level played in another mode than platforming: aiming, sorting,
    /// voting, word search or a timed values draft (`mode:` in the level file).
    Minigame,
    /// The presentation before the first level, or replayed from the title.
    Intro,
    /// The route map: every level, the ones solved and the one ahead.
    Route,
    /// Sound and language, opened from the title.
    Settings,
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Paradigm Shift".into(),
            // On the web, render into the <canvas id="bevy"> from index.html
            // and follow the browser window size.
            canvas: Some("#bevy".into()),
            fit_canvas_to_parent: true,
            ..default()
        }),
        ..default()
    }))
    .init_state::<AppState>()
    .add_systems(Startup, hide_loading_overlay)
    // The core loop: content, saving, screens, the level and its mechanics.
    .add_plugins((
        // First: it replaces the default font that the other plugins' texts use.
        i18n::I18nPlugin,
        ui_kit::UiKitPlugin,
        // Scrolls the screens that mark a container with `ScrollArea`.
        scroll::ScrollPlugin,
        camera::CameraPlugin,
        campaign::CampaignPlugin,
        // After the campaign and the language: the save restores both.
        save::SavePlugin,
        title::TitlePlugin,
        intro::IntroPlugin,
        route::RoutePlugin,
        settings_menu::SettingsMenuPlugin,
        pause::PausePlugin,
        level::LevelPlugin,
        // Level effects, including collectible evidence fragments.
        effects::EffectsPlugin,
        controls::ControlsPlugin,
        lens::LensPlugin,
    ))
    // The platform mode: the player, its mechanics and its screens.
    .add_plugins((
        player::PlayerPlugin,
        // Pictures (painted in code and from third-party packs) and how the
        // player and the goal move.
        art::ArtPlugin,
        particles::ParticlesPlugin,
        straw::StrawPlugin,
        // Time-based rules: a rising tide, a countdown.
        hazards::HazardsPlugin,
        hud::HudPlugin,
        card::CardPlugin,
        prompt::PromptPlugin,
    ))
    // The minigame modes: levels played another way than platforming.
    .add_plugins((
        minigame::MinigamePlugin,
        aim::AimPlugin,
        planes::PlanesPlugin,
        sort::SortPlugin,
        values::ValuesPlugin,
        vote::VotePlugin,
        words::WordsPlugin,
    ))
    // Features the campaign unlocks level by level (`unlocks:` in
    // levels/worlds.ron); each fills its own HUD or card slot.
    .add_plugins((
        audio::AudioPlugin,
        journal::JournalPlugin,
        lives::LivesPlugin,
        timer::TimerPlugin,
        gadgets::GadgetsPlugin,
        // Testing shortcuts, off unless F2 or `?dev=1` turns them on.
        dev::DevPlugin,
    ));

    #[cfg(feature = "brp")]
    app.add_plugins(brp::BrpPlugin);

    app.run();
}

/// Hides the static web loading screen once the Bevy app has initialized.
#[cfg(target_arch = "wasm32")]
fn hide_loading_overlay() {
    if let Some(overlay) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("loading"))
    {
        let _ = overlay.set_attribute("hidden", "");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn hide_loading_overlay() {}
