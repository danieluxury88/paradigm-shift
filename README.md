# Paradigm Shift

A puzzle game about seeing the same world through different paradigms. In its platform levels, SHIFT changes lens: ground that is solid in one way of seeing is only a faint outline in the other. Between them, short challenges play differently: a word search, sorting campaign messages into fallacies, and a vote that first asks "are you ready to vote?". Each level or challenge makes you experience one idea from philosophy, anthropology, communication, argumentation or politics, then a concept card names it.

The longer-term story follows one traveler across multiple worlds, entering the perspectives of the people who live in them. Three worlds are playable: eighteen platform levels and eleven challenges across six challenge modes, where each concept builds on earlier ones.

Made in Rust with [Bevy](https://bevyengine.org) for [GitHub Game Off 2026](https://itch.io/jam/game-off-2026) (theme: SHIFT). Playable in Spanish (the default), English and German: a first visit follows the browser's language when it is English or German.

Play it in the browser on [itch.io](https://danieluxury.itch.io/paradigm-shift) or at <https://paradigm-shift.seriousdesign.net>.

Last verified: 2026-11-30

The web page shows a lightweight loading screen while the WebAssembly game initializes, then reveals the game canvas. On mobile, the name and city questions use a native HTML field so the browser can open its virtual keyboard.

## Controls

| Key | Action |
|---|---|
| ← → or A D | Move |
| Space, ↑ or W | Jump |
| SHIFT | Change lens (refused if the other view has a wall where you stand) |
| R | Restart the level (costs a life once lives are unlocked) |
| L | Change language (English, Deutsch, Español) |
| M | Sound off / on (remembered; on a phone, use the settings screen) |
| E | Steelman: reinforce the nearest platform of the other lens so it holds in both (once per level, from level 12) |
| J | Open the journal of collected concepts, from the route map, a concept card, or the title screen (once unlocked) |
| ENTER | Continue after a concept card |
| 1–4 | In a challenge: choose a group (sorting), a voice or an option (voting) |
| V / ESC | Voting: go to the ballot / back to the voices |
| BACKSPACE | On the title screen: start a new game instead of continuing |
| S | On the title screen: open Settings (sound and language) |
| F2 | Development mode on / off (see below) |

Every screen can be played by touch or mouse: the title keeps the main choices to Start or Continue, New Game when a save exists, and Settings. Settings contains separate music and sound-effect controls, a sound test and language. A new game includes the short presentation before its first challenge; the route map is available from the in-game pause menu after progress begins. Other screens include the concept card, the journal, name and city questions (tap the HTML text field to type) and challenges. During an active screen, use the compact pause icon at the lower right or Escape to open settings, the route map, the title screen, the feedback form, or About; choose Continue to return to the same screen. The pause icon sits above the phone controls and away from the lives display. Drag on the text or use the mouse wheel to scroll long cards, challenges and the journal. Continue stays below the card, and Vote stays below the voices in the final challenge. While playing a platform level, hold the left and right buttons to move and tap Jump or Shift; from level 12 a STEEL button uses the Steelman. Keyboard controls remain available at the same time; on a touch screen the texts that name keys are hidden until a key is pressed. The title shows the game's version at the bottom. In the word search, touch the first and last letter of a word, or drag across it. The phone game is portrait-first; in landscape, a prompt asks the player to rotate back to portrait.

### Presentation and route map

A new game opens with a five-slide presentation of the premise, ending with Leibniz's question in Hanover in 1714; a strip of tiles shifts between the two lenses. Once a level is solved, the pause menu offers the **route map**: every world and level in play order, with solved levels filled, the next one ringed in yellow and the rest faded. Tap a level to see its name and concept, tap it again (or the play button, or ENTER) to play it. Any solved level, and the one after it, can be replayed.

### Development mode

A switch for testing, off by default and saved with the settings. Turn it on with F2, or on the web by opening the game with `?dev=1` in the address (`?dev=0` turns it off; natively, `PARADIGM_DEV=1 make run`). While it is on:

- a small DEV panel on the right edge of levels, challenges and concept cards goes to the previous or next level, or solves the current one;
- `[` / `]` (or PAGE UP / PAGE DOWN) change level and N solves it, which marks it completed and shows its card without recording a time;
- the route map opens every level, reached or not.

## The game grows as you play

The first levels are only movement and SHIFT. Further on, the game gains layers, unlocked by levels in `levels/worlds.ron`:

| From level | Feature |
|---|---|
| 2 | **Music.** Each world has its own loop, in two versions that share the harmony: SHIFT crossfades between them, so you hear the same song through the other lens too. Sound effects play from the first level. |
| 3 | **The journal.** Every concept you collect is kept. Use the Journal button in the route map, or press J on the map, a concept card, or the title screen. |
| 3 → 4 | **First challenge.** A word search; challenges come every few levels and play differently from the platform levels. |
| 4 | **Lives.** Each world has a budget of lives shared by its levels; falling or pressing R costs one. Running out opens a retry screen with touch, mouse and keyboard input, then restarts the level in the first world and sends you back to the world's first level later on. Later worlds have fewer lives. |
| 6 | **Your name.** The game asks for it; from then on it appears in the HUD and in the stories on the concept cards. |
| 9 | **The clock.** Each level is timed; falls do not stop it. The concept card shows your time and your best, which is saved. |
| 12 | **The Steelman.** A gadget, fittingly unlocked on the principle-of-charity level: E reinforces the nearest platform of the other lens so it holds in both lenses. One charge per level; respawning resets it. |
| 14 | **Your city.** The "Try it" habits on the concept cards point back to it. |

Some levels change their own rules (`rules:` in the level file), without retuning the others: levels 6 and 8 jump about 40% farther; in levels 9, 10, 11 and 13 noise rises from the bottom; levels 16 and 18 have a countdown (15 and 25 seconds). Levels 13, 17 and 18 cannot be finished without the Steelman.

### Sound

All sounds are synthesized at startup by `src/synth.rs` (tones and noise, no audio files), which keeps the web bundle small. They are all reached through the `SoundBank` that `build_bank` in `src/audio.rs` fills, and the rest of the game only sends messages (jump, landing, shift, respawn, a collected star, goal). Each world's loop layers a bass, a chord pad, a kick, hi-hats, an arpeggio and a short melody; the second lens's version keeps the bass, pad and kick, swaps the percussion for off-beat hats and a snare, and answers the melody an eighth later and an octave up. To use recorded audio, load the files in `build_bank` with the `AssetServer` (for example `assets/audio/jump.ogg`) and add the matching format feature (`vorbis` for .ogg) to Bevy in `Cargo.toml`; nothing else changes. Keep both music versions of a world the same length so the crossfade stays in sync.

Browsers do not provide a speaker permission prompt. Tap **Enable sound** on the page to unlock and test Web Audio after a user gesture; Settings also has **Test sound** and remembers independent music and sound-effect mute states. Muting music stops its playback immediately, and switching it back on (also from the pause menu, or during a challenge) brings it in at once. The M key toggles both categories together. On WSL, native builds need `libasound2-plugins` for sound to reach WSLg's PulseAudio; without it the game runs silently and logs "No audio device found".

The pause menu also has an anonymous feedback form for bug reports and ideas for future versions. Share tips, concepts, mechanics, or challenges through **Idea or suggestion**. The form shows which level will be included and returns to the pause menu once a message is saved. It sends the message, category, game version, language, current screen and level to the game's server; it does not include the player's name, city, email address or player ID. The feedback file is stored outside the public web directory. Apache access logs may record request IP addresses separately.

### Art

The pictures are painted in code at startup by `src/draw.rs`, the way `src/synth.rs` makes the sounds: pixel-art tiles (stone bricks for shared ground, stripes for the first lens and dots for the second, so the lenses differ by pattern as well as colour; loose straw; riveted steel), a five-pose player character that runs, jumps, falls and squashes on landing, a pulsing goal glow and a star. The pictures are mostly grey and the game tints them, so each lens keeps its colours. All of them are reached through the `ArtBank` that `build_bank` in `src/art.rs` fills.

`src/particles.rs` adds small effects that answer the same messages as the sound: dust on jumps and landings, a ring and sparks in the new lens's colour on SHIFT, a red puff when SHIFT or the Steelman is refused, a ring on respawn, and sparkles for stars and the Steelman.

The particle textures come from Kenney's Particle Pack (CC0). Third-party pictures live in `assets/third-party/<pack>/` with their license, are listed in [assets/CREDITS.md](assets/CREDITS.md) and enter the game only through `src/external.rs`, embedded in the binary like the fonts; see [assets/README.md](assets/README.md).

### Saving

Progress and the chosen language are saved automatically: in the browser's `localStorage` on the web build, in `save.ron` under the platform's data folder natively (`~/.local/share/paradigm-shift/` on Linux, `%APPDATA%\paradigm-shift\` on Windows, `~/Library/Application Support/paradigm-shift/` on macOS). The title screen offers to continue, or BACKSPACE starts over. A save from an older, incompatible version is ignored.

The save records the current level by file ID so it can resume after levels are reordered. Existing index-based saves load against the current campaign order and acquire a stable ID on their next save.

The [bridge encounter prototype](docs/proposals/bridge-after-assembly.md) is a standalone console example. Run `cargo run --example puente_asamblea` to compare the choices and consequences.

## Levels and challenges

Each concept leaves a mechanic that comes back later, combined with others, and its card names the earlier concepts it builds on. Each world closes with a level that combines what the world taught.

| # | World | Level | Plays as | Perspectives | Concept | Builds on |
|---|---|---|---|---|---|---|
| Challenge | The First Crossing | Aim for the good | Rotating-angle shot | — | Orienting toward the good | — |
| 1 | The First Crossing | Two ways of seeing | Platform | Order / Freedom | Paradigm (Kuhn) | — |
| 2 | The First Crossing | Inside and outside | Platform; SHIFT optional | Outsider (etic) / Insider (emic) | Emic and etic (Pike, Harris) | Paradigm |
| 3 | The First Crossing | Men of straw | Platform, straw | Win the debate / Understand the other | Straw man | — |
| Challenge | The First Crossing | Map and territory | Word search | — | The map is not the territory (Korzybski) | Paradigm |
| Challenge | The First Crossing | Ideas and the good | Word search with all eight directions | — | Orientation toward the good | The Shift |
| 4 | The First Crossing | Either, or…? | Platform | Either/or / Look for more | False dilemma | — |
| 5 | The First Crossing | What fits | Platform, straw | What I expect / What is there | Confirmation bias (Wason) | Paradigm, straw man |
| 6 | The First Crossing | The unfitting star | Platform, longer jump | The old map / The new map | Anomaly (Kuhn) | Paradigm |
| 7 | The First Crossing | The shared crossing | Platform | What I was told / What I found | Synthesis | Paradigm, emic and etic |
| 8 | The First Crossing | The shift | Platform, longer jump | The old paradigm / The new paradigm | Paradigm shift (Kuhn) | Paradigm, anomaly, synthesis |
| 9 | The Listening City | Signal and noise | Platform, rising noise | The sender / The listener | Signal and noise (Shannon) | Paradigm |
| 10 | The Listening City | The silent reply | Platform, rising noise, straw | What was said / What was left unsaid | One cannot not communicate (Watzlawick) | Signal and noise, synthesis, straw man |
| 11 | The Listening City | The echo chamber | Platform, rising noise, straw | My circle / The wider street | Echo chamber (Sunstein) | Signal and noise, confirmation bias, straw man |
| 12 | The Listening City | A fair reading | Platform, straw | The quick reply / The charitable reading | Principle of charity | Straw man, false dilemma |
| 13 | The Listening City | Thinking together | Platform, rising noise, straw, needs the Steelman | What I say / What you hear | Dialogue (Bohm) | Principle of charity, one cannot not communicate, signal and noise |
| Challenge | The Listening City | The straw-man posters | Sorting · 3 messages | The headline / The full quote | Straw man | Men of straw |
| Challenge | The Listening City | Evidence and voices | Reverse word search | — | Evidence and listening | Campaign square, dialogue |
| 14 | The Common Ground | The borrowed answer | Platform | The expert's map / The residents' account | Appeal to authority | Emic and etic, paradigm |
| Challenge | The Common Ground | False choices | Sorting · 3 messages | The headline / The full quote | False dilemma | Either, or…? |
| 15 | The Common Ground | The slippery slope | Platform, straw | The warning / The evidence | Slippery slope | False dilemma, straw man, appeal to authority |
| Challenge | The Common Ground | People or reasons? | Sorting · 3 messages | The headline / The full quote | Ad hominem | Men of straw |
| 16 | The Common Ground | The unassigned seat | Platform, countdown | The rule maker / The person affected | Veil of ignorance (Rawls) | Synthesis |
| Challenge | The Common Ground | Reasons you can check | Sorting · 3 messages | The headline / The full quote | Fair argument | Thinking together |
| 17 | The Common Ground | The nearby need | Platform, needs the Steelman | The shared rule / The nearby need | Ethics of care | Principle of charity, dialogue |
| 18 | The Common Ground | Overlapping ground | Platform, straw, countdown, needs the Steelman | My reasons / Your reasons | Overlapping consensus (Rawls) | Veil of ignorance, ethics of care, synthesis, principle of charity |
| Challenge | The Common Ground | Feel the stakes, check the plan | SHIFT between emotional and rational planes | A resident's concern / route counts and costs | Deliberation uses both; evidence guides the vote | Thinking together, appeal to authority |
| Challenge | The Common Ground | What should a public leader be like? | Timed, mixed virtue selection | A fictional candidate's qualities | Civic virtues and red flags | Appeal to authority, emotional/rational deliberation |
| Challenge | The Common Ground | Ready to vote? | Voting | Four residents | Deliberative democracy | Dialogue, principle of charity, veil of ignorance |

Challenges are named "Challenge" in the game rather than numbered, so adding one never renumbers the levels around it. The campaign messages are grouped by theme, with no sorting round longer than three messages; platforming and word search break up the sequence. All parties, people and places are fictional, and the vote has no right answer. The planned concepts and the full design are in [docs/design.md](docs/design.md); the campaign map and future play-mode structure are in [docs/game-structure.md](docs/game-structure.md); the current state and remaining work are in [docs/next-agent-handoff.md](docs/next-agent-handoff.md).

## Development

Requirements: Rust (stable, via rustup) with the `wasm32-unknown-unknown` target, which `rust-toolchain.toml` requests, and [trunk](https://trunkrs.dev) for the web build (`cargo install --locked trunk`). Native builds on Linux also need the ALSA, udev, Wayland and xkbcommon development packages, plus clang and lld (see `.cargo/config.toml`).

```bash
make run     # play natively in a window
make test    # unit and simulation tests: maps, translations, and a solver that plays every level
make check   # fmt, clippy and tests
make serve   # web build with live reload at http://localhost:4173
make web     # optimized web build zipped in build/ for itch.io (see docs/submission.md)
```

To record comparable web build duration, memory and package-size metrics on WSL and macOS, follow [docs/build-performance.md](docs/build-performance.md).

On macOS, put `~/.cargo/bin` on your shell's `PATH` (for example `. "$HOME/.cargo/env"` in `~/.zprofile`): macOS ships GNU Make 3.81, which ignores the Makefile's own `PATH` export for simple commands, so `make check` would fail with `cargo: No such file or directory`. A minimal rustup profile also needs `rustup component add rustfmt clippy`.

`make run` enables the `dev` feature (Bevy dynamic linking) for fast rebuilds; release and web builds never use it.

### Letting a coding agent see the running game

`make brp` runs the native game with the `brp` feature: [bevy_brp_extras](https://crates.io/crates/bevy_brp_extras) serves the Bevy Remote Protocol on `127.0.0.1:15702`. A coding agent with the [bevy_brp_mcp](https://crates.io/crates/bevy_brp_mcp) server (`cargo install --locked bevy_brp_mcp --version 0.23.0`, registered as the `brp` MCP server) can then list entities, read the `Player` component and the `ActiveLens` resource, take screenshots and send keys, for example to replay a level after a change. Only types registered in `src/brp.rs` are visible; register more there when needed. The feature is for local development only: the web build and `make web` never include it.

## Adding a level

1. Copy a file in `levels/` and edit it. Map legend: `#` solid in every lens, `A` solid only in the first lens, `B` solid only in the second, `S` straw (looks solid, collapses when stood on), `P` start, `G` goal, `.` empty. All rows must have the same width, with exactly one `P` and one `G`.
2. Write every text in English (`en`), German (`de`) and Spanish (`es`). The world name lives in `levels/worlds.ron`, not in the level file. Texts may use `{name}` and `{city}` (the player's answers, or a neutral word while unknown); any other `{...}` fails `make test`. A level can ask for one of them first with `ask: Name` or `ask: City` in the manifest.
3. Optionally change the level's own rules: `rules: (jump: 1.4)`, `rules: (rising: (delay: 2.0, speed: 0.25))` or `rules: (time_limit: 15.0)`. Stars listed under `effects:` are collectible insight fragments, for example `effects: [Star(id: "unfitting-star", at: (8, 6))]`. Each star has a stable ID unique within its level. Collection persists once per star and is announced to the player.
4. List it in its world in `levels/worlds.ron`, which sets the play order. Files are embedded by `build.rs`, so no Rust code changes; a file missing from the manifest, or listed twice, fails at startup and in `make test`.
5. Run `make test`: a broken map, a missing translation or an unsolvable level fails there with the file name and the reason. No scripted solution is needed: `src/solver.rs` searches for a route with the game's own physics and rules, and `src/sim_tests.rs` replays it in the headless app. Another test checks that the level cannot be solved without SHIFT; level 2 is the one intended exception (`SHIFT_OPTIONAL`). A level listed in `NEEDS_STEELMAN` must also fail without the gadget. While designing a map, `LEVEL=<id> cargo test --features dev check_one_level -- --ignored --nocapture` reports whether that one level has a route in one lens, with SHIFT and with the Steelman, and replays it. To nest concepts, list the earlier levels a level reuses in its card's `builds_on: ["03-straw-men", ...]`: the card and the journal name them, and the campaign refuses a level that names a later one.

With the ordinary rules the player jumps about three tiles high and five tiles far.

### Adding a challenge

A challenge is a level file with a `mode:` instead of a map: `Aim((target_degrees, tolerance_degrees, sweep_speed))`, `Planes((emotional, rational, integration))`, `Words((size, seed, words, time_limit, reversed))`, `Sort((bins, items, mistakes, break_after))`, `Vote((question, voices, options, sample))` or `Values((duration, scenario, gather_hint, min_visible, max_visible, options))`. Each `ValueOption` says whether a quality is desirable; every run samples and shuffles a variable-size mix from the authored pool. The thematic sorting rounds use two or three category buttons and no more than three messages; the last round revisits appeal to authority. Word searches with `reversed: true` use all eight straight directions. The values mode now has a campaign level and can be reused with another authored scenario and option pool. `make test` validates the content, translations and screen startup paths. `make check` adds formatting and Clippy.

## Learning Rust with this project

[LEARNING.md](LEARNING.md) maps each part of the code to the Rust and Bevy concepts it uses.

## Languages

Level texts (titles, hints, lens names, concept cards, challenge content) are in each level file; the interface strings are in `ui()` in `src/i18n.rs`. Spanish is the default language; English and German are chosen automatically when the browser asks for them, and L or the Settings language button switches at any time. A missing German or Spanish text falls back to English in the game, but fails `make test`. The German and Spanish texts were drafted with AI help and have not yet been reviewed by native speakers.

## AI disclosure

Game Off asks entrants to disclose AI use. This project's code and texts were written with the help of Claude Code (Anthropic); design decisions and the final review are the author's.

## Credits and license

The pause menu’s **About** page credits SeriousDesign, links to [seriousdesign.net](https://seriousdesign.net) in the web build, and displays the year (2026) in the credits. The SeriousDesign wordmark uses [Protest Guerrilla](https://fonts.google.com/specimen/Protest+Guerrilla), bundled under the [SIL Open Font License](assets/fonts/ProtestGuerrilla-OFL.txt).

Interface font: [Atkinson Hyperlegible](https://www.brailleinstitute.org/freefont/) by the Braille Institute, under the SIL Open Font License (`assets/fonts/OFL.txt`).

The code is under the MIT License; the game content and design (`levels/`, the design documents, art and audio, the name and the SeriousDesign wordmark) are all rights reserved. See [LICENSE](LICENSE) for which part falls where.
