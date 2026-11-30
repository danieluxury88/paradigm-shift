# Gameplay Architecture

Short, varied challenges form a long journey of ideas, skills and worlds.

Last verified: 2026-11-30

<a id="toc"></a>

## Contents

- [Purpose](#purpose)
- [What is implemented](#what-is-implemented)
- [Architecture at a glance](#architecture-at-a-glance)
- [Layers and ownership](#layers-and-ownership)
- [Challenge design brief](#challenge-design-brief)
- [First-release boundary](#first-release-boundary)
- [Results, sharing and retry](#results-sharing-and-retry)
- [Input and presentation](#input-and-presentation)
- [Learning Bevy through the game](#learning-bevy-through-the-game)
- [Related documents](#related-documents)

<a id="purpose"></a>

## Purpose

This document records the direction of the game's architecture. [What is implemented](#what-is-implemented) describes the code as it is; the later sections describe the target, which is larger.

The game should make each play session interesting enough to repeat and share. Its campaign can be long, while individual challenges stay short and gradually unlock more mechanics, minigame modes, worlds and presentation options. SHIFT remains available as one reusable mechanic, but a level or minigame does not need to use it.

[Back to top](#toc)

<a id="what-is-implemented"></a>

## What is implemented

The campaign now has platforming and six challenge modes: rotating-angle aiming, emotional/rational perspective shifting, timed virtue selection, sorting, voting and word search. A level file chooses its mode with `mode:` (platforming when left out). There is no generic challenge runner: each mode is a Bevy plugin with its own rules, and only what all of them really share is common code.

Rust compilation and Clippy catch type errors and many suspicious patterns, but Bevy can reject a duplicate component only when it builds that entity at runtime. `make check` runs headless screen-entry tests for the opening aim challenge and the emotional/rational mode alongside the campaign simulations. GitHub Actions runs the same checks on pushes and pull requests, plus a WebAssembly compile; add a smoke test whenever a new screen or entity bundle is introduced.

```mermaid
flowchart LR
    RON[levels/*.ron] --> LevelData[LevelData: mode, rules, effects, card]
    LevelData --> Entry[Progress::level_entry]
    Entry -->|Platform| Playing[AppState::Playing]
    Entry -->|Aim, Planes, Sort, Vote, Words, Values| Minigame[AppState::Minigame]
    Playing --> Physics[Physics resource from rules]
    Playing --> Hazards[hazards.rs: rising noise, countdown]
    Playing --> Effects[effects.rs: decorations and collectibles]
    Minigame --> Modes[aim.rs, planes.rs, sort.rs, vote.rs, words.rs, values.rs]
    Modes --> Shared[minigame.rs: frame, feedback, retry, finish]
    Playing -->|goal reached| Card[Concept card: round summary and continue]
    Shared -->|round won| Card
```

| Proposed layer | Where it is now |
|---|---|
| Game | `Campaign` and `Progress` in [src/campaign.rs](../src/campaign.rs), saved by [src/save.rs](../src/save.rs) |
| World | `levels/worlds.ron`: name, lives budget, out-of-lives rule, levels in order |
| Level / challenge | One `levels/*.ron` file each; `Mode` in [src/level.rs](../src/level.rs) selects platforming, aiming, planes, values selection, sorting, voting or word search |
| Minigame mode | [src/aim.rs](../src/aim.rs), [src/planes.rs](../src/planes.rs), [src/values.rs](../src/values.rs), [src/sort.rs](../src/sort.rs), [src/vote.rs](../src/vote.rs) and [src/words.rs](../src/words.rs), sharing [src/minigame.rs](../src/minigame.rs) |
| Modifiers | `Rules` in [src/level.rs](../src/level.rs): `jump`, `rising`, `time_limit`; applied by [src/player.rs](../src/player.rs) (`Physics`) and [src/hazards.rs](../src/hazards.rs), modelled by [src/solver.rs](../src/solver.rs) |
| Presentation | [src/effects.rs](../src/effects.rs) for level decorations and collectible insights; pictures painted by [src/draw.rs](../src/draw.rs) and held by [src/art.rs](../src/art.rs) (third-party ones through [src/external.rs](../src/external.rs)); particles in [src/particles.rs](../src/particles.rs); synthesized audio in [src/audio.rs](../src/audio.rs) |
| Attempt | Each mode's round resource (`AimRound`, `PlanesRound`, `SortRound`, `VoteRound`, `WordsRound`, `ValuesRound`); `Pressure` for the platform hazards |
| Input | [src/controls.rs](../src/controls.rs) for platform actions (keyboard, touch, mouse, STEEL button); challenge buttons use [src/ui_kit.rs](../src/ui_kit.rs) |
| Result and sharing | The concept card ([src/card.rs](../src/card.rs)) shows the round summary and Continue. A lost sorting or word round offers retry without leaving the challenge. The route map opens the [journal](../src/journal.rs) |

Around the levels, the screens are plain states too. A new game goes `Title → Intro → level`; the title offers start/continue, a new-game option when a save exists, and Settings. During play, the pause menu opens Settings, the route map (`AppState::Route`, [src/route.rs](../src/route.rs)) or the title. The route map lists levels and replays those reached, using `Progress::reached` and `Progress::frontier` in [src/campaign.rs](../src/campaign.rs). Development mode ([src/dev.rs](../src/dev.rs)) is a saved setting that adds a panel and keys to change level; changing level sets `Progress::level` and enters the level's state again, which rebuilds it.

```mermaid
flowchart LR
    Title[AppState::Title] -->|new game| Intro[AppState::Intro]
    Intro --> Entry[Progress::level_entry]
    Title -->|continue| Entry
    Entry -->|pause button or Escape| Pause[Pause overlay]
    Pause -->|route map| Route[AppState::Route]
    Route -->|reached level chosen| Entry
    Route -->|back| Title
    Dev[dev.rs: previous, next, solve] -->|sets Progress::level| Entry
    Dev -->|solve| Card[AppState::Card]
```

Challenge screens are drawn "immediate mode": the round lives in a resource, and the whole screen is rebuilt when that resource or the language changes. The word search is the exception for its grid, which is only rebuilt when a word is found, so a drag in progress keeps its letter cells.

Not yet implemented: sharing a challenge so a friend plays the same one, scores beyond the round summary, a points economy, and profession selection. Other modes remain ideas in [First Playable Slice](first-playable-slice.md).

[Back to top](#toc)

<a id="architecture-at-a-glance"></a>

## Architecture at a glance

The challenge is the repeatable and shareable unit of play. A level may contain one or more challenges; a world groups levels around a theme, cast and emotional arc.

```mermaid
flowchart TD
    Game[Game and persistent progress] --> World[World: theme and atmosphere]
    World --> Level[Level: narrative sequence]
    Level --> Challenge[Challenge: shareable rules and content]
    Challenge --> Mode[Minigame mode]
    Challenge --> Mechanics[Reusable mechanics]
    Challenge --> Modifiers[Optional modifiers]
    Challenge --> Presentation[Presentation profile]
    Input[Touch, keyboard, and mouse] --> Actions[Semantic player actions]
    Actions --> Mode
    Mode --> Attempt[Attempt and temporary progress]
    Attempt --> Result[Win or loss result]
    Result --> Share[Share this challenge or result]
    Result --> Retry[Retry]
    Result --> Progress[Persistent campaign progress]
    Retry --> Attempt
```

A challenge selects a minigame mode and configures its content, mechanics, modifiers and presentation. New challenges can combine authored content with controlled variations; every variation used in a shared challenge must be reproducible. Bevy plugins and systems implement behavior; challenge and level data describe what to play and should not become executable logic.

[Back to top](#toc)

<a id="layers-and-ownership"></a>

## Layers and ownership

| Layer | Responsibility | Example content |
|---|---|---|
| Game | Owns settings, persistent progress, unlocked features and profile | Collected concepts, saved profile fields, and unlocked modes or worlds |
| World | Gives levels a theme, cast, atmosphere and emotional arc | A city world about how messages change between people |
| Level | Connects one or more challenges to a narrative moment and concept | A question followed by two different challenges |
| Challenge | Defines one repeatable, shareable play experience | A word challenge with a goal, allowed attempts, variation and result rules |
| Minigame mode | Implements a family of rules and its win and loss conditions | Platforming, word search, crossword, hangman, sorting or classification |
| Mechanics | Provides reusable actions or interactions that modes can compose | Press, release, hold, repeat, choose, rotate, navigate, trace, answer, order or classify |
| Modifiers | Changes conditions at challenge, level, world or run scope | A timer, rising pressure, precision requirement or controlled randomness |
| Attempt | Tracks temporary state for one playthrough | Current answers, errors, score and elapsed time |
| Input | Maps each device to actions a mode understands | Touch controls and equivalent keyboard or mouse actions |
| Presentation | Applies visual, audio and transition choices without owning gameplay rules | Sound intensity, animation, celebration and a later unlockable visual theme |

Keep persistent profile and campaign collection separate from temporary attempt progress. A failed attempt ends that run; it does not erase the player's campaign.

The game can explore personal, opinion-based, moral and conceptual questions through play. Examples include virtues and flaws, words, lists, and sets of ideas such as Jim Rohn's five major pieces of the life puzzle. A question can invite reflection without grading a personal or political opinion as objectively correct. Use fictional scenarios and avoid presenting real candidates or political groups as the right answer.

[Back to top](#toc)

<a id="challenge-design-brief"></a>

## Challenge design brief

Use this brief when proposing a minigame mode or a challenge. A challenge does not need an entry in every row.

| Question | Design choices |
|---|---|
| What should it feel like? | Select a useful part of the emotional arc: challenge, novelty, safety, doubt, risk or disappointment. Feelings may arise at challenge, level, world or run scope. |
| What does the player do? | Choose semantic actions such as press, release, hold, repeat, choose, rotate, navigate, trace, answer, order or classify. |
| What completes it? | Set a local objective, such as finishing a word puzzle or reaching a platform goal. Completing the whole game is the long-term campaign goal, not a single challenge objective. |
| How can it fail? | Define relevant conditions, such as being caught, exceeding or falling short of a time window, acting too early or late, or choosing or classifying incorrectly. |
| How long is one attempt? | Prefer short levels. Decide per challenge whether time pressure is absent, fixed or increasing. |
| What idea does it explore? | Use an interesting personal, opinion-based, moral or conceptual question. Do not treat a player's personal opinion as a wrong answer. |
| What changes the pressure? | Place pressure at challenge, level, world or run scope. It may be scheduled or condition-triggered; random variation should remain reproducible for a shared challenge. |
| What variation is fair? | Start with small changes. Add luck, precision demands and larger variation only when they improve the play experience. |
| What happens at the end? | Present a fitting result: a transition, celebration, newly collected concept or item, and options to share or retry. |
| What persists? | Keep profile and campaign collection separate from temporary attempt progress. A later unlock may let the player spend points to preserve selected progress; its economy is outside the first release. |

[Back to top](#toc)

<a id="first-release-boundary"></a>

## First-release boundary

The first release should prove that varied, short challenges are fun on a phone and remain playable with a keyboard and mouse. The architecture may support many minigame modes, but the initial game should implement only a small set of contrasting modes. Platforming can remain one of them; a word or classification mode is a candidate for a second. The exact pair remains a design decision. [First Playable Slice](first-playable-slice.md) proposes a narrow starting point for review.

Prioritize touch-friendly actions, a clear win or loss result, repeatable challenge variations, sharing after a result, retry, persistent profile and concept collection, and a small set of visual and audio effects. Configure time pressure only on challenges that benefit from it. SHIFT is available to modes that need it and does not define every mode.

Defer a point economy, choosing which attempt progress to preserve, extensive presentation customization, real leaderboards and a large catalog of minigames. If mock scores or positions are used, label them as sample data. Add public roadmap entries and SD App planning tasks after the first-release scope and architecture have been reviewed.

[Back to top](#toc)

<a id="results-sharing-and-retry"></a>

## Results, sharing and retry

Every completed or lost attempt reaches a result screen. That screen may offer sharing the challenge so another person can play the same configuration, sharing the player's result, and retrying. Challenge variations should be reproducible so a shared challenge has the same rules for both players.

Retrying starts a new attempt by default. A later unlocked feature may let the player spend an earned resource to preserve selected attempt progress. Define exactly what is preserved before implementing that economy; persistent profile and campaign progress are separate and are not erased by a failed attempt.

[Back to top](#toc)

<a id="input-and-presentation"></a>

## Input and presentation

Touch is the primary design target, while keyboard and mouse remain supported where they fit the minigame. Minigames consume semantic actions rather than reading device-specific controls directly. For example, a held touch and a held keyboard key can both mean `Hold`; a tap and a mouse click can both mean `Choose`.

Presentation is configurable independently from challenge rules. A prototype may use simple shapes and synthesized sound; later art and audio can replace those assets without rewriting gameplay. Rewards may eventually unlock presentation choices, but the first release should use a small, coherent set of styles and effects rather than a customization economy.

[Back to top](#toc)

<a id="learning-bevy-through-the-game"></a>

## Learning Bevy through the game

Keep the codebase approachable by adding abstractions when a second use case proves their value. The existing `Campaign`, `Progress` and feature plugins demonstrate Bevy resources, serialization and plugin boundaries in [src/campaign.rs](../src/campaign.rs) and [src/save.rs](../src/save.rs). [src/controls.rs](../src/controls.rs) maps keyboard, touch and mouse input to shared platform actions; [src/player.rs](../src/player.rs) consumes those actions through the pure `step` function.

Follow one small challenge end to end: define its data, turn input into semantic actions, run the mode's systems, record an attempt result, and offer retry or sharing. Add a second mode only after that flow is understandable and the first mode is enjoyable.

[Back to top](#toc)

<a id="related-documents"></a>

## Related documents

- [Game design](design.md) describes the current premise, worlds, concepts and Game Off scope.
- [First Playable Slice](first-playable-slice.md) proposes one complete challenge flow and a staged mode sequence.
- [Next Agent Handoff](next-agent-handoff.md) records the current state and the remaining work.
- [Submission](submission.md) explains how to build, check and upload the itch.io package.
- [Learning Rust with Paradigm Shift](../LEARNING.md) maps the current code to Rust and Bevy concepts.
- [README](../README.md) describes how to build and play the current prototype.

[Back to top](#toc)
