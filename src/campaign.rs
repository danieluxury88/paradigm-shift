//! The campaign: worlds and levels in play order, read from
//! `levels/worlds.ron`, and the player's progress through them.
//!
//! This is the layer the incremental features hang from. The content
//! (`Campaign`) never changes while playing; the player's state (`Progress`)
//! does, and is what gets saved. A level can unlock a `Feature`; a feature
//! plugin gates its systems with `run_if(unlocked(Feature::X))`, so the game
//! grows as the player advances without the plugins knowing about levels.
//!
//! Integrator example after an encounter reports stable IDs:
//! `progress.grant_once("encounter:debate-01", "resource:insight", 2)`;
//! campaign code chooses the award. A paid unlock is
//! `progress.unlock_once("capability:retry", "resource:insight", cost)`.
//! Persist the changed `Progress` through `SavePlugin` as usual.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::i18n::{Language, Tr, Ui, ui};
use crate::level::LevelData;

// `LEVEL_FILES`: every `levels/*.ron` except the manifest, embedded by build.rs.
include!(concat!(env!("OUT_DIR"), "/level_files.rs"));

const MANIFEST: &str = include_str!("../levels/worlds.ron");

/// Something the game gains as the player advances. Declared per level in
/// `levels/worlds.ron`; once unlocked it stays on for every later level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Feature {
    /// A per-world budget of lives; falling or restarting costs one.
    Lives,
    /// A clock for each level, with best times kept in the save.
    Timer,
    /// Each world's music, in two versions that SHIFT crossfades.
    Music,
    /// A journal of the concepts collected so far, opened with J.
    Journal,
    /// The Steelman gadget: E reinforces a platform of the other lens so it
    /// holds in both, once per level.
    Steelman,
}

/// What running out of lives costs, per world: the challenge grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum OutOfLives {
    /// Start the current level again.
    #[default]
    RestartLevel,
    /// Go back to the world's first level.
    RestartWorld,
}

/// Something a level asks the player before it starts, kept in the profile
/// and usable in level texts as `{name}` or `{city}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ProfileField {
    Name,
    City,
}

/// What the player has told the game about themselves.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
}

impl Profile {
    pub fn get(&self, field: ProfileField) -> Option<&str> {
        match field {
            ProfileField::Name => self.name.as_deref(),
            ProfileField::City => self.city.as_deref(),
        }
    }

    pub fn set(&mut self, field: ProfileField, value: String) {
        match field {
            ProfileField::Name => self.name = Some(value),
            ProfileField::City => self.city = Some(value),
        }
    }
}

fn default_lives() -> u32 {
    5
}

#[derive(Deserialize)]
struct Manifest {
    worlds: Vec<WorldEntry>,
}

#[derive(Deserialize)]
struct WorldEntry {
    name: Tr,
    #[serde(default = "default_lives")]
    lives: u32,
    #[serde(default)]
    out_of_lives: OutOfLives,
    levels: Vec<LevelEntry>,
}

#[derive(Deserialize)]
struct LevelEntry {
    file: String,
    #[serde(default)]
    unlocks: Vec<Feature>,
    #[serde(default)]
    ask: Option<ProfileField>,
}

/// A world: a setting with its own question, holding consecutive levels.
#[derive(Debug, Clone)]
pub struct World {
    pub name: Tr,
    /// Lives for the whole world, once `Feature::Lives` is unlocked.
    pub lives: u32,
    pub out_of_lives: OutOfLives,
    /// Index of the world's first level in `Campaign::levels`.
    pub first_level: usize,
}

/// A level in campaign order, with its place in the progression.
#[derive(Debug, Clone)]
pub struct Level {
    /// File name without `.ron`, e.g. `01-two-ways-of-seeing`.
    pub id: String,
    /// Index into `Campaign::worlds`.
    pub world: usize,
    pub unlocks: Vec<Feature>,
    /// Asked before the level starts, unless the profile already has it.
    pub ask: Option<ProfileField>,
    pub data: LevelData,
}

/// Every world and level, parsed and validated once at startup.
#[derive(Resource, Debug)]
pub struct Campaign {
    pub worlds: Vec<World>,
    pub levels: Vec<Level>,
}

