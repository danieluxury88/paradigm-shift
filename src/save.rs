//! Saving: the player's `Progress` and language survive closing the game.
//!
//! The save is a small RON text in a `Store`: the browser's `localStorage` on
//! the web build, a file in the platform's data folder natively, memory in
//! tests. It is loaded while the app is built, so the first frame already
//! has it, and written whenever the progress or the language changes. A save
//! that cannot be read (old version, broken text, a level that no longer
//! exists) is ignored rather than stopping the game.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::campaign::{Campaign, Progress};
use crate::i18n::Language;

/// Bump when the format changes in a way old saves cannot be read.
const VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct SaveFile {
    version: u32,
    progress: Progress,
    language: Language,
    #[serde(default)]
    settings: Settings,
}

/// Player preferences, saved with the progress.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Music off: the settings screen's music button.
    #[serde(default)]
    pub music_muted: bool,
    /// Sound effects off: the settings screen's effects button.
    #[serde(default)]
    pub effects_muted: bool,
    /// Development mode: level skipping and a route map with every level
    /// open (see `dev.rs`). F2 or `?dev=1` turns it on.
    #[serde(default)]
    pub dev: bool,
}

/// Where the save text lives.
pub trait Store: Send + Sync + 'static {
    fn load(&self) -> Option<String>;
    fn save(&self, text: &str);
}

/// The store in use, as a resource.
#[derive(Resource)]
pub struct SaveStore(pub Box<dyn Store>);

/// A store kept in memory: for tests, and when no other store is available.
#[derive(Default)]
pub struct MemoryStore(std::sync::Mutex<Option<String>>);

impl Store for MemoryStore {
    fn load(&self) -> Option<String> {
        self.0.lock().ok()?.clone()
    }
    fn save(&self, text: &str) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = Some(text.to_string());
        }
    }
}

