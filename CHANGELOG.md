# Changelog

## 0.2.1 - 2026-11-30

Asset round: the game gets its own look and a fuller sound.

- Pixel-art pictures painted in code (`src/draw.rs`): stone bricks for shared ground, stripes for the first lens and dots for the second (the lenses now differ by pattern, not only colour), loose straw that passes for stone until the other lens or its creaking gives it away, riveted steel, a pulsing goal glow and a five-pointed star.
- A player character with eyes and five poses (stand, two running frames, jump, fall) that faces where it walks and squashes and stretches on landing and jumping.
- Particle effects: dust on jumps and landings, a ring and sparks in the new lens's colour on SHIFT, a red puff when SHIFT or the Steelman is refused, a ring on respawn, sparkles for collected stars and the Steelman.
- Fuller music: each world's loop adds a chord pad, a kick, hi-hats and a short melody; the second lens answers the melody an eighth later and an octave up, with its own percussion, so SHIFT still crossfades the same song.
- New sounds for landing and for collecting a star; layered jump, SHIFT, fall and Steelman sounds.
- Particle textures from Kenney's Particle Pack (CC0): smoke for dust, a ring for SHIFT and a four-pointed star for sparkles, shrunk to 64 × 64 (11 KB in all).
- Third-party assets have a place: `assets/third-party/<pack>/`, listed in `assets/CREDITS.md` and embedded through `src/external.rs` (see `assets/README.md`). The license covers them in its section 3.

Published on itch.io at <https://danieluxury.itch.io/paradigm-shift> and submitted to GitHub Game Off 2026 (entry <https://itch.io/jam/game-off-2026/rate/5488747>) on 2026-11-30; the same build is served at <https://paradigm-shift.seriousdesign.net>. Validation: `make check` passes; the author played the itch.io page before making it public. The itch.io cover and screenshots were captured from this build.

## 0.2.0 - 2026-11-30

The Game Off 2026 submission build.

- Switching music on now plays it right away: from the pause menu (the fade ran on the paused game clock and stayed silent until Continue), and during a challenge reached without passing through a platform level first.
- License the code under MIT and reserve all rights to the game content and design (levels, texts, design documents, art, audio and name); see `LICENSE`.
- Level 18's climb differs from level 17's: three alternating steps, two of them needing a SHIFT in mid-air. The crossing that needs the Steelman is unchanged.

