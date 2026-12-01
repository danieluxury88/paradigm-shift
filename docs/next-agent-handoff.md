# Next Agent Handoff

Where Paradigm Shift stands, what was verified and what remains for the next release.

Last verified: 2026-11-30

## Current snapshot

- Repository: `git@github.com:danieluxury88/paradigm-shift.git`, branch `main` (work directly on `main`: Core's branching mode for this project is `default`). Checked out on flex13 at `/home/daniel24/Projects/sites/paradigm-shift`; other machines should use `~/Projects/sites/paradigm-shift` too.
- The Game Off phase is closed. Version `0.2.1` (tag `v0.2.1`, the asset round on top of `v0.2.0`) is the submitted build: published at <https://danieluxury.itch.io/paradigm-shift> and entered in GitHub Game Off 2026 (<https://itch.io/jam/game-off-2026/rate/5488747>) on 2026-11-30. See `CHANGELOG.md`.
- Server: [Paradigm Shift](https://paradigm-shift.seriousdesign.net) serves the same 0.2.1 build from `vps-daniel:/var/www/sites/paradigm-shift/public`; `public.previous` holds the one before. See the [deployment runbook](submission.md#our-own-server) for rollback. Community feedback is stored on the server in `/var/www/sites/paradigm-shift/var/feedback/entries.ndjson`.
- The project is now a regular SeriousDesign portfolio project: registered in Core as `paradigm-shift` (stage `production`), planned in SD App project "Paradigm Shift" (#81). The jam tasks are closed in its milestone "GitHub Game Off 2026 - The Shift".
- A local, unpushed branch `refactor/v0.3-bevy-structure` on flex13 holds the 0.3 refactor (domain folders, system sets, Bevy states for pause and challenges, FixedUpdate simulation, `crates/media` and `crates/sim`); its plan and progress are in `docs/refactor-v0.3-plan.md` on that branch. Work on it resumes in January (SD App #854).
- The repository stays public until 2027-01-01, then becomes private (SD App #852).
- Preview: `make serve` on `http://localhost:4173`. Trunk's server owns `dist/` and `target/wasm32-unknown-unknown`; `make web` uses `build/web` and `target/web`, so both can coexist.

## What the game has now

| Area | State | Where |
|---|---|---|
| Campaign | 3 worlds, 18 platform levels (8, 5, 5), 11 challenges named "Challenge"; each world closes with a level that combines its concepts | `levels/worlds.ron` |
| Nesting | Each card lists the earlier concepts it builds on (`builds_on:`), shown on the card and in the journal; later levels reuse earlier mechanics | `ConceptCard::builds_on` in `src/level.rs`, `Campaign::builds_on` in `src/campaign.rs`, [Design: Nesting](design.md#nesting) |
| Menu screens | Simplified title (start/continue and settings; new game when a save exists), five-slide presentation in the new-game flow, route map from pause, settings (sound, language) | `src/title.rs`, `src/intro.rs`, `src/route.rs`, `src/settings_menu.rs` |
| Development mode | F2 or `?dev=1`: DEV panel and `[` `]` N keys to change or solve a level; route map opens every level | `src/dev.rs`, `Settings::dev` in `src/save.rs` |
| Modes | Platform, rotating-angle aim, emotional/rational perspective shift, timed virtue selection, word search, sorting and voting in the campaign | `src/level.rs` (`Mode`), `src/minigame.rs`, `src/aim.rs`, `src/planes.rs`, `src/sort.rs`, `src/vote.rs`, `src/words.rs`, `src/values.rs` |
| Level rules | `jump` (levels 6, 8), `rising` (levels 9, 10, 11, 13), `time_limit` (levels 16, 18) | `src/level.rs` (`Rules`), `src/player.rs` (`Physics`), `src/hazards.rs` |
| Effects | Stars can be collected once per level as saved insight fragments; the player gets a toast and a count on the concept card | `src/effects.rs`, `Progress::collectibles` in `src/campaign.rs` |
| SHIFT | Optional in level 2 by design; required in every other platform level | `SHIFT_OPTIONAL` in `src/sim_tests.rs` |
| Steelman | Unlocked in level 12; required in levels 13, 17 and 18; STEEL touch button | `NEEDS_STEELMAN` in `src/sim_tests.rs`, `src/controls.rs` |
| Touch | Every screen has buttons: title, settings, card, journal, questions, challenges; texts marked `KeyHint` hide on a touch screen (`TouchFirst`) | `src/ui_kit.rs` |
| Profile questions | Name and city use a native HTML input on web so mobile keyboards open; settings includes a test sound button | `src/prompt.rs`, `src/audio.rs`, `src/settings_menu.rs` |
| Pause | A visible pause button and Escape open settings and navigation without closing the current screen | `src/pause.rs` |
| Sharing | Not exposed in the current concept card | `src/card.rs` |
| Language | Spanish default, browser language for English/German, saved choice wins | `src/i18n.rs` |
| Submission build | Path-free WebAssembly, zip in `build/` | `Makefile`, [Submission](submission.md) |

## How it was validated

- `make check` passes on `v0.2.1`: format, Clippy with warnings as errors and the tests. The solver plays every platform level; levels 13, 17 and 18 fail without the Steelman, and level 18 also needs SHIFT.
- The author played 0.2.1 on a real phone and on desktop, on our server and on the itch.io draft page, before making the page public (SD App #795, #796, #798, #846, #799).
- The itch.io cover and screenshots were captured from the deployed build in headless Chromium (SwiftShader WebGL).

## Remaining work

Planning lives in SD App (project "Paradigm Shift", `python3 <core>/scripts/sd_app_tasks.py list --project paradigm-shift`, where `<core>` is `~/Clients/ProtonSystems/core` on flex13 and `~/Projects/core` on the Mac mini). `TASKS.md` is gitignored and machine-local, so do not rely on it on another computer.

- **#852** Make the GitHub repository private after 2027-01-01 (the end of Game Off judging).
- **#854** Finish the 0.3 refactor in January: texts and levels as loaded assets, `crates/content`, `Reflect` on the remaining types, the pause split, a feel check at 30, 120 and 144 fps, and the 0.3.0 release.
- **#800** Native-speaker review of the German and Spanish texts (not done).
- **#813–#818, #847, #848** Continue the campaign redesign, values/weakness and profession branches, debate concepts, progressive word-search variants, persistent progression and a final questionnaire (see [Game structure](game-structure.md)).
- Recorded audio and hand-drawn art can replace the generated ones through `art::build_bank` and `audio::build_bank` (see `assets/README.md`).
- Native sound on WSL needs `sudo apt install libasound2-plugins`; it only affects `make run` in WSL, never the web build.
- The web WebAssembly is about 30 MB uncompressed (about 8 MB compressed). `make web` warns that `strip = true` removes the `target_features` section wasm-bindgen reads; consider stripping after `wasm-opt` instead, check whether `wasm-opt` runs, and trim Bevy features.

## Working on another computer

- Clone `git@github.com:danieluxury88/paradigm-shift.git`; `main` and the `v0.2.*` tags are pushed; clone it into `~/Projects/sites/paradigm-shift`.
- Install Rust with rustup (the `wasm32-unknown-unknown` target comes from `rust-toolchain.toml`), `cargo install --locked trunk`, and the native packages listed in the README's Development section.
- On macOS: `~/.cargo/bin` must be on the shell's `PATH` (Make 3.81 ignores the Makefile's export), and a minimal rustup profile needs `rustup component add rustfmt clippy`. Do not install Rust or LLVM with Homebrew on the Intel Mac mini: it builds them from source for hours. `make deploy` does not work from macOS yet: `/usr/bin/rsync` is openrsync, which rejects `--chmod=D2755,F644` (and ignores symbolic `--chmod`); deploy by hand instead, as `daniel`, after `SHARE_URL=https://paradigm-shift.seriousdesign.net make web`:

  ```sh
  D=/var/www/sites/paradigm-shift/public
  ssh vps-daniel "whoami && cp -a $D $D.previous.new && rm -rf $D.previous && mv $D.previous.new $D.previous"
  rsync -rlptz --no-owner --no-group --exclude '.trunk-lock' --exclude '.stage' --delete build/web/ vps-daniel:$D/
  ssh vps-daniel "chmod 2755 $D && chgrp webdev $D/* && ~/bin/sites-perms audit paradigm-shift"
  ```

  Then check that the site answers 200 and serves the same `*_bg.wasm` as `build/web`. To roll back: `ssh vps-daniel 'D=/var/www/sites/paradigm-shift; rm -rf $D/public && cp -a $D/public.previous $D/public'`. Proposed but not done: make the Makefile work on macOS (full `cargo` path, `chmod`/`chgrp` over ssh instead of `--chmod`).
- `make check` first (71 tests), then `make serve` for the preview on port 4173. On the Intel Mac mini the first `make check` takes about 20 minutes and the first `make web` about 13; later runs take 1.5 and 4–8 minutes. Run `make web` in the background.
- Writing texts: every text is in English, German and Spanish in `levels/*.ron`; the game's font has no emoji. Keep the sorting challenge balanced (both parties commit the same fallacies and make one fair argument each) and the vote without a right answer.
- Designing a platform level: `LEVEL=<id> cargo test --features dev check_one_level -- --ignored --nocapture` (see README "Adding a level").
- `make deploy` needs the `vps-daniel` SSH alias; on a machine without it, ask the author or deploy from the original one.
- Browser screenshots: the game needs WebGL, so headless Chromium must run with `--use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist`; seed `localStorage["paradigm-shift-save"]` (a RON save; `settings: (dev: true)` and `completed: [...]` help) to start at any level.