impl Campaign {
    /// Parses the manifest and every level it names. Errors name the file.
    pub fn parse(manifest: &str, files: &[(&str, &str)]) -> Result<Campaign, String> {
        let manifest: Manifest = ron::from_str(manifest).map_err(|e| format!("worlds.ron: {e}"))?;
        let mut worlds = Vec::new();
        let mut levels: Vec<Level> = Vec::new();
        for (world_index, entry) in manifest.worlds.into_iter().enumerate() {
            if entry.levels.is_empty() {
                return Err(format!("worlds.ron: world {world_index} has no levels"));
            }
            if entry.lives == 0 {
                return Err(format!("worlds.ron: world {world_index} has 0 lives"));
            }
            worlds.push(World {
                name: entry.name,
                lives: entry.lives,
                out_of_lives: entry.out_of_lives,
                first_level: levels.len(),
            });
            for level in entry.levels {
                if levels.iter().any(|l| l.id == level.file) {
                    return Err(format!("worlds.ron: {} is listed twice", level.file));
                }
                let (_, source) = files
                    .iter()
                    .find(|(stem, _)| *stem == level.file)
                    .ok_or_else(|| format!("worlds.ron: no file levels/{}.ron", level.file))?;
                // Implicit `Some`: optional fields are written plainly, e.g.
                // `lenses: (...)` or `rising: (delay: 2.0, speed: 0.25)`.
                let data: LevelData = ron::Options::default()
                    .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
                    .from_str(source)
                    .map_err(|e| format!("level {}: {e}", level.file))?;
                data.validate()
                    .map_err(|e| format!("level {}: {e}", level.file))?;
                levels.push(Level {
                    id: level.file,
                    world: world_index,
                    unlocks: level.unlocks,
                    ask: level.ask,
                    data,
                });
            }
        }
        if let Some((stem, _)) = files
            .iter()
            .find(|(stem, _)| !levels.iter().any(|l| l.id == *stem))
        {
            return Err(format!("levels/{stem}.ron is not listed in worlds.ron"));
        }
        if levels.is_empty() {
            return Err("worlds.ron: no levels".into());
        }
        for (index, level) in levels.iter().enumerate() {
            for id in &level.data.card.builds_on {
                match levels.iter().position(|l| l.id == *id) {
                    Some(earlier) if earlier < index => {}
                    Some(_) => {
                        return Err(format!(
                            "level {}: builds_on {id}, which does not come before it",
                            level.id
                        ));
                    }
                    None => {
                        return Err(format!("level {}: builds_on {id}, no such level", level.id));
                    }
                }
            }
        }
        Ok(Campaign { worlds, levels })
    }

    /// The embedded campaign. A broken file stops the game at startup with a
    /// clear message, instead of failing later in the middle of a level.
    pub fn load() -> Campaign {
        Campaign::parse(MANIFEST, LEVEL_FILES).unwrap_or_else(|e| panic!("{e}"))
    }

    pub fn world_of(&self, level: usize) -> &World {
        &self.worlds[self.levels[level].world]
    }

    /// The name of level `index` for the player: "5" for the fifth platform
    /// level, "Challenge" for a minigame (see `Current::number`).
    pub fn number(&self, index: usize, language: Language) -> String {
        let levels = &self.levels[..=index];
        if levels.last().is_some_and(|l| l.data.mode.is_platform()) {
            levels
                .iter()
                .filter(|l| l.data.mode.is_platform())
                .count()
                .to_string()
        } else {
            ui(language, Ui::Challenge).to_string()
        }
    }

    /// "Builds on: Straw man · False dilemma": the earlier concepts that
    /// level `index` reuses, or `None` when it introduces its own only.
    pub fn builds_on(&self, index: usize, language: Language) -> Option<String> {
        let terms: Vec<&str> = self.levels[index]
            .data
            .card
            .builds_on
            .iter()
            .filter_map(|id| self.levels.iter().find(|l| l.id == *id))
            .map(|l| l.data.card.term.get(language))
            .collect();
        (!terms.is_empty())
            .then(|| format!("{}: {}", ui(language, Ui::BuildsOn), terms.join(" · ")))
    }

    /// Whether `feature` is on while playing `level`: some level up to and
    /// including it unlocks the feature.
    pub fn is_unlocked(&self, feature: Feature, level: usize) -> bool {
        self.levels[..=level]
            .iter()
            .any(|l| l.unlocks.contains(&feature))
    }
}

