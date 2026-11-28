# Next Agent Handoff

Where Paradigm Shift stands, what was verified and what remains before and after the Game Off submission.

Last verified: 2026-11-28

## Current snapshot

- Repository: `/home/daniel24/Projects/hackathons/paradigm-shift`, branch `main`. `main` and the tags are pushed to GitHub.
- Version `0.2.0-preview.4`, tagged `v0.2.0-preview.4` (presentation, route map, development mode); `v0.2.0-preview.3` is the previous stage. The submission tag `v0.2.0` is reserved for the build the author validates and uploads.
- Preview: `make serve` on `http://localhost:4173`. Trunk's server owns `dist/` and `target/wasm32-unknown-unknown`; `make web` uses `build/web` and `target/web`, so both can coexist (avoid editing sources while `make web` runs, or the server starts a rebuild that competes for CPU).
- Submission package: `build/paradigm-shift-web.zip` (7.8 MB; `index.html`, one `.js`, one `.wasm`) was built with `make web` from the `v0.2.0-preview.3` code (rebuild it for preview 4), without `SHARE_URL`, and smoke-tested by serving `build/web` locally (title, level 5 on desktop, the sorting challenge in a phone viewport). No `/home/` path is left in it. Rebuild it with `SHARE_URL` once the itch.io address exists. Nothing has been uploaded.
- Server: live at https://paradigm-shift.seriousdesign.net (Apache vhost with HTTPS, compressed wasm, long cache for hashed files). It serves the `make web` build from `vps-daniel:/var/www/sites/paradigm-shift/public` (`make deploy`; see [Submission](submission.md#our-own-server)).
- Bevy 0.20.1. Game Off closes 2026-12-01 13:37 PST. SD App task #665 stays open until the submission is made.

## What the game has now

| Area | State | Where |
|---|---|---|
| Campaign | 3 worlds, 12 platform levels, 3 challenges named "Challenge" | `levels/worlds.ron` |
| Menu screens | Title, four-slide presentation on a new game, route map that replays reached levels | `src/title.rs`, `src/intro.rs`, `src/route.rs` |
| Development mode | F2 or `?dev=1`: DEV panel and `[` `]` N keys to change or solve a level; route map opens every level | `src/dev.rs`, `Settings::dev` in `src/save.rs` |
| Modes | Platform, word search, sorting, voting; one plugin each, a shared frame | `src/level.rs` (`Mode`), `src/minigame.rs`, `src/sort.rs`, `src/vote.rs`, `src/words.rs` |
| Level rules | `jump` (level 5), `rising` (level 7), `time_limit` (level 11) | `src/level.rs` (`Rules`), `src/player.rs` (`Physics`), `src/hazards.rs` |
| Effects | Presentation-only decorations (level 5's star) | `src/effects.rs` |
| SHIFT | Optional in level 2 by design; required in every other platform level | `SHIFT_OPTIONAL` in `src/sim_tests.rs` |
| Steelman | Required in level 12; STEEL touch button | `NEEDS_STEELMAN` in `src/sim_tests.rs`, `src/controls.rs` |
| Touch | Every screen has buttons: title, card, journal, questions, challenges | `src/ui_kit.rs` |
| Sharing | Concept card: clipboard plus share sheet; link from `SHARE_URL` at build time | `src/share.rs` |
| Language | Spanish default, browser language for English/German, saved choice wins | `src/i18n.rs` |
| Submission build | Path-free WebAssembly, zip in `build/` | `Makefile`, [Submission](submission.md) |

## How it was validated

- `make check`: format, clippy with warnings as errors, 68 tests (dev mode, route map and presentation included). The solver plays every platform level with its rules; the replay runs in the headless app; level 12 fails without the Steelman; the challenges are won through simulated input; the noise and countdown send the player back.
- Web preview in headless Chromium with software WebGL (SwiftShader): desktop 1280 × 720 and phone viewport 390 × 844 at device pixel ratio 1, for levels 2, 5 and 12 and the three challenges.
- Not verified: play on a real phone. In headless Chromium, both ways of emulating a high-density screen (device pixel ratio 2) gave a canvas size inconsistent with the reported ratio, and taps then missed the buttons. This may be an emulation artifact, but it must be checked on a real phone before the submission: open the preview or the itch.io draft, and tap Continue on the title screen, the touch controls in a level, and a challenge button.

## Remaining work

Planning lives in SD App (project "Hackathons > Github Game Off 2026 - The Shift", `python3 ~/Clients/ProtonSystems/core/scripts/sd_app_tasks.py list --project paradigm-shift`); the umbrella task #665 stays open until the submission. `TASKS.md` is gitignored and machine-local, so do not rely on it on another computer.

Before submitting (2026-12-01 13:37 PST):

1. **#795 Real phone.** Play the whole campaign at https://paradigm-shift.seriousdesign.net (`?dev=1` reaches any level; `?dev=0` turns it off). If taps miss on a high-density phone, investigate the canvas size and the `Window` scale factor in Bevy's web backend before anything else.
2. **#796 Mobile-first layout, good on desktop.** Title, presentation, route map, HUD and on-screen controls, concept card, challenges. Check a 390 × 844 phone and a 1280 × 720 desktop after every change.
3. **#797 Assets and sound.** Tile and player art, the goal and effects, richer music and sound effects (`src/synth.rs`, `src/audio.rs`; README "Sound" explains how to switch to recorded files).
4. **#798 Difficulty.** Level 5's 1.4 jump, level 7's noise speed, level 11's 15 seconds, the sorting round's two allowed mistakes.
5. **#799 Submission.** `SHARE_URL=<itch.io page> make web`, check and upload as described in [Submission](submission.md); the author uploads and submits. Redeploy our server with `SHARE_URL=https://paradigm-shift.seriousdesign.net make web && make deploy`.

After the jam, or if time allows:

- **#800** Native-speaker review of the German and Spanish texts (not done).
- More challenge modes from the catalogue (hangman, crossword, classifying virtues and flaws) when a level needs them; sharing a challenge so a friend plays the same one.
- Native sound on WSL needs `sudo apt install libasound2-plugins`; it only affects `make run` in WSL, never the web build.
- The web WebAssembly is about 30 MB uncompressed (about 8 MB compressed). `make web` warns that `strip = true` removes the `target_features` section wasm-bindgen reads; consider stripping after `wasm-opt` instead, check whether `wasm-opt` runs, and trim Bevy features.

## Working on another computer

- Clone `git@github.com:danieluxury88/paradigm-shift.git`; `main` and the `v0.2.0-preview.*` tags are pushed.
- Install Rust with rustup (the `wasm32-unknown-unknown` target comes from `rust-toolchain.toml`), `cargo install --locked trunk`, and the native packages listed in the README's Development section.
- `make check` first (68 tests), then `make serve` for the preview on port 4173. The first web build takes about 20 minutes.
- `make deploy` needs the `vps-daniel` SSH alias; on a machine without it, ask the author or deploy from the original one.
- Browser screenshots: the game needs WebGL, so headless Chromium must run with `--use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist`; seed `localStorage["paradigm-shift-save"]` (a RON save; `settings: (dev: true)` and `completed: [...]` help) to start at any level.
