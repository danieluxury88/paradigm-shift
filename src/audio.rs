//! Sound: effects for what the player does, and music once a level unlocks
//! it (`Feature::Music` in `levels/worlds.ron`).
//!
//! Every sound comes from the `SoundBank`, which `build_bank` fills. Today it
//! synthesizes them (`synth.rs`); to use recorded files instead, load them
//! there with the `AssetServer` (and enable the matching Bevy audio format
//! feature): nothing else changes.
//!
//! The audio listens to messages the game already sends (jump, shift,
//! respawn, goal), so no gameplay module knows about sound. Each world's
//! music has two versions, one per lens, that play in sync; SHIFT crossfades
//! between them, so the same song is heard another way. M toggles both music
//! and effects; Settings can control them separately, and both choices persist.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::audio::{AudioSinkPlayback, PlaybackSettings, Volume};
use bevy::prelude::*;
use bevy_ui_widgets::Activate;

use crate::AppState;
use crate::campaign::{Current, Feature, unlocked};
use crate::gadgets::{ReinforceFailed, Reinforced};
use crate::lens::{ActiveLens, Lens, ShiftBlocked, Shifted};
use crate::player::{Jumped, Landed, LevelCompleted, Respawned};
use crate::save::Settings;
use crate::synth::{self, Effect};

/// Loudest music volume; effects play at full volume over it.
const MUSIC_VOLUME: f32 = 0.6;
/// How fast the music crossfades on SHIFT, in volume per second.
const CROSSFADE_SPEED: f32 = 4.0;

/// Every sound the game can play.
#[derive(Resource)]
pub struct SoundBank {
    effects: HashMap<Effect, Handle<AudioSource>>,
    /// Per world: the music for the first and the second lens.
    music: Vec<[Handle<AudioSource>; 2]>,
}

/// Button in the settings screen that confirms whether web audio is audible.
#[derive(Component)]
pub(crate) struct AudioTestButton;

impl SoundBank {
    fn test_sound(&self) -> Handle<AudioSource> {
        self.effects[&Effect::Jump].clone()
    }
}

/// The one place that decides where sounds come from.
fn build_bank(sources: &mut Assets<AudioSource>, worlds: usize) -> SoundBank {
    let mut add = |samples: Vec<f32>| {
        sources.add(AudioSource {
            bytes: Arc::from(synth::wav(&samples)),
        })
    };
    let effects = Effect::ALL
        .iter()
        .map(|&e| (e, add(synth::effect(e))))
        .collect();
    let music = (0..worlds)
        .map(|w| [add(synth::music(w, false)), add(synth::music(w, true))])
        .collect();
    SoundBank { effects, music }
}

/// A playing music loop: which world and which lens version it is.
#[derive(Component)]
struct MusicTrack {
    world: usize,
    lens: Lens,
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_bank)
            .add_systems(
                Update,
                play_effects
                    .run_if(in_state(AppState::Playing).or_else(in_state(AppState::Minigame))),
            )
            // Checked every frame, not only on entering a level: a game
            // continued straight into a challenge, or music switched on
            // mid-level, must find its tracks too.
            .add_systems(
                Update,
                start_world_music
                    .run_if(unlocked(Feature::Music))
                    .run_if(in_state(AppState::Playing).or_else(in_state(AppState::Minigame))),
            )
            .add_systems(Update, (toggle_mute, crossfade_music).chain())
            .add_observer(play_test_sound);
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, enable_web_audio_request);
    }
}

/// Applies the explicit browser audio gesture requested by the page-level button.
#[cfg(target_arch = "wasm32")]
fn enable_web_audio_request(mut settings: ResMut<Settings>) {
    let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
    else {
        return;
    };
    if root.get_attribute("data-audio-enabled").is_some() {
        settings.music_muted = false;
        settings.effects_muted = false;
        let _ = root.remove_attribute("data-audio-enabled");
    }
}

fn play_test_sound(
    activate: On<Activate>,
    buttons: Query<(), With<AudioTestButton>>,
    bank: Res<SoundBank>,
    mut settings: ResMut<Settings>,
    mut commands: Commands,
) {
    if buttons.get(activate.entity).is_err() {
        return;
    }
    settings.effects_muted = false;
    commands.spawn((AudioPlayer(bank.test_sound()), PlaybackSettings::DESPAWN));
}