/// The player's state across levels: what gets saved between sessions
/// (see `save.rs`). New fields need `#[serde(default)]` so older saves load.
#[derive(Resource, Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    /// Index into `Campaign::levels` of the level being played.
    pub level: usize,
    #[serde(default)]
    pub profile: Profile,
    /// Best completion time per level id, in seconds.
    #[serde(default)]
    pub best_times: std::collections::BTreeMap<String, f32>,
    /// Ids of the levels solved at least once: the concepts collected.
    #[serde(default)]
    pub completed: std::collections::BTreeSet<String>,
    /// Unique evidence fragments collected in platform levels.
    #[serde(default)]
    pub collectibles: std::collections::BTreeSet<String>,
    /// Stable level ids discovered during play, independent of campaign order.
    #[serde(default)]
    pub discoveries: std::collections::BTreeSet<String>,
    /// Idempotency keys for progression grants already applied.
    #[serde(default)]
    pub grants: std::collections::BTreeSet<String>,
    /// Spendable quantities, keyed by stable resource id.
    #[serde(default)]
    pub resources: std::collections::BTreeMap<String, u32>,
    /// Persisted capacity limits, keyed separately from spendable resources.
    #[serde(default)]
    pub capacities: std::collections::BTreeMap<String, u32>,
    /// Stable ID of the location represented by `level` (file stem).
    #[serde(default)]
    pub location_id: Option<String>,
}

#[allow(
    dead_code,
    reason = "The encounter prototype does not write campaign progress yet"
)]
impl Progress {
    /// Record a stable discovery ID once (for example `level:06-anomaly`).
    pub fn discover_once(&mut self, discovery_id: impl Into<String>) -> bool {
        self.discoveries.insert(discovery_id.into())
    }

    /// Apply a named award once. The encounter layer supplies IDs; campaign
    /// policy decides the resource and amount here at its call site.
    pub fn grant_once(
        &mut self,
        grant_id: impl Into<String>,
        resource_id: impl Into<String>,
        amount: u32,
    ) -> bool {
        let grant_id = grant_id.into();
        if !self.grants.insert(grant_id) {
            return false;
        }
        let balance = self.resources.entry(resource_id.into()).or_default();
        *balance = balance.saturating_add(amount);
        true
    }

    /// Spend a resource exactly once to unlock a capability. A repeated
    /// unlock is a no-op and never charges again.
    pub fn unlock_once(
        &mut self,
        capability_id: impl Into<String>,
        resource_id: impl Into<String>,
        cost: u32,
    ) -> bool {
        let capability_id = capability_id.into();
        if self.capacities.contains_key(&capability_id) {
            return false;
        }
        let Some(balance) = self.resources.get_mut(&resource_id.into()) else {
            return false;
        };
        if *balance < cost {
            return false;
        }
        *balance -= cost;
        self.capacities.insert(capability_id, 1);
        true
    }

    pub fn has_capacity(&self, capability_id: &str) -> bool {
        self.capacities
            .get(capability_id)
            .copied()
            .unwrap_or_default()
            > 0
    }
}

impl Progress {
    /// Moves to the next level, wrapping around after the last one.
    pub fn advance(&mut self, campaign: &Campaign) {
        self.level = (self.level + 1) % campaign.levels.len();
        self.location_id = Some(campaign.levels[self.level].id.clone());
    }

    pub fn is_last(&self, campaign: &Campaign) -> bool {
        self.level + 1 == campaign.levels.len()
    }

    /// Whether the player may open level `index` from the route map: it is
    /// the first level, the one being played, or it or the level before it
    /// was solved. Levels are never skipped, so this is the path so far plus
    /// the next step.
    pub fn reached(&self, campaign: &Campaign, index: usize) -> bool {
        let solved = |i: usize| self.completed.contains(&campaign.levels[i].id);
        index == 0 || index == self.level || solved(index) || solved(index - 1)
    }

    /// The first level not solved yet: where the route map points.
    pub fn frontier(&self, campaign: &Campaign) -> usize {
        (0..campaign.levels.len())
            .find(|&i| !self.completed.contains(&campaign.levels[i].id))
            .unwrap_or(self.level)
    }

    /// The question the current level still needs answered, if any.
    pub fn pending_question(&self, campaign: &Campaign) -> Option<ProfileField> {
        campaign.levels[self.level]
            .ask
            .filter(|&field| self.profile.get(field).is_none())
    }

    /// The screen that starts the current level: its question first if the
    /// profile lacks the answer, otherwise the level itself. Every screen
    /// that leads into a level goes through here.
    pub fn level_entry(&self, campaign: &Campaign) -> AppState {
        if self.pending_question(campaign).is_some() {
            AppState::Prompt
        } else if campaign.levels[self.level].data.mode.is_platform() {
            AppState::Playing
        } else {
            AppState::Minigame
        }
    }
}

/// The level being played, its world and the player's progress: what most
/// screens need, in one system parameter.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Current<'w> {
    pub campaign: Res<'w, Campaign>,
    pub progress: Res<'w, Progress>,
}

