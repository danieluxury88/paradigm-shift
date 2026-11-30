//! A tiny pixel painter: the game's art, generated as RGBA pixels at startup
//! instead of loaded from files, the way `synth.rs` generates its sounds.
//!
//! Everything here is pure (no Bevy types), so it is easy to test and to
//! tweak. Pictures are mostly greyscale: the game tints them with the sprite
//! colour (each lens has its own), so one texture serves every colour.
//! Small pictures are scaled up with nearest-neighbour sampling, which gives
//! the game a consistent chunky pixel look.
//!
//! Only `art::build_bank` calls this module; replacing a picture with a file
//! (see `assets/README.md`) only changes that function.

/// A picture: `width` × `height` pixels, row by row from the top, RGBA8.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    fn new(width: u32, height: u32) -> Self {
        Picture {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
        }
    }

    fn set(&mut self, x: u32, y: u32, grey: f32, alpha: f32) {
        if x >= self.width || y >= self.height {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        let g = (grey.clamp(0.0, 1.0) * 255.0) as u8;
        self.rgba[i..i + 4].copy_from_slice(&[g, g, g, (alpha.clamp(0.0, 1.0) * 255.0) as u8]);
    }

    /// The alpha of one pixel, 0..255.
    #[cfg(test)]
    pub fn alpha(&self, x: u32, y: u32) -> u8 {
        self.rgba[((y * self.width + x) * 4 + 3) as usize]
    }

    /// Reads a picture drawn as text: one string per row, one character per
    /// pixel, each character looked up in `palette` as `(grey, alpha)`.
    /// Characters missing from the palette are transparent.
    fn from_text(rows: &[&str], palette: &[(char, f32, f32)]) -> Self {
        let width = rows[0].chars().count() as u32;
        let mut picture = Picture::new(width, rows.len() as u32);
        for (y, row) in rows.iter().enumerate() {
            assert_eq!(
                row.chars().count() as u32,
                width,
                "row {y} has another width"
            );
            for (x, c) in row.chars().enumerate() {
                if let Some(&(_, grey, alpha)) = palette.iter().find(|p| p.0 == c) {
                    picture.set(x as u32, y as u32, grey, alpha);
                }
            }
        }
        picture
    }
}

/// A repeatable pseudo-random value in 0..1 for a pixel, so textures have a
/// little grain but are the same on every run.
fn grain(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393)
        ^ y.wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65_535.0
}

/// Side of a tile texture, in texture pixels (drawn at `TILE` world units).
pub const TILE_PIXELS: u32 = 16;

/// Brightness of a bevelled block's edge pixel, or `None` inside it.
fn bevel(x: u32, y: u32) -> Option<f32> {
    let last = TILE_PIXELS - 1;
    if y == 0 {
        Some(1.0)
    } else if y == last {
        Some(0.45)
    } else if x == 0 {
        Some(0.9)
    } else if x == last {
        Some(0.6)
    } else {
        None
    }
}

/// The kinds of tile picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileLook {
    /// Shared ground: stone bricks.
    Stone,
    /// Ground of the first lens: diagonal stripes.
    FirstLens,
    /// Ground of the second lens: a grid of dots. Stripes and dots tell the
    /// lenses apart without relying on colour alone.
    SecondLens,
    /// A straw man: loose, uneven straw.
    Straw,
    /// Ground reinforced by the Steelman: riveted plate.
    Steel,
}

impl TileLook {
    pub const ALL: [TileLook; 5] = [
        TileLook::Stone,
        TileLook::FirstLens,
        TileLook::SecondLens,
        TileLook::Straw,
        TileLook::Steel,
    ];
}

/// A 16 × 16 tile picture.
pub fn tile(look: TileLook) -> Picture {
    let mut p = Picture::new(TILE_PIXELS, TILE_PIXELS);
    for y in 0..TILE_PIXELS {
        for x in 0..TILE_PIXELS {
            let noise = grain(x, y, look as u32) * 0.08 - 0.04;
            let (grey, alpha) = match look {
                TileLook::Stone => {
                    // Mortar every 5 rows; joints shift by half a brick
                    // from one course to the next.
                    let course = y / 5;
                    let joint = (x + course * 4) % 8 == 0;
                    let mortar = y % 5 == 4 || (joint && y % 5 != 4);
                    let grey = bevel(x, y).unwrap_or(if mortar { 0.6 } else { 0.82 });
                    (grey + noise, 1.0)
                }
                TileLook::FirstLens => {
                    let stripe = (x + y) % 6 < 2;
                    let grey = bevel(x, y).unwrap_or(if stripe { 0.95 } else { 0.78 });
                    (grey + noise, 1.0)
                }
                TileLook::SecondLens => {
                    let dot = x % 4 == 2 && y % 4 == 2;
                    let grey = bevel(x, y).unwrap_or(if dot { 1.0 } else { 0.78 });
                    (grey + noise, 1.0)
                }
                TileLook::Straw => {
                    // Strands run across; a ragged top shows it is loose.
                    let strand = grain(0, y, 7) * 0.3 + grain(x / 3, y, 9) * 0.15;
                    let ragged = y == 0 && grain(x, 0, 11) < 0.5;
                    (0.65 + strand + noise, if ragged { 0.0 } else { 1.0 })
                }
                TileLook::Steel => {
                    let corner = |c: u32| c == 3 || c == TILE_PIXELS - 4;
                    let rivet = corner(x) && corner(y);
                    let sheen = y == 6 || y == 7;
                    let grey = bevel(x, y).unwrap_or(if rivet {
                        1.0
                    } else if sheen {
                        0.95
                    } else {
                        0.8
                    });
                    (grey + noise * 0.5, 1.0)
                }
            };
            p.set(x, y, grey, alpha);
        }
    }
    p
}

