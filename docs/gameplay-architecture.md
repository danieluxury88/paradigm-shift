# Gameplay Architecture

Short, varied challenges form a long journey of ideas, skills and worlds.

Last verified: 2026-11-28

<a id="toc"></a>

## Contents

- [Purpose](#purpose)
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

This document records the proposed direction beyond the current Game Off prototype. It is a design target, not a description of features already implemented.

The game should make each play session interesting enough to repeat and share. Its campaign can be long, while individual challenges stay short and gradually unlock more mechanics, minigame modes, worlds and presentation options. SHIFT remains available as one reusable mechanic, but a level or minigame does not need to use it.

The current implementation is one platformer with keyboard and on-screen controls. [src/main.rs](../src/main.rs) wires its Bevy plugins, [src/level.rs](../src/level.rs) parses platform maps and level text, [src/controls.rs](../src/controls.rs) maps keyboard, touch and mouse input to platform actions, [src/camera.rs](../src/camera.rs) fits the whole level to the window, and [src/player.rs](../src/player.rs) applies platform movement.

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
- [Next Agent Handoff](next-agent-handoff.md) defines the implementation-ready level 2 / level 5 jump escalation and the remaining project work.
- [Learning Rust with Paradigm Shift](../LEARNING.md) maps the current code to Rust and Bevy concepts.
- [README](../README.md) describes how to build and play the current prototype.

[Back to top](#toc)