Validation: `make check` passes; the solver proves level 18 needs SHIFT and the Steelman and no single lens solves it. Real-phone play, layout and difficulty were checked by the author on preview.17 (SD App #795, #796, #798).

## 0.2.0-preview.17 - 2026-11-29

- Wrap long answer buttons inside the screen instead of letting them run past its edges (perspectives, virtues and other challenges).
- On short phone screens, hide the world line and shrink the challenge texts so the choices start on the first screen.
- Link the SeriousDesign wordmark on the About page to seriousdesign.net.
- Hide the name and city field while the pause menu is open, so pausing during the question no longer leaves the field over the menu.

Validation: `make check` passes (87 tests, one ignored); `make web` builds the 8.0 MB package. Chromium at 375×620 showed all four options of the perspectives challenge on one screen, the virtues options starting on the first screen, the About link laid over the wordmark, and no profile field over the pause menu during the city question. Real-iPhone play remains open in SD App #795.

## 0.2.0-preview.16 - 2026-11-29

- Add a pause-menu About page with SeriousDesign in Protest Guerrilla and the year.
- Make long challenge text scroll and keep Vote visible while listening to testimony. Fit the web canvas to the current viewport height.
- Show selections in the virtues and perspectives challenges in words, since the interface font has no check mark. Move the Journal button from each card to the route map, and show the selected concept first on phones.
- Identify the current level in the feedback form and return to pause with a confirmation after submitting.

Validation: `make check` passes (87 tests, one ignored); `make web` builds the 8.0 MB package. Chromium at 390×664 showed the fixed Vote footer, selections in words, the About page, the current level in the feedback form and the Journal from the route map. Deployed to `https://paradigm-shift.seriousdesign.net`; the game, favicon, `/llms.txt` and the font license return HTTP 200, the feedback endpoint returns 405 to GET, the live WASM checksum matches the build, `public.previous` holds preview.15 and `sites-perms audit paradigm-shift` is clean. Scrolling, the keyboard and the Safari toolbar on a physical iPhone remain open in SD App #795.

## 0.2.0-preview.15 - 2026-11-29

- Invite tips, concepts, mechanics, and challenge ideas for future versions through the anonymous feedback form. Bug reports have their own prompt.
- Save the current level and collected stars by stable ID, and migrate existing saves. Add the foundation for one-time rewards and paid unlocks.
- Add a standalone console prototype of the bridge encounter to compare fictional decisions and their consequences.

Validation: `make check` passed (87 tests, one ignored). The feedback form switched prompts in Chromium and saved a sample suggestion through a local copy of the production receiver. The live HTML, JavaScript and WebAssembly match the deployed build. The server preserved preview.14 as a rollback copy and passed the ownership audit. Touch and keyboard on a physical phone remain open in SD App #795.

## 0.2.0-preview.14 - 2026-11-29

- Keep the orientation warning from hiding the profile and feedback fields while either text field is focused, so the iPhone keyboard cannot trigger a false landscape state.

Validation: `make check` passes (82 tests, one ignored); `make web` builds the 8.0 MB package with no local paths in the WASM or JavaScript. Deployed to `https://paradigm-shift.seriousdesign.net`; the game, favicon and `/llms.txt` return HTTP 200, the feedback endpoint returns 405 to GET, 204 for an itch.io preflight and 403 for an untrusted origin. The live WASM checksum matches the build, `public.previous` retains preview.13, and `sites-perms audit paradigm-shift` reports no unexpected owners. Browser automation and real-iPhone keyboard entry were unavailable; verify both profile and feedback fields on the iPhone after deployment.

## 0.2.0-preview.13 - 2026-11-29

- Keep the pause-menu feedback field visible without forcing focus, so tapping the field itself opens the mobile keyboard.

Validation: `make check` passes (82 tests, one ignored); `make web` builds the 8.0 MB package with no local paths in the WASM or JavaScript. Deployed to `https://paradigm-shift.seriousdesign.net`; the game, favicon and `/llms.txt` return HTTP 200, the feedback endpoint returns 405 to GET, 204 for an itch.io preflight and 403 for an untrusted origin. The live WASM checksum matches the build, `public.previous` retains preview.12, and `sites-perms audit paradigm-shift` is clean. The feedback field now requires a direct tap to open the mobile keyboard; real-iPhone typing still needs confirmation.

## 0.2.0-preview.12 - 2026-11-29

- Replace the pause button's font-dependent glyph with a clear, high-contrast pause icon.
- Make the mobile pause control smaller and raise it to leave more separation from gameplay touch controls, including the Steelman button.
- Center the name and city prompt headings and supporting text across the available screen width.
- Keep the concept card's continue button in a fixed footer while the explanation scrolls above it.

Validation: `make check` passes (82 tests, one ignored), and `make web` builds the 8.0 MB package with no local paths in the WASM or JavaScript. Deployed to `https://paradigm-shift.seriousdesign.net`; the game, favicon and `/llms.txt` return HTTP 200, the feedback endpoint returns 405 to GET, allows the itch.io preflight (204) and rejects an untrusted origin (403). The live WASM checksum matches the build, `public.previous` retains the previous WASM checksum, and `sites-perms audit paradigm-shift` is clean. Real-device play remains to be checked.

## 0.2.0-preview.11 - 2026-11-29

- Add an optional, anonymous bug-report and suggestion form to the pause menu, available in the web build and localized in English, German and Spanish.
- Record feedback outside the public web directory with the game version, language, screen and level; omit the player's profile name, city, email and player ID.
- Deploy the PHP receiver only to the SeriousDesign server and exclude it from the itch.io web package; create the feedback storage directory during deployment.

Validation: `make check` passes (82 tests, one ignored); `feedback.php` passes PHP lint and local HTTP checks for allowed preflight, rejected origin and rejected payload. The production WASM package builds successfully. After deployment, the game returns 200, the PHP receiver executes and returns 405 to GET, and the configured itch.io preflight returns 204 while an untrusted origin returns 403. `sites-perms audit paradigm-shift` is clean. Real-phone play and feedback submission remain to be checked on a device.

## 0.2.0-preview.10 - 2026-11-29

- Make the concept card vertically scrollable so the continue button remains reachable on short screens and long cards.
- Move the campaign-square challenge directly after the echo chamber, and place the checkable-reasons challenge between the nearby-need and overlapping-ground levels.
- Connect the emotional/rational challenge and candidate-qualities round through one fictional bridge decision; keep the timed choice list to five or six shorter options and twenty seconds.
- Make the emotional/rational challenge ask the player to identify a human stake and a checkable fact before continuing; show visible choice numbers for keyboard play.
- Update the final reflection and the game-structure guide to distinguish the playable candidate round from future profession and weakness profiles.
- Update value selections in place, without rebuilding the challenge screen on each tap.
- Replace the labelled pause button with a compact icon above the phone's right-hand controls, away from the lives display.
- Give music and sound effects separate saved controls in Settings and the pause menu; muting music now sets its playback volume to zero immediately. M still toggles both.

## 0.2.0-preview.9 - 2026-11-29

- Add an explicit page-level audio activation control and retry Web Audio resumption after touch, keyboard input and returning to a visible tab.
- Use a native HTML input for web name and city questions so mobile browsers can open their virtual keyboard; synchronize it with the Bevy profile and confirmation flow.
- Hide keyboard-only card hints on touch screens, remove the share button from the concept card, and show a rotate-back prompt on portrait-first phones.
- Explain browser audio activation and mobile text input in the play and submission guides.
- Add a branded SVG favicon and publish the project guide as `/llms.txt`.
- Remove the unused sharing module and correct the sorting validator test so it exercises an actually unused group.

## 0.2.0-preview.8 - 2026-11-29

- Turn the values prototype into a reusable timed selection mode: each authored scenario defines a pool of desirable qualities and red flags, and each run samples and shuffles a configurable number of options for touch-friendly play.
- Add the candidate-qualities round before the vote, with civic virtues and warning signs in English, German and Spanish.
- Vary sorting choices by theme (two or three category buttons) and include appeal to authority in the final evidence round; no round has more than three messages.
- Add tests for variable mixed option lists, timed selection and campaign screen startup.
- Simplify the title menu: move language into Settings and keep the route map in the pause menu; remove standalone route and presentation choices from the title.
- Add a reusable emotional/rational perspective-shift challenge immediately before the vote, asking players to hear human stakes and then examine evidence while keeping both in view.
- Fix the opening aim challenge's duplicate Bevy `Node` bundle that panicked on entry; add screen-startup smoke tests and CI checks for native tests, Clippy, formatting and the WebAssembly target.
- Enforce a maximum of three messages per thematic sorting round in campaign validation.
- Add a rotating-angle shooting challenge as the first playable level, aiming toward the good.
- Split the campaign-message exercise into thematic sorting rounds of at most three messages.
- Make insight stars easier to collect with a one-tile pickup radius.
- The presentation now ends with Leibniz's question, set in Hanover, Germany, in 1714; the new opening aim challenge points toward the good, and reverse word searches expand the campaign to nine challenges.
- The campaign messages are grouped into four thematic sorting challenges with a maximum of three messages each. Category buttons vary by theme. Level 6's star saves an insight, gives immediate feedback, appears in the concept-card total and has a wider pickup radius.
- Advanced word searches can place words in all eight directions with reproducible layouts.
- The reusable values-selection mode now runs in the campaign before the vote; authored scenarios can define a different option pool and visible list range.
- Name and city questions now use a visible editable field: click or tap the field to type, then press Enter or the confirm button. The old empty-field browser prompt is removed.
- Settings now has a **Test sound** button that enables sound and plays an effect, making browser audio output easier to diagnose after a user gesture.
- Browser audio resumes WebAudio on the first user gesture so effects can play after the browser's autoplay gate.
- An in-game pause button and Escape open a menu to continue, adjust settings, return to the route map or title while preserving the current screen.
- The web page shows a branded loading screen while WebAssembly initializes, then reveals the game.
- Validation: `make check` passes (78 tests, one ignored); `SHARE_URL=https://paradigm-shift.seriousdesign.net make web` builds the 8.0 MB package with the favicon and `llms.txt`. Deployment returns HTTP 200, serves both public files, and the live WASM checksum matches the local build; `sites-perms audit paradigm-shift` exits 0. Real-phone audio, keyboard and orientation checks in Chrome Android remain pending; Safari on iPhone is an additional target. Firefox may report that `WEBGL_debug_renderer_info` is deprecated; the game does not request that extension directly.

## 0.2.0-preview.7 - 2026-11-28

Content:

- The campaign square (SD App #808): the two fictional candidacies are now the Cat Party and the Dog Party, with clearer and funnier messages (shaded benches turned into "a town asleep", the Cheese Festival or boredom, socks with sandals, a snoring candidate, the ducks). Two new messages from outside either party, an online comment (false dilemma) and a neighbour at the town meeting (fair argument): ten messages instead of eight. Both parties still commit the same fallacies and make one fair argument each.
- Ready to vote?: the voices are Rosa the ferry woman, Hugo the engineer, Lola from the island and Max the baker, each with a concrete detail (a goat, forty-two cracks, a grandmother's Tuesdays, cold croissants). A fourth option, "Decide at the next assembly", shows the cost of postponing.
- Clearer card examples: The shift uses Semmelweis and hand-washing instead of repeating level 1's astronomy, Signal and noise a phone call from a stadium ("gate four" heard as "four"), and The slippery slope a dog on the sofa.

Fixes:

- Changing level with the development keys (`[` / `]`) while a challenge was open could crash the game: the challenge's systems checked their mode once per frame, so a level change in the middle of the frame reached the rest of them. Each system now checks the mode itself.

Validation: `make check` passes (71 tests). Both challenges were checked in Spanish in the browser (ten messages with their full quotes, four voices, the fourth option and its result), and the dev keys now cross the word search without a crash. The new texts have not been reviewed by native German and Spanish speakers yet (SD App #800).

## 0.2.0-preview.6 - 2026-11-28

Gameplay:

- Eighteen platform levels instead of twelve (8, 5 and 5 per world), and concepts that nest: each concept leaves a mechanic that comes back later combined with others, and each world closes with a level that combines what it taught (SD App #807).
- Six new levels: What fits (confirmation bias), The shift (paradigm shift, closing world 1), The echo chamber, Thinking together (dialogue, closing world 2), The slippery slope and Overlapping ground (overlapping consensus, closing world 3), in English, German and Spanish.
- Worlds 2 and 3 no longer copy world 1's maps: The silent reply alternates the views over straw while the noise rises, A fair reading is level 4's false dilemma mirrored over straw, and The borrowed answer is level 1's crossing seen from the other bank.
- The concept card and the journal name the earlier concepts a level builds on ("Builds on: Straw man · False dilemma"). The challenges do too.
- The Steelman is now needed in three levels (13, 17 and 18). Worlds 2 and 3 have one more life each (5 and 4), since they are longer.
- The name is asked before level 6 (the unfitting star), the clock starts at level 9, the Steelman at level 12 and the city question at level 14: the same levels as before, renumbered. Level files are renumbered to follow the play order, so a saved game from an earlier preview loses its solved levels.

Development:

- `builds_on:` in a level's card lists earlier levels by id; the campaign refuses a level that names a later one or an unknown one.
- `LEVEL=<id> cargo test --features dev check_one_level -- --ignored --nocapture` reports whether one level has a route in one lens, with SHIFT and with the Steelman, and replays it: the loop used to design the new maps.

Validation: `make check` passes (71 tests and the ignored design helper). The solver finds a route for every platform level and replays it in the headless app; no level except level 2 can be finished in one lens; levels 13, 17 and 18 cannot be finished without the Steelman; the campaign rejects a `builds_on` that names a later or unknown level. The six new levels have not been played by a person yet.

## 0.2.0-preview.5 - 2026-11-28

Gameplay:

- Added a settings screen, opened from the title (button or S): sound on / off and language as large buttons, so a phone can change them without a keyboard. ESC, BACKSPACE or "back" return to the title (SD App #802).
- Texts that name keyboard keys (the HUD's "[L] language · [M] sound", the title's ENTER / [L] / [R] lines) are hidden on a touch screen: a phone has no M key, and it mutes from the settings screen instead. A browser with touch points starts without them; any touch hides them and any key press shows them again (SD App #801).
- The title screen shows the game's version at the bottom, so a tester can tell which build is running (SD App #803).

Development:

- Built and deployed from the Mac mini (macOS 15, Intel). macOS ships GNU Make 3.81, which runs simple recipe lines without a shell and so ignores the Makefile's `PATH` export: `~/.cargo/bin` must be on the shell's own `PATH` (see the README's Development section). macOS 15's `/usr/bin/rsync` is openrsync: it rejects `make deploy`'s `--chmod=D2755,F644` and silently ignores symbolic `--chmod`, so this deploy was done by hand (backup, rsync without `--chmod`, then `chmod 2755` on `public` and `chgrp webdev` on its files as `daniel`); `make deploy` still needs a fix to work from macOS.

Validation: `make check` passes (70 tests; new simulation tests cover the settings screen's sound button and return to the title, and hiding key hints on a touch screen).

## 0.2.0-preview.4 - 2026-11-28

Gameplay:

- A new game opens with a short presentation: four slides on the premise, with a strip of tiles that alternates between the two lenses. The title's "intro" button (or I) replays it.
- Added the route map, opened from the title (button or R) once a level is solved: every world and level in order, with solved, next and unreached levels marked. Solved levels and the next one can be replayed from it.
- Added a development mode for testing, off by default and remembered: F2, or `?dev=1` in the web address, turns it on. It adds a DEV panel and keys to go to the previous or next level or solve the current one, and opens every level on the route map. The old N shortcut of debug builds is now part of it.

Validation: `make check` passes (68 tests; new simulation tests cover changing and solving levels in development mode, the route map's reachable levels and replay, and the presentation's two endings). The web preview was checked in headless Chromium with software WebGL: the title, presentation and route map in a 390 × 844 phone viewport, and the DEV panel in a level and on a concept card on a 1280 × 720 desktop viewport. A real phone is still unverified.


## 0.2.0-preview.3 - 2026-11-28

Gameplay:

- Added three challenge modes between the platform levels: a word search after level 3 (Map and territory), a sorting round of fictional campaign messages after level 9 (The campaign square, where SHIFT reveals the full quote) and a vote after level 12 (Ready to vote?). Challenges are named "Challenge" instead of numbered, so the platform levels keep their numbers.
- Levels can change their own rules: level 5 jumps about 40% farther across a new six-tile pit, with two lens gates after it; level 7's noise rises from the bottom; level 11 has a 15-second countdown. The ordinary jump is unchanged everywhere else.
- Level 12 now needs both SHIFT and the Steelman; the Steelman has an on-screen STEEL button.
- Level 2's hint now says that either view's stairway crosses the pit and SHIFT shows the other one (English, German, Spanish).
- Level 5 shows a twinkling star, the first presentation-only level effect.
- The concept card has continue, journal and share buttons; the last card says more worlds are coming. Sharing copies a short text and opens the phone's share sheet where the browser offers it; it never includes the player's name or city.
- Every screen works by touch: title (start, continue, new game, language), journal, the name and city questions (the browser's text box opens the phone keyboard) and the challenges. On-screen controls are easier to see, and the level hint no longer overlaps them.
- Spanish is the default language; a first visit uses English or German when the browser asks for them.
- Reviewed every `{name}` / `{city}` text with both a typed answer and the neutral fallback: three German sentences were rewritten so the fallback ("die reisende Person", "deiner Stadt") stays grammatical and no sentence assumes the player's gender.

Development:

- The solver models each level's rules, the time-based hazards and the Steelman, and the tests prove that level 12 cannot be finished without the Steelman. Level 2 is the only level intentionally solvable without SHIFT.
- `make web` builds into its own folders, removes absolute local paths from the WebAssembly and checks that none is left.
- New documents: [Submission](docs/submission.md); architecture, design, README and learning guide updated.

Validation: `make check` passes (62 tests). The web preview was checked in headless Chromium with software WebGL, on a 1280 × 720 desktop viewport and a 390 × 844 phone viewport at device pixel ratio 1 (levels 2, 5 and 12 and the three challenges). The word search was played with a mouse drag, two mouse clicks and two touch taps; the sorting and voting challenges were played through to the concept card. Emulated high-density screens gave inconsistent canvas sizes in that browser, so touch on a real phone (device pixel ratio 2–3) is still unverified. The German and Spanish texts have not been reviewed by native speakers.

## 0.2.0-preview.2 - 2026-11-28

- Added a large touch and mouse retry button to the out-of-lives screen; keyboard retry remains available with Enter.
- Kept the current world rules for what progress is lost when lives run out.

## 0.2.0-preview.1 - 2026-11-28

- Added on-screen platform controls for touch and mouse, while keeping keyboard input available.
- Added responsive camera framing so the full platform map fits the game window.
- Fixed the web startup panic caused by registering Bevy's button plugin twice.
- Added a localized title introduction and a large Start/Continue button for touch.
- Added gameplay architecture and first-playable-slice proposals for the next stage.
- Set the local web preview to port 4173 and disabled browser gestures over the game canvas.

This preview has been checked in a desktop browser and a mobile viewport simulation. It still needs a real-phone playthrough.
