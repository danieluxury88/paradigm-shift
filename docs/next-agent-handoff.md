# Next Agent Handoff

Where Paradigm Shift stands, what was verified and what remains for the next release.

Last verified: 2026-11-29

## Current snapshot

- Repository: `git@github.com:danieluxury88/paradigm-shift.git`, branch `main` (work directly on `main`: Core's branching mode for this project is `default`). Checked out on flex13 at `/home/daniel24/Projects/hackathons/paradigm-shift` and on the Mac mini at `~/Projects/hackathons/paradigm-shift`.
- Version `0.2.0-preview.7`, tagged and deployed: clearer, funnier challenge texts (the Cat Party and the Dog Party, four named residents, a fourth vote option, new examples on the cards of levels 8, 9 and 15) and a fix for a crash when changing level with the dev keys during a challenge. Earlier: `v0.2.0-preview.6` (18 platform levels with nested concepts, "Builds on"; it also contains preview.5: settings screen, key hints hidden on touch screens, version on the title). See `CHANGELOG.md`. The submission tag `v0.2.0` is reserved for the build the author validates and uploads.
- Version `0.2.0-preview.9` includes the mobile Web Audio activation control, native HTML name and city input, SVG favicon and `/llms.txt`, alongside the campaign and gameplay changes from preview.8. The real-phone audio and keyboard playthrough is still pending; `v0.2.0` remains reserved for the build validated and uploaded to itch.io.
- Version `0.2.0-preview.14` suppresses the landscape warning while the profile or feedback text field has focus, preventing the iPhone keyboard's viewport change from hiding the field.
- Version `0.2.0-preview.13` stops auto-focusing the pause feedback textarea; tap the field itself to open the iPhone keyboard. Audio was confirmed audible on iPhone 15 / iOS 27.2 with silent mode off. Web Audio remains subject to the iPhone silent-mode switch and WebKit background/resume behavior.
- Version `0.2.0-preview.12` replaces the pause button's font-dependent glyph with a high-contrast graphic icon, moves the smaller mobile control farther above the touch controls, centers profile prompt headings and supporting text, and keeps concept-card continue controls visible while the text scrolls.
- Version `0.2.0-preview.11` adds a localized pause-menu feedback form for anonymous bug reports and suggestions. The PHP receiver stores entries outside the public web root and is deployed only to SeriousDesign; it is excluded from the itch.io ZIP. Check the form on both the SeriousDesign site and itch.io when testing a release.
- Preview: `make serve` on `http://localhost:4173`. Trunk's server owns `dist/` and `target/wasm32-unknown-unknown`; `make web` uses `build/web` and `target/web`, so both can coexist (avoid editing sources while `make web` runs, or the server starts a rebuild that competes for CPU).
- `build/paradigm-shift-web.zip` is the deployment package; it contains `index.html`, one `.js`, one `.wasm`, `favicon.svg`, `llms.txt` and `ProtestGuerrilla-OFL.txt`. The preview has not been uploaded to itch.io or submitted to the jam.
- Version `0.2.0-preview.16` addresses the first community reports (mostly iPhone): scrolling on long challenges, cards, the route map and the journal; a fixed Vote button; selections shown in words because the interface font has no check mark; the Journal moved to the route map; the current level shown in the feedback form; a return to pause after sending; an About page; and a canvas that fits the dynamic viewport height.
- Version `0.2.0-preview.17` follows the second round of reports: answer buttons wrap inside the screen, challenge screens are compact below 740 logical pixels of height (`SHORT_SCREEN` in `src/minigame.rs`; mark texts with `FitText`), the About wordmark links to seriousdesign.net through a native `#about-link` overlay, and the profile field hides while paused. Still open from that round: rewards that feel pointless and an unreadable pickup effect (level 8, see SD App #847), and the unclear question of challenge c8 (content, SD App #815).
- Server: [Paradigm Shift](https://paradigm-shift.seriousdesign.net) serves preview.17 from `vps-daniel:/var/www/sites/paradigm-shift/public`, and `public.previous` holds preview.16. See the [deployment runbook](submission.md#our-own-server) for rollback.
- Source: `main` and the tags up to `v0.2.0-preview.17` are pushed. Community feedback is stored on the server in `/var/www/sites/paradigm-shift/var/feedback/entries.ndjson`.
- Validation: Chromium confirmed the separate prompts and submitted a suggestion to a local copy of the receiver. SD App #795 tracks feedback, keyboard and touch checks on a physical phone. SD App #848 tracks a proposed final questionnaire and in-game record of learning. The project continues under #665 independently of Game Off.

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

- `make check`: format and Clippy with warnings as errors pass; 78 tests pass and one design helper is ignored. Coverage includes the simplified title, aim and emotional/rational screen startup, the timed virtues selection round, the three-message sorting limit, route map, presentation, settings and campaign validation. The solver plays every platform level; levels 13, 17 and 18 fail without the Steelman.
- The current preview still needs a browser playthrough, including the opening aim, all thematic sorts and the emotional/rational challenge before vote.
- Not verified: play on a real phone. In headless Chromium, both ways of emulating a high-density screen (device pixel ratio 2) gave a canvas size inconsistent with the reported ratio, and taps then missed the buttons. This may be an emulation artifact, but it must be checked on a real phone before the submission: open the preview or the itch.io draft, and tap Continue on the title screen, the touch controls in a level, and a challenge button.

## Remaining work

Planning lives in SD App (project "Hackathons > Github Game Off 2026 - The Shift", `python3 <core>/scripts/sd_app_tasks.py list --project paradigm-shift`, where `<core>` is `~/Clients/ProtonSystems/core` on flex13 and `~/Projects/core` on the Mac mini); the umbrella task #665 stays open until the submission. `TASKS.md` is gitignored and machine-local, so do not rely on it on another computer.

Before submitting (2026-12-01 13:37 PST):

1. **#795 Real phone.** Play the whole campaign at https://paradigm-shift.seriousdesign.net (`?dev=1` reaches any level; `?dev=0` turns it off). If taps miss on a high-density phone, investigate the canvas size and the `Window` scale factor in Bevy's web backend before anything else.
2. **#796 Mobile-first layout, good on desktop.** Title, presentation, route map, HUD and on-screen controls, concept card, challenges. Check a 390 × 844 phone and a 1280 × 720 desktop after every change.
3. **#798 Difficulty.** The 1.4 jump of levels 6 and 8, the noise speed of levels 9, 10, 11 and 13, the countdowns of levels 16 (15 s) and 18 (25 s), and the sorting round's two allowed mistakes. The six new platform levels (5, 8, 11, 13, 15, 18) are proven solvable by the solver but still need a human playthrough.
4. **#799 Submission.** After the author has played the current build, run `SHARE_URL=<itch.io page> make web`, then upload and submit as described in [Submission](submission.md). Redeploy our server with `SHARE_URL=https://paradigm-shift.seriousdesign.net make web && make deploy` when the release is approved.

After the beta, or if time allows:

- **#800** Native-speaker review of the German and Spanish texts (not done).
- **#813–#818** Continue the campaign redesign, values/weakness and profession branches, debate concepts and progressive word-search variants (see [Game structure](game-structure.md)). The candidate-quality round, themed sorting rounds and reverse word-search progression are implemented locally; play them before closing those tasks. Citizen/profession profiles, full profession selection and immanentism remain unimplemented.
- **#797** Asset and sound expansion is intentionally deferred by the author.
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
