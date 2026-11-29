# First Playable Slice

A reviewable proposal for testing one short, replayable challenge from start to result.

Last verified: 2026-11-29

<a id="toc"></a>

## Contents

- [Status and goal](#status-and-goal)
- [Player flow](#player-flow)
- [First challenge candidate](#first-challenge-candidate)
- [Mode sequence](#mode-sequence)
- [Bevy learning sequence](#bevy-learning-sequence)
- [Out of scope for this slice](#out-of-scope-for-this-slice)
- [Review questions](#review-questions)

<a id="status-and-goal"></a>

## Status and goal

This began as a proposal for review. The campaign now has six challenge modes (rotating-angle aim, emotional/rational perspective shift, timed virtue selection, word search, sorting and voting), including advanced reverse word searches and thematic sorting rounds of no more than three messages. It also has a shared concept card with continue, journal and share buttons, and retry for lost challenge rounds; see [Gameplay Architecture](gameplay-architecture.md#what-is-implemented). For the current campaign direction and planned profession/value worlds, see [Game structure](game-structure.md).

The slice should be small enough to finish and learn from. It should validate one complete loop before the project adds several minigames, a long level catalog or an economy.

[Back to top](#toc)

<a id="player-flow"></a>

## Player flow

```mermaid
flowchart LR
    Preview[Challenge preview] --> Play[Play attempt]
    Play -->|Win| Result[Result]
    Play -->|Lose| Result
    Result --> Share[Share challenge or result]
    Result --> Retry[Retry]
    Result --> Continue[Continue campaign]
    Retry --> Play
```

The result screen appears after either a win or a loss. Sharing never interrupts play. A normal retry starts a new attempt; the profile and campaign collection remain saved. Preserving selected attempt progress with an earned resource is a later unlock and is outside this slice.

Sharing a challenge should let another player replay the same authored setup and controlled variation. Sharing a result should show only the result information the player chooses to share; it should not include profile answers by default. Any example rankings or scores must be labeled as sample data.

[Back to top](#toc)

<a id="first-challenge-candidate"></a>

## First challenge candidate

Use one short platform challenge as the first complete flow because the project already has a working platform mode. This tests input, a meaningful loss, results and retry without requiring the first challenge to center on SHIFT.

| Design question | Candidate for the slice |
|---|---|
| Feeling | Begin with novelty and a readable challenge; introduce doubt or risk only if the level needs it. |
| Actions | Move and jump. Add Shift only if it contributes to the challenge. |
| Objective | Reach the exit in a compact level. |
| Loss | Fall from the route. A loss ends this attempt and opens the result screen; it does not erase campaign progress. |
| Duration | Aim for roughly 30–60 seconds, then adjust after playing on a phone. |
| Pressure | Start without a timer. Add a timer or rising audiovisual pressure only if it improves the experience. |
| Variation | Choose from a small set of authored, validated layouts or parameters. Keep the selected variant reproducible. |
| Result | Show the outcome and a simple performance summary, then offer share, retry and continue choices. |
| Progress | Save campaign completion and profile separately from temporary attempt state. |

SHIFT is not mandatory everywhere: level 2 can be finished without it, and the longer jump of levels 6 and 8 is a rule of those levels only (`rules: (jump: 1.4)`), so the global jump is unchanged. The challenges use no platform movement at all.

[Back to top](#toc)

<a id="mode-sequence"></a>

## Mode sequence

| Order | Mode | Why it belongs | Status |
|---|---|---|---|
| 1 | Rotating-angle aim | Makes the opening idea physical and playable before platforming begins. | Implemented as the first challenge; tap or press Space to fire toward the good |
| 2 | Platforming | Reuses the working prototype and tests touch movement, jumping, failure and retry. | Implemented; variants with a longer jump, rising noise, a countdown and a required gadget |
| 3 | Word search by tracing | Uses a different action vocabulary and fits touch naturally; words can introduce concepts without judging a personal opinion. | Implemented in forward and all-directions variants |
| 4 | Sorting | Fallacies can be identified; SHIFT reveals the full quote. | Implemented as themed rounds of at most three messages |
| 5 | Reflective vote | A question without a right answer; the result shows trade-offs and how many voices were heard. | Implemented (challenge after level 18) |
| Later | Hangman, crossword, further values profiles | Catalogued in [Game structure](game-structure.md). | Timed candidate-quality selection is implemented; citizen and profession profiles remain future reuse |

For freshness, begin with authored challenge templates and a small set of controlled variations. Do not promise unlimited procedural content in the first slice. A shared challenge must reproduce its rules and layout exactly.

The options below are alternatives to compare, not a committed feature list.

| Candidate | Mobile interaction | Strength | Main cost or design question |
|---|---|---|---|
| Platforming | Hold movement, tap jump | Existing code makes it the fastest path to a playable end-to-end attempt | Touch movement, jump timing, readable hazards and fair failure need hands-on tuning |
| Word search | Trace a path across letters | Clear goal, short rounds and natural touch gesture; words can introduce concepts | Word lists and layouts need careful localization and reproducible generation |
| Hangman | Tap letters, or type on desktop | Clear progress and failure conditions; simple to share as a fixed word challenge | Repeated letter selection may feel like a quiz unless clues and presentation add discovery |
| Crossword | Tap a clue and enter letters | Strong concept and vocabulary potential | High authoring and localization cost; text entry needs to work well on phones |
| Sort or classify | Drag or tap items into groups | Directly uses the player's reasoning and works with lists of virtues, flaws or ideas | Avoid scoring a personal or moral view as universally right; define feedback and failure carefully |
| Reflective choice | Select one option and see its trade-offs | Supports personal, moral and civic questions without requiring a single correct answer | Needs a satisfying result loop even when the answer cannot be graded right or wrong |

The campaign uses platforming, word search, sorting and voting. A reusable timed values-and-weakness mode is implemented but has no authored campaign level yet; hangman and crossword remain ideas until a level needs them.

[Back to top](#toc)

<a id="bevy-learning-sequence"></a>

## Bevy learning sequence

The first slice should teach the framework through one visible feature at a time:

1. Keep the existing `AppState` and plugin structure; trace how `main.rs` installs plugins and how each plugin adds systems.
2. Describe the challenge as data and identify which current `LevelData` fields are platform-specific.
3. Map touch, keyboard and mouse input to semantic actions before those actions reach a minigame's rules.
4. Run the platform attempt and produce one clear win or loss outcome.
5. Show the result screen and retry without changing persistent campaign progress.
6. Once this flow is understandable and fun, add the word-search mode behind the same challenge/result flow.

The current code offers concrete starting points: [src/main.rs](../src/main.rs) for plugin composition and states, [src/level.rs](../src/level.rs) for level data and modes, [src/controls.rs](../src/controls.rs) for device-independent actions, [src/player.rs](../src/player.rs) for movement and the pure `step` function, [src/minigame.rs](../src/minigame.rs) and the three mode plugins for challenges, [src/campaign.rs](../src/campaign.rs) for persistent progress, and [src/save.rs](../src/save.rs) for storage.

There is no generic challenge runner; the concept card is the shared result screen. Touch controls exist for every screen, but still need play on a real phone before their comfort is established.

[Back to top](#toc)

<a id="out-of-scope-for-this-slice"></a>

## Out of scope for this slice

- A large campaign or a long list of levels.
- An economy for carrying selected attempt progress across retries.
- Real leaderboards, public competition or a real winner among winners.
- Extensive presentation customization or a large asset catalog.
- Random challenge generation that cannot be reproduced by a friend.
- Treating a personal, moral or political opinion as an objectively wrong answer.
- Requiring Shift in every challenge.

[Back to top](#toc)

<a id="review-questions"></a>

## Review questions

- Does the platform challenge sound like a good first slice, or should the first complete loop use a word challenge instead?
- What should a player see in a shared challenge or result, and what should stay private?
- What should the first score measure: completion, time, mistakes, collected items or a combination?

[Back to top](#toc)