fn setup_bank(
    mut commands: Commands,
    mut sources: ResMut<Assets<AudioSource>>,
    campaign: Res<crate::campaign::Campaign>,
) {
    commands.insert_resource(build_bank(&mut sources, campaign.worlds.len()));
}

/// The game messages that make a sound.
#[derive(bevy::ecs::system::SystemParam)]
struct SoundCues<'w, 's> {
    jumped: MessageReader<'w, 's, Jumped>,
    shifted: MessageReader<'w, 's, Shifted>,
    blocked: MessageReader<'w, 's, ShiftBlocked>,
    respawned: MessageReader<'w, 's, Respawned>,
    completed: MessageReader<'w, 's, LevelCompleted>,
    landed: MessageReader<'w, 's, Landed>,
    stars: MessageReader<'w, 's, crate::effects::StarCollected>,
    reinforced: MessageReader<'w, 's, Reinforced>,
    reinforce_failed: MessageReader<'w, 's, ReinforceFailed>,
    feedback: MessageReader<'w, 's, crate::minigame::Feedback>,
}

impl SoundCues<'_, '_> {
    /// The effects due this frame.
    fn effects(&mut self) -> Vec<Effect> {
        use crate::minigame::Feedback;
        let (mut right, mut wrong) = (0, 0);
        for feedback in self.feedback.read() {
            match feedback {
                Feedback::Right => right += 1,
                Feedback::Wrong => wrong += 1,
            }
        }
        [
            (Effect::Jump, self.jumped.read().count()),
            (Effect::Shift, self.shifted.read().count()),
            (
                Effect::Blocked,
                self.blocked.read().count() + self.reinforce_failed.read().count(),
            ),
            (Effect::Reinforce, self.reinforced.read().count() + right),
            (Effect::Blocked, wrong),
            (Effect::Fall, self.respawned.read().count()),
            (Effect::Goal, self.completed.read().count()),
            (Effect::Land, self.landed.read().count()),
            (Effect::Star, self.stars.read().count()),
        ]
        .into_iter()
        .filter(|&(_, count)| count > 0)
        .map(|(effect, _)| effect)
        .collect()
    }
}

fn play_effects(
    mut commands: Commands,
    bank: Res<SoundBank>,
    settings: Res<Settings>,
    mut cues: SoundCues,
) {
    let effects = cues.effects();
    if settings.effects_muted {
        return;
    }
    for effect in effects {
        commands.spawn((
            AudioPlayer(bank.effects[&effect].clone()),
            PlaybackSettings::DESPAWN,
        ));
    }
}

/// Starts both versions of the current world's music, unless they are
/// already playing: music carries on across the levels of a world.
fn start_world_music(
    mut commands: Commands,
    bank: Res<SoundBank>,
    current: Current,
    tracks: Query<(Entity, &MusicTrack)>,
) {
    let world = current.level().world;
    if tracks.iter().any(|(_, track)| track.world == world) {
        return;
    }
    for (entity, _) in &tracks {
        commands.entity(entity).despawn();
    }
    for (index, lens) in [Lens::First, Lens::Second].into_iter().enumerate() {
        commands.spawn((
            AudioPlayer(bank.music[world][index].clone()),
            // Start silent; `crossfade_music` brings the active lens in.
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
            MusicTrack { world, lens },
        ));
    }
}

fn toggle_mute(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    mut settings: ResMut<Settings>,
) {
    // While typing an answer, M is just a letter.
    if *state.get() != AppState::Prompt && keys.just_pressed(KeyCode::KeyM) {
        let mute_all = !(settings.music_muted && settings.effects_muted);
        settings.music_muted = mute_all;
        settings.effects_muted = mute_all;
    }
}

/// Fades by real time: the pause menu stops virtual time, and music switched
/// on from that menu must still come in.
fn crossfade_music(
    time: Res<Time<Real>>,
    lens: Res<ActiveLens>,
    settings: Res<Settings>,
    mut tracks: Query<(&MusicTrack, &mut AudioSink)>,
) {
    let step = CROSSFADE_SPEED * time.delta_secs();
    for (track, mut sink) in &mut tracks {
        if settings.music_muted {
            sink.set_volume(Volume::Linear(0.0));
            continue;
        }
        let target = if track.lens != lens.0 {
            0.0
        } else {
            MUSIC_VOLUME
        };
        let now = sink.volume().to_linear();
        let next = now + (target - now).clamp(-step, step);
        sink.set_volume(Volume::Linear(next));
    }
}
