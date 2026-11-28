# Learning Rust with Paradigm Shift

A reading guide to the code: where each Rust and Bevy concept appears, in a sensible order. Read the file, find the concept, then change something small and run `make run` to see what happens.

Last verified: 2026-11-28

## Suggested reading order

| Step | File | Rust concepts | Bevy concepts |
|---|---|---|---|
| 1 | `src/main.rs` | modules (`mod`), `use`, constants, `#[derive]` | `App`, plugins, `DefaultPlugins`, states (`AppState`), `Startup` systems |
| 2 | `src/lens.rs` | `enum`, `impl` blocks, `match`, `Copy` types, match guards (`if owner == lens.0`) | resources (`ActiveLens`), messages (`ShiftBlocked`), change detection (`is_changed`), run conditions (`in_state`) |
| 3 | `src/level.rs` | structs, `Result<T, String>` and `?`, iterators (`map`, `filter`, `find_map`, `collect`), `Option` and `let … else`, `include_str!`, `serde` + RON, unit tests (`#[cfg(test)]`) | spawning entities, components (`Tile`), `OnEnter`, `DespawnOnExit` |
| 3b | `src/campaign.rs`, `build.rs` | `include!` of generated code, `Result` with `map_err` and `ok_or_else`, closures returned from functions (`impl Fn`), slices (`levels[..=level]`) | custom `SystemParam` (`Current`), run conditions you write yourself (`unlocked`) |
| 3c | `src/controls.rs` | enums, resources and component markers for device-independent actions | UI buttons, held state (`Pressed`), touch and mouse picking, system sets for input ordering |
| 3d | `src/title.rs` | state transitions and observer-driven button activation | a touch-friendly title screen with a localized start/continue action |
| 4 | `src/player.rs` | mutable borrows (`&mut`), a pure function separated from its system (`step` vs `move_player`), `f32::from`, associated constants (`Player::HALF_SIZE`) | queries (`Query`, `single_mut`), `Time`, semantic player actions, system ordering (`.chain()`, `.after()`), `NextState`; the `Physics` resource, set `OnEnter` from the level's `rules` |
| 4b | `src/level.rs` (`Rules`, `Mode`), `src/hazards.rs` | `#[serde(default)]` with a custom `Default`, enums that carry data (`Mode::Sort(SortData)`), `Option::is_some_and` | following one value from a RON file to a resource to a system (`rules.jump` → `Physics` → `move_player`); a message asking another plugin to act (`SendBack`); the same rule shared with the solver (`Rising::catches`) |
| 4c | `src/effects.rs` | `match` on an enum with tuple data | a presentation-only plugin: parent and child sprites, animating `Transform` from `Time` |
| 5 | `src/hud.rs` | `format!`, `String` vs `&str` | UI (`Node`, `Text`, `TextFont`, `TextColor`), `children!`, marker components, `MessageReader` |
| 6 | `src/card.rs` | borrowing data from a resource | a second state's screen, built from level data |
| 7 | `src/i18n.rs` | `match` on a tuple `(key, language)`, `&'static str`, `#[serde(default)]`, `include_bytes!` | replacing the default font asset, rebuilding UI when a resource changes (`is_changed`, `is_added`) |
| 7b | `src/lives.rs` | `Option<u32>` with `as_mut` and `saturating_sub`, `with_children` loops | a feature plugin gated by a run condition, `Added<T>` queries, a third state's screen (`GameOver`), system ordering across plugins (`.after(respawn_if_fallen)`) |
| 7c | `src/save.rs`, `src/title.rs` | traits and `Box<dyn Trait>`, `#[cfg(target_arch = "wasm32")]` modules, `Mutex`, `Serialize`/`Deserialize`, a blanket `impl<T: Store> Store for Arc<T>` | reading resources inside `Plugin::build`, the `Last` schedule, a default state (`Title`) before the game loop |
| 7d | `src/prompt.rs` | `match` with guards on an enum from another crate (`Key`), `chars().count()` vs `len()` for accented text, `String::pop` | reading raw `KeyboardInput` messages for text entry, `MessageReader::clear`, a run condition with `not(in_state(..))` |
| 7e | `src/timer.rs` | `BTreeMap`, `Option::is_none_or`, integer arithmetic for `m:ss.t`, match guards (`Some(_) if ...`) | messages between plugins (`LevelCompleted`), `.after(reach_goal)`, filling a slot on another screen (`CardSlot`) |
| 7f | `src/synth.rs`, `src/audio.rs` | `f32` math (`sin`, `powf`, `exp`), writing a binary format by hand (`to_le_bytes`), `Arc<[u8]>`, `HashMap` | `Assets<AudioSource>`, `AudioPlayer` and `PlaybackSettings`, `AudioSink` volume, a custom `SystemParam` grouping several `MessageReader`s |
| 7g | `src/journal.rs` | building UI in loops with `with_children`, `BTreeSet`, wrapping indices with `%` | run conditions combined with `or_else`, a screen that remembers where it was opened from (`JournalView::back_to`), rebuilding UI when a resource changes |
| 7h | `src/gadgets.rs` | iterator chains with `flat_map`, `min_by` and `total_cmp`, `take_while` to find a run | changing the grid and the tiles together, `set_changed` to trigger a repaint, a `SystemParam` of `MessageWriter`s |
| 8 | `src/straw.rs` | `Option<f32>` as a timer, `as_mut`, `iter_mut().flatten()` | systems ordered after another plugin's system (`.after`), `Visibility`, messages between plugins (`Respawned`) |
| 8b | `src/ui_kit.rs`, `src/minigame.rs` | functions that return `impl Bundle`, `impl Into<String>` parameters | one shared paint system for every button; observers on `Activate` filtered by a marker component; a run condition built from a function pointer (`mode_is`) |
| 8c | `src/sort.rs`, `src/vote.rs` | state machines as enums (`Stage`), `match` on a tuple `(stage, input)` with guards | "immediate mode" UI: rebuild a screen when a resource changes; turning buttons and keys into one message type |
| 8d | `src/words.rs` | a tiny random generator (xorshift), labelled `continue 'attempt`, `Local<T>` state | reading the mouse (`ButtonInput<MouseButton>`, `Window::cursor_position`) and fingers (`Touches`) in `PreUpdate`, hit-testing UI nodes with `ComputedNode::contains_point`, a pure input-to-state function with unit tests (`WordsRound::pointer`), a CSS grid in Bevy UI, updating colours without rebuilding |
| 8e | `src/share.rs` | `option_env!` for build-time configuration, `cfg!` vs `#[cfg]` | calling browser APIs from Rust (`web_sys`, `js_sys::Reflect::has` to check before calling) |
| 8f | `src/intro.rs`, `src/route.rs` | `const` arrays of tuples, `enumerate` and `filter` over a slice, `format!` with an optional part | two more states (`Intro`, `Route`); a resource that says where a screen returns (`IntroView::from_title`); one screen rebuilt from a small view resource (`RouteView`) |
| 8g | `src/dev.rs` | `let`-chains in `if let ... && let ...`, `#[cfg]` blocks that give one `let` two definitions, `matches!` | changing a resource inside `Plugin::build` (the `?dev=1` flag over the save), an overlay spawned and despawned by one "sync" system instead of `OnEnter`, `GlobalZIndex` above other UI, re-entering the same state to rebuild a level |
| 9 | `src/solver.rs` | `BinaryHeap` with a custom `Ord`, `HashSet` of tuple keys, `Option` chains, indices instead of references for a tree, precomputed variants (`Grids`) so a state stores an index | none: it calls the same pure functions the systems use (`player::step`, `lens::try_shift`, `gadgets::steelman_target`, `Rising::catches`) |
| 10 | `src/sim_tests.rs` | tuples as return values, `unwrap_or_else` with `panic!`, `assert_eq!` with a message | running plugins headless (`MinimalPlugins`), a fixed clock (`TimeUpdateStrategy`), simulated input, querying the `World` directly |