impl Current<'_> {
    pub fn level(&self) -> &Level {
        &self.campaign.levels[self.progress.level]
    }

    pub fn world(&self) -> &World {
        self.campaign.world_of(self.progress.level)
    }

    /// How the level is named to the player: its number among the platform
    /// levels ("5"), or "Challenge" for a minigame between them, so adding a
    /// challenge never renumbers the levels around it.
    pub fn number(&self, language: Language) -> String {
        self.campaign.number(self.progress.level, language)
    }

    /// "level 5", or "Challenge" between levels.
    pub fn label(&self, language: Language) -> String {
        if self.level().data.mode.is_platform() {
            format!("{} {}", ui(language, Ui::Level), self.number(language))
        } else {
            self.number(language)
        }
    }

    /// A level text in the given language, with `{name}` and `{city}` filled
    /// from the profile (or a neutral word while they are unknown).
    pub fn text(&self, text: &Tr, language: Language) -> String {
        fill(text.get(language), &self.progress.profile, language)
    }
}

/// Replaces `{name}` and `{city}` in a text with the profile's answers.
pub fn fill(text: &str, profile: &Profile, language: Language) -> String {
    let name = profile
        .name
        .as_deref()
        .unwrap_or_else(|| ui(language, Ui::SomeTraveler));
    let city = profile
        .city
        .as_deref()
        .unwrap_or_else(|| ui(language, Ui::SomeCity));
    let filled = text.replace("{name}", name).replace("{city}", city);
    // A neutral word that opens a sentence ("the traveler finds...") needs
    // a capital letter; a name or city keeps the spelling the player typed.
    let starts_with_fallback = (text.starts_with("{name}") && profile.name.is_none())
        || (text.starts_with("{city}") && profile.city.is_none());
    if starts_with_fallback {
        let mut chars = filled.chars();
        if let Some(first) = chars.next() {
            return first.to_uppercase().chain(chars).collect();
        }
    }
    filled
}

/// The placeholders level texts may use.
#[cfg(test)]
const PLACEHOLDERS: [&str; 2] = ["{name}", "{city}"];

/// Remembers every solved level: its concept goes into the journal.
pub fn record_completion(
    mut completed: MessageReader<crate::player::LevelCompleted>,
    campaign: Res<Campaign>,
    mut progress: ResMut<Progress>,
) {
    if completed.read().count() > 0 {
        let id = campaign.levels[progress.level].id.clone();
        if !progress.completed.contains(&id) {
            progress.completed.insert(id);
        }
    }
}

/// Run condition: the feature is unlocked at the level being played.
pub fn unlocked(feature: Feature) -> impl Fn(Res<Campaign>, Res<Progress>) -> bool + Clone {
    move |campaign: Res<Campaign>, progress: Res<Progress>| {
        campaign.is_unlocked(feature, progress.level)
    }
}

pub struct CampaignPlugin;

