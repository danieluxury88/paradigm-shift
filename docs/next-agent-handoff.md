# Next Agent Handoff

Where Paradigm Shift stands, what was verified and what remains before and after the Game Off submission.

Last verified: 2026-11-28

## Current snapshot

- Repository: `git@github.com:danieluxury88/paradigm-shift.git`, branch `main` (work directly on `main`: Core's branching mode for this project is `default`). Checked out on flex13 at `/home/daniel24/Projects/hackathons/paradigm-shift` and on the Mac mini at `~/Projects/hackathons/paradigm-shift`. `main` and the tags are pushed.
- Version `0.2.0-preview.7`, tagged and deployed: clearer, funnier challenge texts (the Cat Party and the Dog Party, four named residents, a fourth vote option, new examples on the cards of levels 8, 9 and 15) and a fix for a crash when changing level with the dev keys during a challenge. Earlier: `v0.2.0-preview.6` (18 platform levels with nested concepts, "Builds on"; it also contains preview.5: settings screen, key hints hidden on touch screens, version on the title). See `CHANGELOG.md`. The submission tag `v0.2.0` is reserved for the build the author validates and uploads.
- Waiting for the author's validation (SD App tasks `in_progress`, close them only when the author confirms): #801 key hints on touch, #802 settings screen, #803 version on the title, #807 nested levels, #808 challenge texts. Each `CHANGELOG.md` entry says what to check.
- Preview: `make serve` on `http://localhost:4173`. Trunk's server owns `dist/` and `target/wasm32-unknown-unknown`; `make web` uses `build/web` and `target/web`, so both can coexist (avoid editing sources while `make web` runs, or the server starts a rebuild that competes for CPU).
- Submission package: `build/paradigm-shift-web.zip` (about 8 MB; `index.html`, one `.js`, one `.wasm`) is rebuilt by every `make web`; the last one is preview.7 with `SHARE_URL=https://paradigm-shift.seriousdesign.net`, checked for absolute paths (`grep -c /Users build/web/*.js build/web/*.html` gives 0). Rebuild it with the itch.io address as `SHARE_URL` once that page exists. Nothing has been uploaded to itch.io.
- Server: live at https://paradigm-shift.seriousdesign.net (Apache vhost with HTTPS, compressed wasm, long cache for hashed files). It serves the `make web` build from `vps-daniel:/var/www/sites/paradigm-shift/public` (`make deploy`; see [Submission](submission.md#our-own-server)); `public.previous` holds the version before the last deploy (now preview.6). Last deploy: preview.7 from the Mac mini on 2026-11-28, `sites-perms audit` clean.
- Bevy 0.20.1. Game Off closes 2026-12-01 13:37 PST. SD App task #665 stays open until the submission is made.

## What the game has now

| Area | State | Where |
|---|---|---|
| Campaign | 3 worlds, 18 platform levels (8, 5, 5), 3 challenges named "Challenge"; each world closes with a level that combines its concepts | `levels/worlds.ron` |
| Nesting | Each card lists the earlier concepts it builds on (`builds_on:`), shown on the card and in the journal; later levels reuse earlier mechanics | `ConceptCard::builds_on` in `src/level.rs`, `Campaign::builds_on` in `src/campaign.rs`, [Design: Nesting](design.md#nesting) |
| Menu screens | Title (with the version), four-slide presentation on a new game, route map that replays reached levels, settings (sound, language) | `src/title.rs`, `src/intro.rs`, `src/route.rs`, `src/settings_menu.rs` |
| Development mode | F2 or `?dev=1`: DEV panel and `[` `]` N keys to change or solve a level; route map opens every level | `src/dev.rs`, `Settings::dev` in `src/save.rs` |
| Modes | Platform, word search, sorting, voting; one plugin each, a shared frame | `src/level.rs` (`Mode`), `src/minigame.rs`, `src/sort.rs`, `src/vote.rs`, `src/words.rs` |
| Level rules | `jump` (levels 6, 8), `rising` (levels 9, 10, 11, 13), `time_limit` (levels 16, 18) | `src/level.rs` (`Rules`), `src/player.rs` (`Physics`), `src/hazards.rs` |
| Effects | Presentation-only decorations (the star in levels 6 and 8) | `src/effects.rs` |
| SHIFT | Optional in level 2 by design; required in every other platform level | `SHIFT_OPTIONAL` in `src/sim_tests.rs` |
| Steelman | Unlocked in level 12; required in levels 13, 17 and 18; STEEL touch button | `NEEDS_STEELMAN` in `src/sim_tests.rs`, `src/controls.rs` |
| Touch | Every screen has buttons: title, settings, card, journal, questions, challenges; texts marked `KeyHint` hide on a touch screen (`TouchFirst`) | `src/ui_kit.rs` |
| Sharing | Concept card: clipboard plus share sheet; link from `SHARE_URL` at build time | `src/share.rs` |
| Language | Spanish default, browser language for English/German, saved choice wins | `src/i18n.rs` |
| Submission build | Path-free WebAssembly, zip in `build/` | `Makefile`, [Submission](submission.md) |

## How it was validated

- `make check`: format, clippy with warnings as errors, 71 tests (dev mode, route map, presentation, settings screen and `builds_on` validation included; plus the ignored `check_one_level` design helper). The solver plays every platform level with its rules; the replay runs in the headless app; levels 13, 17 and 18 fail without the Steelman; the challenges are won through simulated input; the noise and countdown send the player back.
- Web preview in headless Chromium with software WebGL (SwiftShader): desktop 1280 × 720 and phone viewport 390 × 844 at device pixel ratio 1, for levels 2, 5 and 12 and the three challenges.
- Not verified: play on a real phone. In headless Chromium, both ways of emulating a high-density screen (device pixel ratio 2) gave a canvas size inconsistent with the reported ratio, and taps then missed the buttons. This may be an emulation artifact, but it must be checked on a real phone before the submission: open the preview or the itch.io draft, and tap Continue on the title screen, the touch controls in a level, and a challenge button.

## Remaining work

Planning lives in SD App (project "Hackathons > Github Game Off 2026 - The Shift", `python3 <core>/scripts/sd_app_tasks.py list --project paradigm-shift`, where `<core>` is `~/Clients/ProtonSystems/core` on flex13 and `~/Projects/core` on the Mac mini); the umbrella task #665 stays open until the submission. `TASKS.md` is gitignored and machine-local, so do not rely on it on another computer.

Before submitting (2026-12-01 13:37 PST):

1. **#795 Real phone.** Play the whole campaign at https://paradigm-shift.seriousdesign.net (`?dev=1` reaches any level; `?dev=0` turns it off). If taps miss on a high-density phone, investigate the canvas size and the `Window` scale factor in Bevy's web backend before anything else.
2. **#796 Mobile-first layout, good on desktop.** Title, presentation, route map, HUD and on-screen controls, concept card, challenges. Check a 390 × 844 phone and a 1280 × 720 desktop after every change.
3. **#797 Assets and sound.** Tile and player art, the goal and effects, richer music and sound effects (`src/synth.rs`, `src/audio.rs`; README "Sound" explains how to switch to recorded files).
4. **#798 Difficulty.** The 1.4 jump of levels 6 and 8, the noise speed of levels 9, 10, 11 and 13, the countdowns of levels 16 (15 s) and 18 (25 s), the sorting round's two allowed mistakes. The six new levels (5, 8, 11, 13, 15, 18) are proven solvable by the solver but not yet played by a person.
5. **#799 Submission.** `SHARE_URL=<itch.io page> make web`, check and upload as described in [Submission](submission.md); the author uploads and submits. Redeploy our server with `SHARE_URL=https://paradigm-shift.seriousdesign.net make web && make deploy`.

After the jam, or if time allows:

- **#800** Native-speaker review of the German and Spanish texts (not done).
- More challenge modes from the catalogue (hangman, crossword, classifying virtues and flaws) when a level needs them; sharing a challenge so a friend plays the same one.
- Native sound on WSL needs `sudo apt install libasound2-plugins`; it only affects `make run` in WSL, never the web build.
- The web WebAssembly is about 30 MB uncompressed (about 8 MB compressed). `make web` warns that `strip = true` removes the `target_features` section wasm-bindgen reads; consider stripping after `wasm-opt` instead, check whether `wasm-opt` runs, and trim Bevy features.

## Working on another computer

- Clone `git@github.com:danieluxury88/paradigm-shift.git`; `main` and the `v0.2.0-preview.*` tags are pushed.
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