/// Lets several apps share one store, e.g. two sessions in a test.
impl<T: Store> Store for std::sync::Arc<T> {
    fn load(&self) -> Option<String> {
        (**self).load()
    }
    fn save(&self, text: &str) {
        (**self).save(text);
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    //! The browser's `localStorage`, under one key.
    const KEY: &str = "paradigm-shift-save";

    pub struct BrowserStore;

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    impl super::Store for BrowserStore {
        fn load(&self) -> Option<String> {
            storage()?.get_item(KEY).ok()?
        }
        fn save(&self, text: &str) {
            // Private windows may refuse storage; the game still plays.
            if let Some(storage) = storage() {
                let _ = storage.set_item(KEY, text);
            }
        }
    }

    /// `localStorage` when the browser allows it; otherwise (some private
    /// windows) memory, so the game plays without saving.
    pub fn default_store() -> Box<dyn super::Store> {
        if storage().is_some() {
            Box::new(BrowserStore)
        } else {
            Box::new(super::MemoryStore::default())
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    //! A file in the platform's per-user data folder.
    use std::path::PathBuf;

    pub struct FileStore(pub PathBuf);

    impl super::Store for FileStore {
        fn load(&self) -> Option<String> {
            std::fs::read_to_string(&self.0).ok()
        }
        fn save(&self, text: &str) {
            if let Some(dir) = self.0.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(error) = std::fs::write(&self.0, text) {
                bevy::log::warn!("could not save to {}: {error}", self.0.display());
            }
        }
    }

    /// `%APPDATA%` on Windows, `~/Library/Application Support` on macOS,
    /// `$XDG_DATA_HOME` or `~/.local/share` elsewhere.
    fn data_dir() -> Option<PathBuf> {
        let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
        if cfg!(windows) {
            env("APPDATA")
        } else if cfg!(target_os = "macos") {
            env("HOME").map(|home| home.join("Library/Application Support"))
        } else {
            env("XDG_DATA_HOME").or_else(|| env("HOME").map(|home| home.join(".local/share")))
        }
    }

    pub fn default_store() -> Box<dyn super::Store> {
        match data_dir() {
            Some(dir) => Box::new(FileStore(dir.join("paradigm-shift").join("save.ron"))),
            None => Box::new(super::MemoryStore::default()),
        }
    }
}

/// Reads a save; `None` if it is missing, from another version or invalid
/// for this campaign.
fn parse(text: &str, campaign: &Campaign) -> Option<(Progress, Language, Settings)> {
    let file: SaveFile = ron::from_str(text).ok()?;
    if file.version != VERSION {
        return None;
    }
    let mut progress = file.progress;
    // Old saves only stored an index. Keep its original meaning on the first
    // load, then persist the stable level id on the next write.
    if let Some(id) = progress.location_id.clone() {
        progress.level = campaign.levels.iter().position(|level| level.id == id)?;
    }
    progress.location_id = Some(campaign.levels.get(progress.level)?.id.clone());
    // Legacy collectible keys used an array position. Translate the existing
    // two campaign stars so current players retain their collection state.
    for (old, new) in [
        (
            "06-the-unfitting-star:0",
            "06-the-unfitting-star:unfitting-star",
        ),
        ("08-the-shift:0", "08-the-shift:shared-crossing-star"),
    ] {
        if progress.collectibles.remove(old) {
            progress.collectibles.insert(new.into());
        }
    }
    Some((progress, file.language, file.settings))
}

fn serialize(
    progress: &Progress,
    language: Language,
    settings: Settings,
    campaign: &Campaign,
) -> String {
    let mut progress = progress.clone();
    progress.location_id = campaign
        .levels
        .get(progress.level)
        .map(|level| level.id.clone());
    let file = SaveFile {
        version: VERSION,
        progress,
        language,
        settings,
    };
    ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
        .expect("plain data always serializes")
}

/// Whether a saved game was found at startup, for the title screen.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SaveFound(pub bool);

/// Loads the save from the store. Add after `CampaignPlugin` and
/// `I18nPlugin`; insert a `SaveStore` first to use another store.
pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<SaveStore>() {
            app.insert_resource(SaveStore(platform::default_store()));
        }
        let world = app.world();
        let loaded = world
            .resource::<SaveStore>()
            .0
            .load()
            .and_then(|text| parse(&text, world.resource::<Campaign>()));
        app.insert_resource(SaveFound(loaded.is_some()));
        match loaded {
            Some((progress, language, settings)) => {
                app.insert_resource(progress)
                    .insert_resource(language)
                    .insert_resource(settings);
            }
            None => {
                app.init_resource::<Settings>();
            }
        }
        app.add_systems(Last, write_on_change);
    }
}

fn write_on_change(
    store: Res<SaveStore>,
    progress: Res<Progress>,
    campaign: Res<Campaign>,
    language: Res<Language>,
    settings: Res<Settings>,
) {
    let changed = progress.is_changed() || language.is_changed() || settings.is_changed();
    let first_frame = progress.is_added() && language.is_added() && settings.is_added();
    if changed && !first_frame {
        store
            .0
            .save(&serialize(&progress, *language, *settings, &campaign));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_round_trips() {
        let campaign = Campaign::load();
        let progress = Progress {
            level: 4,
            ..default()
        };
        let settings = Settings {
            music_muted: true,
            effects_muted: false,
            dev: true,
        };
        let text = serialize(&progress, Language::Es, settings, &campaign);
        let mut expected = progress.clone();
        expected.location_id = Some(campaign.levels[progress.level].id.clone());
        assert_eq!(
            parse(&text, &campaign),
            Some((expected, Language::Es, settings))
        );
    }

    #[test]
    fn rewards_remain_idempotent_after_reload() {
        let campaign = Campaign::load();
        let mut progress = Progress::default();
        assert!(progress.grant_once("encounter:one", "resource:insight", 2));
        assert!(progress.unlock_once("capability:retry", "resource:insight", 1));
        let text = serialize(&progress, Language::En, Settings::default(), &campaign);
        let (mut loaded, _, _) = parse(&text, &campaign).unwrap();
        assert!(!loaded.grant_once("encounter:one", "resource:insight", 2));
        assert!(!loaded.unlock_once("capability:retry", "resource:insight", 1));
        assert_eq!(loaded.resources.get("resource:insight"), Some(&1));
    }

    #[test]
    fn old_index_only_saves_keep_their_location_and_star() {
        let campaign = Campaign::load();
        let mut progress = Progress {
            level: 7,
            ..default()
        };
        progress
            .collectibles
            .insert("06-the-unfitting-star:0".into());
        let text = serialize(&progress, Language::En, Settings::default(), &campaign)
            .replace("location_id: Some(\"06-the-unfitting-star\"),", "");
        let (loaded, _, _) = parse(&text, &campaign).unwrap();
        assert_eq!(loaded.level, 7);
        assert_eq!(loaded.location_id.as_deref(), Some("06-the-unfitting-star"));
        assert!(
            loaded
                .collectibles
                .contains("06-the-unfitting-star:unfitting-star")
        );
    }

    #[test]
    fn stable_location_survives_reordering_and_removing_other_levels() {
        let mut campaign = Campaign::load();
        let progress = Progress {
            level: campaign.levels.len() - 1,
            ..default()
        };
        let id = campaign.levels[progress.level].id.clone();
        let text = serialize(&progress, Language::En, Settings::default(), &campaign);

        campaign.levels.swap(0, progress.level);
        campaign.levels.truncate(1);

        let (loaded, _, _) = parse(&text, &campaign).unwrap();
        assert_eq!(loaded.level, 0);
        assert_eq!(loaded.location_id, Some(id));
    }

    #[test]
    fn ignores_broken_old_or_out_of_range_saves() {
        let campaign = Campaign::load();
        assert_eq!(parse("not ron", &campaign), None);
        let old = serialize(
            &Progress::default(),
            Language::En,
            Settings::default(),
            &campaign,
        )
        .replace("version: 1", "version: 0");
        assert_eq!(parse(&old, &campaign), None);
        let beyond = Progress {
            level: campaign.levels.len(),
            ..default()
        };
        assert_eq!(
            parse(
                &serialize(&beyond, Language::En, Settings::default(), &campaign),
                &campaign
            ),
            None
        );
    }
}
