# Next Agent Handoff

Where Paradigm Shift stands, what was verified and what remains before and after the Game Off submission.

Last verified: 2026-11-28

## Current snapshot

- Repository: `/home/daniel24/Projects/hackathons/paradigm-shift`, branch `main`. Nothing has been pushed; local `main` is ahead of `origin/main`.
- Version `0.2.0-preview.4`, tagged `v0.2.0-preview.4` (presentation, route map, development mode); `v0.2.0-preview.3` is the previous stage. The submission tag `v0.2.0` is reserved for the build the author validates and uploads.
- Preview: `make serve` on `http://localhost:4173`. Trunk's server owns `dist/` and `target/wasm32-unknown-unknown`; `make web` uses `build/web` and `target/web`, so both can coexist (avoid editing sources while `make web` runs, or the server starts a rebuild that competes for CPU).
- Submission package: `build/paradigm-shift-web.zip` (7.8 MB; `index.html`, one `.js`, one `.wasm`) was built with `make web` from the `v0.2.0-preview.3` code (rebuild it for preview 4), without `SHARE_URL`, and smoke-tested by serving `build/web` locally (title, level 5 on desktop, the sorting challenge in a phone viewport). No `/home/` path is left in it. Rebuild it with `SHARE_URL` once the itch.io address exists. Nothing has been uploaded.
- Server: https://paradigm-shift.seriousdesign.net serves the `make web` build from `vps-daniel:/var/www/sites/paradigm-shift/public` (`make deploy`; see [Submission](submission.md#our-own-server)).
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

Before submitting:

1. Play the whole campaign on a real phone and a desktop browser (see above). If taps miss on a high-density phone, investigate the canvas size and `Window` scale factor in Bevy's web backend before anything else.
2. Use development mode (`?dev=1`) on the phone to reach any level quickly; turn it off with `?dev=0` before sharing the link.
3. Build with `SHARE_URL=... make web`, check and upload as described in [Submission](submission.md); the author uploads and submits.

After the jam, or if time allows:

- Native-speaker review of the German and Spanish texts (not done).
- Real playtests of difficulty: level 5's 1.4 jump, level 7's noise speed, level 11's 15 seconds, the sorting round's two allowed mistakes.
- More challenge modes from the catalogue (hangman, crossword, classifying virtues and flaws) when a level needs them; sharing a challenge so a friend plays the same one.
- Native sound on WSL needs `sudo apt install libasound2-plugins`; it only affects `make run` in WSL, never the web build, so it is not needed for the submission.
- The web WebAssembly is about 30 MB uncompressed (about 8 MB zipped). `make web` warns that `strip = true` removes the `target_features` section wasm-bindgen reads; consider stripping after `wasm-opt` instead, check whether `wasm-opt` runs, and trim Bevy features.