## Exercises

Small changes, roughly from easiest to hardest. Turn on development mode (F2) to reach any level quickly while you try them.

1. Change `jump` in level 5's `rules:` and feel the difference; `make test` says when the pit becomes impossible or too easy. Then try `JUMP_SPEED` in `src/player.rs`, which changes every level.
2. Change the lens colours in `Lens::color` (`src/lens.rs`).
3. Add a new level in `levels/` (see "Adding a level" in the README). `make test` tells you if the map is broken.
4. Add a `C` cell that kills the player (sends them back to the start) in every lens: a new `Cell` variant, a `match` arm in `Cell::from_char`, and a check in `player.rs`. The compiler lists every `match` you forgot to update.
5. Count how many times the player shifted in a level and show it on the concept card. You need a new resource.
6. Let the journal open mid-level without restarting it: a pause that the gameplay systems respect.
7. Make straw collapse cell by cell, starting where the player stands, instead of all at once.
8. Add a fourth bin or a new item to the sorting challenge (`levels/c2-the-campaign-square.ron`) without touching Rust.
9. Add a `time_limit` to the word search and watch the lost panel and retry appear.

## Notes

- `cargo` commands take a while the first time because Bevy has hundreds of dependencies; later builds only recompile your code.
- The compiler's error messages usually say exactly what to change. Read the whole message, including the `help:` lines.
- Bevy changes its API between versions. This project uses Bevy 0.20; examples written for older versions may not compile unchanged.