/// A round glow, brightest at the centre: the goal and soft particles.
/// `ring` hollows it out into a halo.
pub fn glow(size: u32, ring: bool) -> Picture {
    let mut p = Picture::new(size, size);
    let center = (size as f32 - 1.0) / 2.0;
    for y in 0..size {
        for x in 0..size {
            let d =
                ((x as f32 - center).powi(2) + (y as f32 - center).powi(2)).sqrt() / (center + 0.5);
            let alpha = if ring {
                (1.0 - (d - 0.75).abs() / 0.2).max(0.0)
            } else {
                (1.0 - d).max(0.0).powf(1.5)
            };
            p.set(x, y, 1.0, alpha);
        }
    }
    p
}

/// A five-pointed star filling a `size` square.
pub fn star(size: u32) -> Picture {
    let mut p = Picture::new(size, size);
    let center = size as f32 / 2.0;
    let outer = center - 0.5;
    let inner = outer * 0.45;
    // The ten corners, starting from the top point.
    let corners: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let radius = if i % 2 == 0 { outer } else { inner };
            let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            (center + radius * angle.cos(), center + radius * angle.sin())
        })
        .collect();
    for y in 0..size {
        for x in 0..size {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            if inside(&corners, px, py) {
                let d = ((px - center).powi(2) + (py - center).powi(2)).sqrt() / outer;
                p.set(x, y, 1.0 - d * 0.35, 1.0);
            }
        }
    }
    p
}

/// Even-odd point-in-polygon test.
fn inside(polygon: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut result = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let (xi, yi) = polygon[i];
        let (xj, yj) = polygon[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            result = !result;
        }
        j = i;
    }
    result
}

/// A four-pointed spark: a plus sign with a bright centre.
pub fn spark() -> Picture {
    Picture::from_text(
        &[
            "...o...", //
            "...o...", //
            "..oho..", //
            "oohhhoo", //
            "..oho..", //
            "...o...", //
            "...o...",
        ],
        &[('o', 1.0, 0.55), ('h', 1.0, 1.0)],
    )
}

/// The poses of the player character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pose {
    Stand,
    RunA,
    RunB,
    Jump,
    Fall,
}

impl Pose {
    pub const ALL: [Pose; 5] = [Pose::Stand, Pose::RunA, Pose::RunB, Pose::Jump, Pose::Fall];
}

/// Width and height of a player picture, in texture pixels; drawn at twice
/// that size, which matches the player's collision box.
#[cfg(test)]
pub const PLAYER_PIXELS: (u32, u32) = (11, 14);

/// The player, facing right: a rounded traveller with two eyes. The game
/// mirrors it to face left.
pub fn player(pose: Pose) -> Picture {
    // The head and body are shared; eyes look up when jumping and down
    // when falling.
    let eyes = match pose {
        Pose::Jump => [".obbbbebeo.", ".obbbbbbbo."],
        Pose::Fall => [".obbbbbbbo.", ".obbbbebeo."],
        _ => [".obbbbebeo.", ".obbbbebeo."],
    };
    let legs = match pose {
        Pose::Stand => ["...o...o...", "...o...o...", "..oo...oo.."],
        Pose::RunA => ["...o...o...", "..o.....o..", ".oo.....oo."],
        Pose::RunB => ["....o.o....", "....o.o....", "...oo.oo..."],
        Pose::Jump => ["..o.....o..", ".o.......o.", "..........."],
        Pose::Fall => ["...o...o...", "...o...o...", "...o...o..."],
    };
    let rows = [
        "...ooooo...",
        "..obbbbbo..",
        ".obhhbbbbo.",
        ".obhbbbbbo.",
        eyes[0],
        eyes[1],
        ".obbbbbbbo.",
        ".osbbbbbso.",
        ".osbbbbbso.",
        ".ossbbbsso.",
        "..ossssso..",
        legs[0],
        legs[1],
        legs[2],
    ];
    Picture::from_text(
        &rows,
        &[
            ('o', 0.22, 1.0),
            ('b', 0.95, 1.0),
            ('h', 1.0, 1.0),
            ('s', 0.72, 1.0),
            ('e', 0.05, 1.0),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_player_pose_has_the_player_size() {
        for pose in Pose::ALL {
            let p = player(pose);
            assert_eq!((p.width, p.height), PLAYER_PIXELS, "{pose:?}");
            assert_eq!(p.rgba.len(), (p.width * p.height * 4) as usize);
        }
    }

    #[test]
    fn solid_tiles_cover_their_whole_cell() {
        for look in TileLook::ALL {
            let p = tile(look);
            assert_eq!((p.width, p.height), (TILE_PIXELS, TILE_PIXELS));
            // Straw's top edge is ragged on purpose; everything below is solid.
            for y in 1..TILE_PIXELS {
                for x in 0..TILE_PIXELS {
                    assert_eq!(p.alpha(x, y), 255, "{look:?} at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn lens_tiles_differ_in_pattern_not_only_in_colour() {
        assert_ne!(tile(TileLook::FirstLens), tile(TileLook::SecondLens));
    }

    #[test]
    fn glows_fade_out_at_the_edge_and_stars_have_a_filled_centre() {
        let g = glow(16, false);
        assert_eq!(g.alpha(0, 0), 0);
        assert!(g.alpha(8, 8) > 200);
        let r = glow(16, true);
        assert!(r.alpha(8, 8) < r.alpha(8, 2));
        let s = star(16);
        assert_eq!(s.alpha(8, 8), 255);
        assert_eq!(s.alpha(0, 15), 0);
    }

    #[test]
    fn the_same_picture_is_drawn_on_every_run() {
        assert_eq!(tile(TileLook::Straw), tile(TileLook::Straw));
        assert_eq!(spark().width, 7);
    }
}
