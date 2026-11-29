# Game structure

Last verified: 2026-11-29

This page is the campaign map for reorganizing Paradigm Shift. It separates the first public beta from the larger direction, and connects story axes to reusable play modes. The live order is defined by [`levels/worlds.ron`](../levels/worlds.ron); this page records the design intent and proposals that are not implemented yet.

## Contents

- [Campaign shape](#campaign-shape)
- [Public beta arc](#public-beta-arc)
- [Expansion axes](#expansion-axes)
- [Reusable play modes](#reusable-play-modes)
- [Word-search progression](#word-search-progression)
- [How to reorganize the campaign](#how-to-reorganize-the-campaign)
- [Related pages](#related-pages)

<a id="campaign-shape"></a>

## Campaign shape

The game should alternate between short playable experiences and brief reflection. Platforming remains one tool in the design, while challenge modes let an idea determine the interaction.

```mermaid
flowchart TD
    A[Intro and traveler] --> B[Question: why is there something rather than nothing?]
    B --> C[Ideas and the good]
    C --> D[Shift from ideas to material reality]
    D --> E[Short levels and varied challenges]
    E --> F[Hear emotional stakes]
    F --> G[SHIFT to rational evidence]
    G --> H[Ask whether the player is ready to vote]
    H --> I[Choose and reflect on a civic decision]
    I -. later expansion .-> J[Profession paths]
    J --> K[Values and accepted weakness]
    K --> L[Further philosophical and debate axes]
```

The current game has a recurring traveler, three worlds, a concept journal, platform levels, a rotating-angle shot, word search, short thematic message sorts, an emotional/rational perspective shift and a reflective vote. The first challenge asks the player to aim toward the good. Before the vote, the new plane-shift challenge invites the player to hear a resident's concern and then assess evidence about a proposal. The presentation ends with Leibniz's question, with Hanover, Germany and 1714 as context. Immanentism remains a design gap; the current levels do not yet teach it as a playable idea.

<a id="public-beta-arc"></a>

## Public beta arc

The agreed first release should tell a compact story about readiness to vote. It should teach through play, then ask the player to reflect on voting as both a right and a responsibility.

```mermaid
flowchart LR
    A[Welcome] --> B[Leibniz question]
    B --> C[Orient ideas toward the good]
    C --> D[Move from ideal to material]
    D --> E[Consider evidence and other perspectives]
    E --> F[Choose qualities for a public leader]
    F --> G[Ask whether the player is ready to vote]
    G --> H[Cast a fictional vote]
    H --> I[Show consequences and reflection]
```

The Leibniz prompt is “¿Por qué hay algo más bien que nada?”, with Germany and 1714 as context. The intended sequence also includes an experience of immanentism, an aiming mechanic about orienting ideas toward the good, and a brief SHIFT experience for the move from the ideal plane to material reality. These are design beats to map onto existing levels or new short challenges during the next content round.

The beta should end with a meaningful voting reflection, not require the full future profession system. Keep the question non-judgmental: the player explores what preparation involves rather than being graded as morally ready or unready.

<a id="expansion-axes"></a>

## Expansion axes

Treat these as independent axes that can be mixed into future worlds. A new axis may reuse a play mode when the interaction supports the idea, instead of requiring a new platform level every time.

| Axis | Player-facing question | Possible expression | Status |
|---|---|---|---|
| Existence and reality | Why is there something rather than nothing? | Leibniz context, immanentism, ideal and material planes | Intro and SHIFT exist; immanentism still needs a playable level |
| Civic readiness | What does it mean to vote responsibly? | Hear emotional stakes, inspect evidence in the rational plane, choose qualities for a candidate, then make a fictional choice and reflect on consequences | Plane-shift, values-selection and vote challenges in the campaign |
| Professions | What kinds of knowledge should shape a public decision? | Branches that specialize into combinations such as “ingeniero electrónico y filósofo” | Later expansion |
| Values and limits | Which strengths guide a choice, and which weakness must be acknowledged? | Candidate qualities are in the campaign; future citizen or profession rounds can reuse the mode | Extend the current selection mode with a separate weakness acknowledgement step |
| Debate tools and schools | How do arguments and philosophical traditions shape what we notice? | Short scenarios using fallacies, charitable reading and philosophical lenses | Existing concepts plus future additions |

The profession flow is still design direction, not a scoring system already present. Current [`Progress`](../src/campaign.rs) stores the current level, profile, best times, completed concepts and unique insight fragments. The values-selection mode stores only temporary round choices; it does not yet persist a candidate profile between levels.

### Profession branches

The profession world should build a profile from combinations of useful knowledge, rather than rank occupations as better or worse. The new insight collectible is a first, concrete resource: each star is saved once and contributes one fragment. Proposed rule: the first broad field is free; one fragment unlocks a secondary profession tag, and each additional fragment can unlock another specialization. This threshold is a design proposal, not implemented progression logic.

```mermaid
flowchart TD
    A[Choose a broad field] --> B[Earn insight fragments through play]
    B --> C[Unlock a specialization]
    C --> D[Choose another perspective]
    D --> E[Combine traits such as electronic engineer and philosopher]
    E --> F[Carry the profile into the fictional candidate choice]
```

The first choice can be a broad field such as care, engineering, education or public service. Specialization choices then add traits; one possible profile is “ingeniero electrónico y filósofo.” Fragments should unlock options, not buy a supposedly superior moral score. Decide whether choices are permanent or can be revisited before adding the profession flow to the campaign.

### Values and weaknesses

The candidate-quality round is playable before the vote and uses the reusable mode engine in [`src/values.rs`](../src/values.rs). Each run samples and shuffles a variable-size list from its localized authored pool; the current round uses five or six options and a twenty-second timer. Future citizen, profession or broader values rounds can reuse the engine. A separate acknowledgement step requiring at least one vice or weakness has not been implemented; that remains a design direction, where a weakness should be a trade-off to consider rather than a wrong answer.

| Stage | Player action | Feedback |
|---|---|---|
| Gather (implemented) | Choose desirable qualities from a variable, shuffled list mixed with red flags | Short timer and immediate selection feedback; the player can inspect all options |
| Acknowledge (future) | Choose at least one limitation or vice | Require a choice before continuing; allow several when the player wants to describe a more complex profile |
| Reflect (future) | See how the combination could help and where it could fail | Ask what guardrail, evidence or accountability would keep the weakness in check |

Future rounds need a finite authored set of values and weaknesses in each language. Avoid a single “ideal” combination; the useful question is how the player handles tension between values and their limits.

### Debate and philosophy sequence

The live campaign already introduces straw man, principle of charity, steelmanning, appeal to authority and slippery slope. Extend that sequence with distinct situations rather than a glossary: a fair paraphrase of a position for the steelman; a chain of consequences for the slippery slope; a source whose expertise may or may not fit the claim; a rumor that plants doubt without evidence; and a speaker discredited before their evidence is heard (poisoning the well).

Use precise boundaries in the examples: an authority is relevant evidence when the claim fits their expertise; a consequence chain is not automatically a slippery slope if each step has support; asking for evidence is not “seeding doubt” when the concern is specific and checkable. The player should learn to inspect how a move is used, not label a phrase as a fallacy by keyword.

Relativism can be explored through two situated accounts that use different standards, followed by a question about what can still be compared or checked. “Modernismo” needs a narrower choice before it becomes a level: it can mean modernity, philosophical modernism or the artistic/literary movement. Those are different ideas; the campaign should name one explicitly and avoid treating them as synonyms.

<a id="reusable-play-modes"></a>

## Reusable play modes

The campaign uses platforming and six challenge modes. The level data chooses the mode, and the world manifest places each challenge in the sequence. The opening aim mode rotates a pointer and asks the player to fire toward a target representing the good. Before the vote, the plane-shift mode alternates a resident's emotional concern with rational evidence about a proposal, then the values mode asks the player to choose desirable qualities from a shuffled, variable-size pool mixed with red flags. Its first scenario concerns a fictional public leader; future levels can reuse the same mode for a citizen or profession profile.

```mermaid
flowchart TD
    A[Concept or story beat] --> B{Which action makes it understandable?}
    B --> C[Platforming: move and SHIFT]
    B --> C2[Aiming: time a shot toward the good]
    B --> P[Plane shift: hear a concern and check evidence]
    B --> D[Word search: find and trace terms]
    B --> E[Sorting: classify claims]
    B --> F[Vote: choose and inspect trade-offs]
    B --> G[Future mode: virtues, professions or another idea]
    C --> H[Concept card and Journal]
    C2 --> H
    P --> H
    D --> H
    E --> H
    F --> H
    G --> H
```

| Mode | Current implementation | Reuse opportunities |
|---|---|---|
| Platforming | Move, jump and SHIFT between perspectives; later levels add hazards and a Steelman gadget | Ideal-to-material transition, perspective changes, obstacles that embody a concept |
| Rotating-angle aim | Time one shot while the pointer sweeps toward a fixed target | Orient a proposal toward a shared good before checking whether the means can reach it |
| Emotional/rational plane shift | SHIFT between a person's stake and evidence about a proposal; view both before continuing | Prepare for civic decisions without dismissing either human needs or rational analysis |
| Word search | Fixed, seeded letter grid; tap endpoints or drag to trace terms; advanced rounds use all eight directions | Philosophical vocabulary, debate concepts, values, and increasingly difficult review rounds |
| Sorting | Place fictional campaign messages into fallacy groups; SHIFT reveals the full quote; long rounds can pause between groups | Distinguish evidence from rhetoric, compare argument forms, sort strengths and weaknesses with careful feedback |
| Vote | Hear fictional voices, choose an option and review its trade-offs | Civic readiness, profession-informed perspectives, and later value-based decisions |
| Values selection | Reusable mode in [`src/values.rs`](../src/values.rs); candidate round is in the campaign | Timed, touch-friendly selection from a variable mixed list; authored pool, scenario and visible-count range vary by level |
| Future modes | Not implemented | Angular aiming, branching profession selection or other interactions only when they serve a clear learning goal |

The shared route through a level or challenge ends at the concept card, where the idea is named and added to the Journal. Keep rounds short and change the player's action often enough that the campaign does not become a sequence of long reading tasks.

<a id="word-search-progression"></a>

## Word-search progression

The existing word search is deterministic: [`WordsData`](../src/words.rs) carries a grid size, localized words, a seed, an optional time limit and an optional `reversed` flag. The same seed produces the same grid for each language. The introductory challenge uses horizontal forward, vertical downward and diagonal down-right; advanced challenges can use all eight directions. The grid is 5–9 cells per side.

Use authored challenge levels that reuse the mode while changing one difficulty dimension at a time:

| Step | Placement and pressure | Learning purpose |
|---|---|---|
| 1. Find the terms | Current forward horizontal, vertical and diagonal placements | Introduce a small set of important words without a timer |
| 2. Search every direction | Add reversed horizontal and vertical words and reverse diagonals | Make scanning less predictable while keeping each word traceable |
| 3. Read the crossings | Allow words to intersect on matching letters and add more distractor letters or a larger grid | Ask the player to distinguish overlapping paths |
| 4. Recall under pressure | Reuse familiar terms with a short optional timer or fewer on-screen hints | Build fluency without making speed the only measure of understanding |

Keep localized word lengths within the grid, preserve deterministic seeds, and test that every authored word is actually placeable in English, German and Spanish. Raise only one major difficulty at a time. A reverse diagonal is a direction rule for the placement algorithm; the selection gesture should still trace from the displayed first letter to the displayed last letter.

Other modes can rotate between word-search levels: a short platform section, a sorting round, a reflective choice, then another word search. This gives the campaign variety without turning every concept into a platforming level or every interaction into a quiz.

<a id="how-to-reorganize-the-campaign"></a>

## How to reorganize the campaign

1. Use [`levels/worlds.ron`](../levels/worlds.ron) as the source of truth for live order and unlocks.
2. Use the level table in [`README.md`](../README.md) and the detailed concept notes in [`design.md`](design.md) to understand current content.
3. Map each beta beat to an existing level or challenge. Mark gaps as proposed content rather than silently changing the intended meaning of a current level.
4. Choose the play mode from the action the idea calls for; reuse a mode when its interaction fits.
5. Keep the Journal's concept cards as the player's record of what they have completed. Use this structure page for the campaign map and future axes, so the Journal does not have to explain roadmap decisions.
6. When the sequence is agreed, update the world manifest and the user-facing level summary together.

<a id="related-pages"></a>

## Related pages

- [Design and concept catalog](design.md)
- [Gameplay architecture](gameplay-architecture.md)
- [First playable slice](first-playable-slice.md)
- [Current handoff and open work](next-agent-handoff.md)
- [World order and unlocks](../levels/worlds.ron)
- [Word-search implementation](../src/words.rs)