impl Plugin for CampaignPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Campaign::load())
            .init_resource::<Progress>()
            .add_systems(
                Update,
                record_completion
                    .after(crate::player::reach_goal)
                    .run_if(in_state(AppState::Playing).or_else(in_state(AppState::Minigame))),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: &str = r#"(
        title: (en: "T", de: "T", es: "T"),
        hint: (en: "H", de: "H", es: "H"),
        lenses: ((en: "A"), (en: "B")),
        map: ["P.G"],
        card: (
            term: (en: "x"), origin: (en: "x"), definition: (en: "x"),
            example: (en: "x"), practice: (en: "x"),
        ),
    )"#;

    fn world(levels: &str) -> String {
        format!("(worlds: [(name: (en: \"W\"), levels: [{levels}])])")
    }

    #[test]
    fn the_embedded_campaign_is_valid() {
        let campaign = Campaign::load();
        assert_eq!(campaign.levels.len(), LEVEL_FILES.len());
        assert_eq!(campaign.worlds[0].first_level, 0);
    }

    #[test]
    fn grants_and_paid_unlocks_are_idempotent() {
        let mut progress = Progress::default();
        assert!(progress.discover_once("discovery:anomaly"));
        assert!(!progress.discover_once("discovery:anomaly"));
        assert!(progress.grant_once("encounter:crossing", "insight", 3));
        assert!(!progress.grant_once("encounter:crossing", "insight", 3));
        assert_eq!(progress.resources.get("insight"), Some(&3));
        assert!(!progress.unlock_once("retry", "insight", 4));
        assert!(progress.unlock_once("retry", "insight", 2));
        assert!(!progress.unlock_once("retry", "insight", 2));
        assert_eq!(progress.resources.get("insight"), Some(&1));
        assert!(progress.has_capacity("retry"));
    }

    #[test]
    fn every_world_name_is_translated() {
        for world in Campaign::load().worlds {
            assert!(world.name.is_complete(), "{:?}", world.name.en);
        }
    }

    #[test]
    fn rejects_a_level_missing_from_the_manifest() {
        let files = [("a", LEVEL), ("b", LEVEL)];
        let error = Campaign::parse(&world("(file: \"a\")"), &files).unwrap_err();
        assert!(error.contains("levels/b.ron is not listed"), "{error}");
    }

    #[test]
    fn rejects_a_manifest_entry_without_a_file() {
        let files = [("a", LEVEL)];
        let error = Campaign::parse(&world("(file: \"a\"), (file: \"zz\")"), &files).unwrap_err();
        assert!(error.contains("no file levels/zz.ron"), "{error}");
    }

    #[test]
    fn builds_on_names_only_earlier_levels() {
        let later = LEVEL.replace(
            "practice: (en: \"x\"),",
            "practice: (en: \"x\"), builds_on: [\"b\"],",
        );
        let earlier = LEVEL.replace(
            "practice: (en: \"x\"),",
            "practice: (en: \"x\"), builds_on: [\"a\"],",
        );
        let files = [("a", later.as_str()), ("b", LEVEL)];
        let error = Campaign::parse(&world("(file: \"a\"), (file: \"b\")"), &files).unwrap_err();
        assert!(error.contains("does not come before"), "{error}");
        let files = [("a", LEVEL), ("b", earlier.as_str())];
        let campaign = Campaign::parse(&world("(file: \"a\"), (file: \"b\")"), &files).unwrap();
        assert_eq!(
            campaign.builds_on(1, Language::En).as_deref(),
            Some("Builds on: x")
        );
        assert_eq!(campaign.builds_on(0, Language::En), None);
        let unknown = LEVEL.replace(
            "practice: (en: \"x\"),",
            "practice: (en: \"x\"), builds_on: [\"zz\"],",
        );
        let files = [("a", LEVEL), ("b", unknown.as_str())];
        let error = Campaign::parse(&world("(file: \"a\"), (file: \"b\")"), &files).unwrap_err();
        assert!(error.contains("no such level"), "{error}");
    }

    #[test]
    fn rejects_a_level_listed_twice() {
        let files = [("a", LEVEL)];
        let error = Campaign::parse(&world("(file: \"a\"), (file: \"a\")"), &files).unwrap_err();
        assert!(error.contains("listed twice"), "{error}");
    }

    #[test]
    fn placeholders_are_filled_from_the_profile() {
        let mut profile = Profile::default();
        assert_eq!(
            fill("Hi {name}", &profile, Language::En),
            format!("Hi {}", ui(Language::En, Ui::SomeTraveler))
        );
        profile.set(ProfileField::Name, "Ada".into());
        profile.set(ProfileField::City, "Quito".into());
        assert_eq!(
            fill("{name} from {city}", &profile, Language::Es),
            "Ada from Quito"
        );
    }

    #[test]
    fn a_fallback_that_opens_a_sentence_is_capitalized() {
        let text = fill("{name} finds it", &Profile::default(), Language::En);
        assert!(text.starts_with('T'), "{text}");
    }

    #[test]
    fn level_texts_use_only_known_placeholders() {
        for level in Campaign::load().levels {
            for text in level.data.texts() {
                for lang in Language::ALL {
                    let mut rest = text.get(lang).to_string();
                    for placeholder in PLACEHOLDERS {
                        rest = rest.replace(placeholder, "");
                    }
                    assert!(
                        !rest.contains('{') && !rest.contains('}'),
                        "level {}: unknown placeholder in {:?}",
                        level.id,
                        text.get(lang)
                    );
                }
            }
        }
    }

    #[test]
    fn a_level_asks_only_while_the_answer_is_missing() {
        let campaign = Campaign::load();
        let asking = campaign
            .levels
            .iter()
            .position(|l| l.ask == Some(ProfileField::Name))
            .expect("some level asks for the name");
        let mut progress = Progress {
            level: asking,
            ..default()
        };
        assert_eq!(progress.level_entry(&campaign), AppState::Prompt);
        progress.profile.set(ProfileField::Name, "Ada".into());
        assert_eq!(progress.level_entry(&campaign), AppState::Playing);
    }

    #[test]
    fn progress_wraps_after_the_last_level() {
        let campaign = Campaign::load();
        let mut progress = Progress {
            level: campaign.levels.len() - 1,
            ..default()
        };
        assert!(progress.is_last(&campaign));
        progress.advance(&campaign);
        assert_eq!(progress.level, 0);
    }
}
