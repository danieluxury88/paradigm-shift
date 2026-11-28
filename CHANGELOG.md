# Changelog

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
