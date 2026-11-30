//! Third-party pictures: the one place where files from `assets/third-party/`
//! enter the game. Like the fonts (`i18n.rs`), they are embedded in the
//! binary with `include_bytes!`, so the web build needs no extra files and
//! works the same from itch.io, our server or a native build.
//!
//! To add a picture: copy the file into its pack's folder (with the pack's
//! license next to it), list it in `assets/CREDITS.md`, and add a line to the
//! table below. `art::build_bank` uses it in place of the painted one.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;

use crate::art::ParticleLook;

/// Particle pictures from a third-party pack: which painted picture each
/// replaces, and the PNG file's bytes.
const PARTICLES: &[(ParticleLook, &[u8])] = &[
    // Kenney's Particle Pack (CC0), shrunk to 64 × 64.
    (
        ParticleLook::Puff,
        include_bytes!("../assets/third-party/kenney-particle-pack/smoke_04.png"),
    ),
    (
        ParticleLook::Ring,
        include_bytes!("../assets/third-party/kenney-particle-pack/circle_02.png"),
    ),
    (
        ParticleLook::Spark,
        include_bytes!("../assets/third-party/kenney-particle-pack/star_06.png"),
    ),
];

/// Decodes a PNG embedded in the binary. A file that does not decode is a
/// bug in the table above, caught by the test below.
fn decode(bytes: &[u8]) -> Image {
    Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("an embedded third-party picture is a valid PNG")
}

/// The third-party particle pictures, decoded.
pub fn particles() -> Vec<(ParticleLook, Image)> {
    PARTICLES
        .iter()
        .map(|&(look, bytes)| (look, decode(bytes)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_picture_decodes() {
        let decoded = particles();
        assert_eq!(decoded.len(), PARTICLES.len());
        for (look, image) in decoded {
            assert!(image.width() > 0, "{look:?}");
        }
    }
}
