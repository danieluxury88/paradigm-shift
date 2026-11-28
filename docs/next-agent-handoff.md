# Next Agent Handoff

Implementation brief for the next gameplay increment in Paradigm Shift.

Last verified: 2026-11-28

## Current snapshot

- Repository: `/home/daniel24/Projects/hackathons/paradigm-shift`, branch `main`.
- Preview: `http://localhost:4173` (the local Trunk server is already running).
- Latest playable tag: `v0.2.0-preview.2` at commit `366d963`.
- The worktree was clean at that snapshot. Local `main` is two commits ahead of `origin/main`; neither commit has been pushed.
- The current Bevy version is 0.20.1. The project is a data-driven platformer; it does not yet have a generic challenge runner or multiple minigame modes.
- SD App task #665, “Game Off 2026: concept and playable prototype for the SHIFT theme”, remains open. The Game Off submission deadline is 2026-12-01 13:37 PST.

## Next assignment: make the later jump feel like an escalation

The player asked to keep level 2 approachable even if it can be completed without SHIFT, then make a later, similar level ask for a longer jump. Use level 5, “The unfitting star”, as that follow-up.

1. Keep level 2 as a low-pressure introduction. Do not make SHIFT mandatory there just to satisfy the old test expectation.
2. Correct level 2's hint in English, German and Spanish: it currently says no single lens crosses the pit and instructs an in-air SHIFT, while the solver confirms the level is completable without SHIFT. Describe SHIFT as an optional alternate route if the final map still permits that.
3. Make level 5's jump travel farther than level 2's, so the escalation is perceptible in play. Prefer a per-level jump parameter with the current jump as its default; do not raise the global jump strength and accidentally retune every level.
4. Tune level 5's map around the longer jump while preserving its “anomaly” story and its two-perspective mechanic. SHIFT may be useful, but is not a requirement unless the authored route clearly benefits from it.
5. Keep touch play first: the existing mobile Jump control is a tap action, so the longer jump must not depend on a keyboard-only input or an unimplemented hold gesture.

### Acceptance criteria

- Level 2 remains completable without SHIFT, and its three language hints no longer claim otherwise.
- Level 5 has a visibly longer jump than level 2, with a fair landing area and a readable reason to try the new route.
- The ordinary jump remains unchanged in levels that do not opt into the new value.
- All campaign levels remain solvable with the game's solver and simulation; level 5's actual SHIFT requirement, if any, is reflected accurately in the single-lens expectation.
- The level works with keyboard and with the on-screen controls at a phone viewport.
- Update the gameplay/design documentation and `CHANGELOG.md`; bump the next preview version, build the web preview on port 4173, and tag the playable stage after validation.

## Code map and Bevy constraints

| Concern | Existing code | Guidance |
|---|---|---|
| Level content | [`levels/02-inside-and-outside.ron`](../levels/02-inside-and-outside.ron), [`levels/05-the-unfitting-star.ron`](../levels/05-the-unfitting-star.ron) | Maps and localized narrative live in RON files. The level 5 map currently mirrors level 2's obstacle pattern. |
| Level data | [`src/level.rs`](../src/level.rs) | `LevelData` currently has title, hint, lens names, map and concept card; there is no per-level physics setting yet. |
| Active campaign level | [`src/campaign.rs`](../src/campaign.rs) | `Current` exposes the active level and its `LevelData`. Keep authored settings attached to the current level rather than adding a world-wide mutable setting. |
| Jump physics | [`src/player.rs`](../src/player.rs) | `JUMP_SPEED`, `GRAVITY` and `RUN_SPEED` are global constants. `step` is pure and is shared by gameplay and simulation. |
| Touch and keyboard | [`src/controls.rs`](../src/controls.rs) | Device input becomes `PlatformActions`; Jump is currently edge-triggered. Do not make this task require holding a key. |
| Solvability | [`src/solver.rs`](../src/solver.rs), [`src/sim_tests.rs`](../src/sim_tests.rs) | Solver calls the same `player::step` as gameplay. `KNOWN_SINGLE_LENS` currently lists levels 2, 5 and 12; update it only to match the authored map and design intent. |
| Version and local preview | [`Cargo.toml`](../Cargo.toml), [`CHANGELOG.md`](../CHANGELOG.md), [`Makefile`](../Makefile) | Keep the fixed preview port 4173. Build once at a time because Trunk shares the WASM target and distribution directories with its running server. |

The main learning goal is to follow one level setting through Bevy's data and resource flow: parse it with `LevelData`, make it available to the movement system, and ensure the headless solver receives the same physics. Avoid a general modifier framework until a second real use case needs it.

## Remaining project work

These are separate from the next assignment; do not silently expand its scope to all of them.

- Redesign level 12, which is still listed as completable without SHIFT.
- Design a level that needs the Steelman gadget; it is currently only a shortcut.
- Review the `{name}` / `{city}` copy and obtain native-speaker review of German and Spanish UI text.
- Check native WSL audio if that environment is part of the final validation; it needs `libasound2-plugins` installed.
- Strip absolute local paths from the WASM build with `--remap-path-prefix`.
- Produce and upload `build/paradigm-shift-web.zip` to itch.io, then submit before the Game Off deadline.

## How to continue

1. Read this handoff, [`docs/gameplay-architecture.md`](gameplay-architecture.md) and [`docs/first-playable-slice.md`](first-playable-slice.md).
2. Confirm the branch, worktree, tag and preview before editing; preserve the two local commits ahead of `origin/main`.
3. Implement only this level 2 / level 5 increment, keeping level data, gameplay and solver behavior consistent.
4. Run `make test` and `make check`, then verify the web build and play level 2 and level 5 at desktop and phone sizes.
5. Record the result and any unresolved playtest issue in the changelog and final handoff. Do not push unless the user asks.
