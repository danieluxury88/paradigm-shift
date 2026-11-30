//! Art: the pictures the game draws with, and how the player and the goal
//! move. Every picture is reached through the `ArtBank`, which `build_bank`
//! fills at startup, the same way `audio::SoundBank` holds every sound.
//!
//! Today the pictures come from `draw.rs` (painted in code) and, for the
//! particle effects, from the third-party pack embedded by `external`. To
//! replace one with a file, decode it in `build_bank` (see
//! `assets/README.md`); nothing else changes.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::AppState;
use crate::draw::{self, Picture, Pose, TileLook};
use crate::player::{Jumped, Landed, Player};

/// Every picture the game draws with. `Default` gives empty handles, which
/// is enough for tests that never render.
#[derive(Resource, Default)]
pub struct ArtBank {
    pub tiles: HashMap<TileLook, Handle<Image>>,
    pub player: HashMap<Pose, Handle<Image>>,
    pub goal: Handle<Image>,
    pub star: Handle<Image>,
    /// Particle pictures, by kind.
    pub particles: HashMap<ParticleLook, Handle<Image>>,
}

impl ArtBank {
    pub fn tile(&self, look: TileLook) -> Handle<Image> {
        self.tiles.get(&look).cloned().unwrap_or_default()
    }

    pub fn particle(&self, look: ParticleLook) -> Handle<Image> {
        self.particles.get(&look).cloned().unwrap_or_default()
    }
}

/// The kinds of particle picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParticleLook {
    /// A soft puff: dust from jumps and landings.
    Puff,
    /// A hollow ring: the SHIFT wave.
    Ring,
    /// A four-pointed spark: stars, the goal and the Steelman.
    Spark,
}

/// Turns a painted picture into a pixel-art texture.
fn image(picture: &Picture) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: picture.width,
            height: picture.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        picture.rgba.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// Paints every picture and stores it in the asset collection.
pub fn build_bank(images: &mut Assets<Image>) -> ArtBank {
    let mut add = |picture: Picture| images.add(image(&picture));
    let tiles = TileLook::ALL
        .into_iter()
        .map(|look| (look, add(draw::tile(look))))
        .collect();
    let player = Pose::ALL
        .into_iter()
        .map(|pose| (pose, add(draw::player(pose))))
        .collect();
    let goal = add(draw::glow(16, false));
    let star = add(draw::star(16));
    let mut particles: HashMap<ParticleLook, Handle<Image>> = HashMap::from([
        (ParticleLook::Puff, add(draw::glow(8, false))),
        (ParticleLook::Ring, add(draw::glow(32, true))),
        (ParticleLook::Spark, add(draw::spark())),
    ]);
    // Pictures from the third-party pack replace the painted ones.
    for (look, image) in crate::external::particles() {
        particles.insert(look, images.add(image));
    }
    ArtBank {
        tiles,
        player,
        goal,
        star,
        particles,
    }
}

fn setup_bank(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(build_bank(&mut images));
}

/// How the player's picture moves: which way it faces, the run cycle, and a
/// squash on landing and stretch on jumping that settle back over time.
#[derive(Component, Default)]
pub struct PlayerLook {
    facing_left: bool,
    run_clock: f32,
    /// Extra vertical scale: positive stretches, negative squashes.
    squash: f32,
}

/// The goal's slow pulse.
#[derive(Component)]
pub struct GoalPulse;

pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, setup_bank).add_systems(
            Update,
            (animate_player, pulse_goal)
                .after(crate::player::move_player)
                .run_if(in_state(AppState::Playing)),
        );
    }
}

/// Seconds per frame of the run cycle.
const RUN_FRAME: f32 = 0.12;

fn animate_player(
    time: Res<Time>,
    bank: Res<ArtBank>,
    mut jumped: MessageReader<Jumped>,
    mut landed: MessageReader<Landed>,
    mut players: Query<(&Player, &mut PlayerLook, &mut Sprite, &mut Transform)>,
) {
    let jumps = jumped.read().count() > 0;
    let landings = landed.read().count() > 0;
    let Ok((player, mut look, mut sprite, mut transform)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    if player.velocity.x < 0.0 {
        look.facing_left = true;
    } else if player.velocity.x > 0.0 {
        look.facing_left = false;
    }
    let pose = if !player.on_ground {
        if player.velocity.y > 0.0 {
            Pose::Jump
        } else {
            Pose::Fall
        }
    } else if player.velocity.x != 0.0 {
        look.run_clock += dt;
        if ((look.run_clock / RUN_FRAME) as u32).is_multiple_of(2) {
            Pose::RunA
        } else {
            Pose::RunB
        }
    } else {
        look.run_clock = 0.0;
        Pose::Stand
    };
    if jumps {
        look.squash = 0.25;
    }
    if landings {
        look.squash = -0.3;
    }
    // Settle back to the normal shape.
    look.squash *= (-12.0 * dt).exp();
    sprite.image = bank.player.get(&pose).cloned().unwrap_or_default();
    sprite.flip_x = look.facing_left;
    transform.scale = Vec3::new(1.0 - look.squash * 0.5, 1.0 + look.squash, 1.0);
}

fn pulse_goal(time: Res<Time>, mut goals: Query<&mut Transform, With<GoalPulse>>) {
    let t = time.elapsed_secs();
    for mut transform in &mut goals {
        transform.scale = Vec3::splat(1.0 + 0.12 * (t * 3.0).sin());
    }
}
