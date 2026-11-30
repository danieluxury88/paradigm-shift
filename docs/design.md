# Design

Last verified: 2026-11-30

For the campaign map, the agreed public-beta arc and reusable play-mode roadmap, see [Game structure](game-structure.md).

## Pitch

The same world looks different depending on whose experience you enter. In Paradigm Shift, one recurring traveler crosses distinct worlds and uses SHIFT to inhabit the perspectives of the people who live there. Each perspective reveals some paths and hides others; no single point of view explains the whole place. The title connects the jam theme to Thomas Kuhn's idea of a paradigm shift, while the wider story explores how people make sense of the same reality in different ways.

## Principles

- **Play first, name later.** Each level makes the player experience one idea through the mechanic; only after solving it does a concept card name the idea, with its origin, a real-world example and a "try it" habit.
- **Perspectives are situated.** A perspective reflects a person's experiences, needs and knowledge. It reveals real things while leaving other things out; it is never a simple good-side/bad-side label. Use fictional people, not stand-ins for real political parties, flags or public figures.
- **Keep the traveler, change the world.** The protagonist recurs across worlds. Each world brings new people, a new setting and its own visual language.
- **Varied play, one journey.** Platform levels carry the SHIFT mechanic; every few levels a challenge plays another way (word search, sorting, voting). SHIFT appears where it adds something, not everywhere: level 2 can be finished without it, and the sorting challenge uses it to reveal a full quote.
- **Data, not code.** Level maps, challenge content and text live in `levels/*.ron`; the world manifest `levels/worlds.ron` sets the worlds, their order and what each level unlocks. `build.rs` embeds every level file, and [src/campaign.rs](../src/campaign.rs) validates the whole campaign at startup.
- **Concepts nest.** Each concept leaves a mechanic (lens-only ground, straw, the long jump, rising noise, the Steelman, a countdown) that comes back later combined with others, and the card names the earlier concepts it builds on (`builds_on:` in the level's card). Each world closes with a level that combines what the world taught (see [Nesting](#nesting)).
- **The game grows as you play.** Features such as lives, a timer or music are unlocked by levels in the manifest. Each feature is its own plugin gated with `run_if(unlocked(Feature::X))`, so it does not need to know which level turns it on (see [Progression](#progression)).

## Core loop

1. A level starts with a hint and two named perspectives.
2. The traveler moves, jumps and shifts between them. In the current prototype, SHIFT changes which tiles are solid; switching is refused if the other view has a wall where the player stands, as implemented in [src/lens.rs](../src/lens.rs).
3. Touching the goal (or winning a challenge) opens the concept card.
4. The continue button (or ENTER) loads the next level or challenge.

This is the playable foundation. The longer-term story makes each shift an encounter with a person's point of view: what they notice, what they fear or value, and what their surroundings mean to them. The player remains the traveler rather than becoming a different protagonist in each world.

## Progression

The experience is incremental: the first levels are only movement and SHIFT, and the game gains layers as the traveler advances. The schedule lives in `levels/worlds.ron` (`unlocks: [...]` per level), so it can be retuned without touching code.

| Layer | Where | What it holds |
|---|---|---|
| Content | `Campaign` in [src/campaign.rs](../src/campaign.rs) | Worlds and levels in play order, with what each level unlocks; read-only while playing |
| Player state | `Progress` in [src/campaign.rs](../src/campaign.rs) | Current level, profile, best times, completed concepts and unique insight fragments. Saved with the language by [src/save.rs](../src/save.rs) whenever it changes |
| Features | One plugin per feature | Systems gated with `run_if(unlocked(Feature::X))` |
| Card slot | `CardSlot` in [src/card.rs](../src/card.rs) | The same pattern on the concept card: features add a line, such as the level time |
| HUD slots | `Slot` in [src/hud.rs](../src/hud.rs) | The HUD owns the layout and spawns empty slots; each feature fills its own slot from an `Added<HudSlot>` query, which also covers the rebuild after a language change |

Current schedule:

| Level | Unlocks | Notes |
|---|---|---|
| 2 | Music | One loop per world, synthesized in two versions with the same bass and chords (the second an octave up, another timbre, off the beat). Both play in sync and SHIFT crossfades between them: the mechanic is heard as well as seen. Effects play from level 1. |
| 3 | Journal | `Progress::completed` keeps every solved level. The route map has a Journal button. J opens it from the map, a concept card, or the title, and closing it returns to that screen. Concepts are listed by world with the full card, `{name}` and `{city}` filled. |
| 4 | Lives | Per-world budget (5, 5, 4 in the three worlds). Out of lives: restart the level in world 1, back to the world's first level in worlds 2 and 3 (`out_of_lives` in the manifest). Every respawn, fall or R, costs a life. |
| 6 | Asks the player's name (`ask: Name`) | Fills `{name}` in level texts from then on: the traveler becomes the player. Shown in the HUD's traveler slot. |
| 9 | Timer | A clock per level, shown in the HUD's timer slot; respawns do not stop it. Only reaching the goal (`LevelCompleted`) records a run, so the development skip key never sets a record. Best times are kept per level id in `Progress::best_times` and shown on the concept card through its `CardSlot`. |
| 12 | Steelman gadget | E or the on-screen STEEL button turns the nearest platform of the other lens (within 3 tiles, the whole run) into steel, solid in both lenses; one charge per level, restored with the platform on respawn. Unlocked on the principle-of-charity level, whose idea it puts into play. Levels 13, 17 and 18 cannot be finished without it, which the solver proves (`NEEDS_STEELMAN` in [src/sim_tests.rs](../src/sim_tests.rs)). |
| 14 | Asks the player's city (`ask: City`) | Fills `{city}`; used in the "Try it" habits of levels 14 and 17 and in level 18's example, which tie the concept to the player's own surroundings. |

Every screen that leads into a level (card, title, game over) goes through `Progress::level_entry`, which opens the question first when the level asks something the profile does not have yet, and otherwise the platform level (`AppState::Playing`) or the challenge (`AppState::Minigame`).

### Level rules and challenges

A level can change its own rules without retuning the rest (`rules:` in its file, read into the `Physics` resource and by the hazards plugin):

| Level | Rule | Why |
|---|---|---|
| 6 | `jump: 1.4` | The anomaly is felt: the jump carries about 40% farther, across a six-tile pit the ordinary jump cannot cross. The star is a collectible insight, saved once per level and announced when collected. Two full-height gates, one per lens, keep SHIFT necessary. Level 8 reuses the longer jump. |
| 9, 11 | `rising: (delay: 2.0, speed: 0.25)` | Noise rises from the bottom; staying low too long is a fall. Levels 10 (`delay: 2.5, speed: 0.2`) and 13 (`delay: 3.0, speed: 0.2`) reuse it more slowly. |
| 16 | `time_limit: 15.0` | Choose before the seats are assigned: a countdown in the HUD. Level 18 reuses it with 25 seconds. |

Challenges come every few levels and are named "Challenge" rather than numbered:

| After | Challenge | Mode | Idea |
|---|---|---|---|
| Intro | Aim for the good | Rotating-angle shot | Point ideas toward the good |
| Level 3 | Map and territory | Word search: touch the first and last letter, or drag | No map is the ground it describes (Korzybski) |
| Level 8 | Ideas and the good | Reverse word search: words may run in all eight directions | Orienting an ideal toward the good |
| Level 13 | The straw-man posters | Sorting · 3 messages | Straw man |
| Straw-man posters | Evidence and voices | Larger reverse word search | Evidence and listening before judgment |
| Level 14 | False choices | Sorting · 3 messages | False dilemma |
| Level 15 | People or reasons? | Sorting · 3 messages | Ad hominem |
| Level 16 | Reasons you can check | Sorting · 3 messages | Fair argument |
| Level 18 | Feel the stakes, check the plan | Emotional/rational perspective shift | Deliberation keeps human stakes and evidence in view |
| Emotional/rational shift | What should a public leader be like? | Timed values selection · 6–9 mixed options | Civic virtues and warning signs |
| Public leader qualities | Ready to vote? | Voting: hear fictional residents, then vote; "are you ready to vote?" comes before the ballot | Deliberative democracy |

The former ten-message sort is now four short rounds grouped by theme: straw men (3), false dilemmas (3), personal attacks (3), and checkable arguments (3). The category buttons vary by round: two in the first three and three in the final round, which revisits appeal to authority. Platforming and a word-search challenge separate them in the campaign. No sorting round presents more than three messages.

The sorting challenges have right answers because fallacies and evidence can be identified; both fictional parties (the Cat Party and the Dog Party) appear in the examples, with a fair reading that focuses on claims rather than political identity. The vote has no right answer: the result shows what the chosen option changes and for whom, a mock assembly labelled as sample data, and how many voices were heard first.

## Worlds and levels

The game grows through worlds, each built around a broad philosophical question. A world provides the setting, its recurring people and its visual identity; its levels explore several related concepts through distinct situations.

| Layer | Purpose | What it contains |
|---|---|---|
| Game | Follow one traveler's changing understanding | The journey between worlds and the questions carried forward |
| World | Explore one broad question from several angles | A setting, a cast, a visual language and a sequence of related concepts |
| Level | Let the player experience one concept | A conflict, the perspectives involved, a mechanic and a small narrative change |

The first world teaches the player how perspective shifting works. Its arc:

1. **Paradigm:** discover that the traveler can move through different models of the same place.
2. **Emic and etic:** move between an inhabitant's inside view and an observer's outside view.
3. **Straw man:** experience how a person's view can be distorted when someone else represents it unfairly.
4. **False dilemma:** find a path excluded by the way a problem was framed.
5. **Confirmation bias:** the easy bridge that says what you hoped to hear is straw; the way on needs the other view.
6. **Anomalies:** notice details that neither current perspective can explain comfortably.
7. **Synthesis:** combine what the traveler learned while preserving the differences between the people involved.
8. **Paradigm shift:** the anomaly's jump, a wall of the old view and a crossing that needs both views: the world's ideas together.

This arc introduces the premise; it is not the limit of the game's world count or philosophical scope. Later worlds can focus on other clusters already listed below, such as language and communication, ethics and power, or reality and identity. Those clusters are directions to explore, not a fixed release schedule.

### Next playable worlds

| World | Guiding question | Levels |
|---|---|---|
| The Listening City | What happens to meaning as it passes between people? | 9. Signal and noise; 10. The silent reply; 11. The echo chamber; 12. A fair reading; 13. Thinking together |
| The Common Ground | How can a shared rule account for expertise, fairness and a person's concrete needs? | 14. The borrowed answer; 15. The slippery slope; 16. The unassigned seat; 17. The nearby need; 18. Overlapping ground |

These worlds extend the same traveler's journey. In The Listening City, the traveler follows a warning through sender, listener and neighbor perspectives. In The Common Ground, the traveler moves between an expert's map, a rule maker's position and the needs of someone affected by the rule. Their maps reuse mechanics introduced earlier, combined (see [Nesting](#nesting)); no map is a copy of another, though some are earlier crossings mirrored with a new rule (level 12 is level 4 mirrored over straw, level 14 is level 1 seen from the other bank, level 13 is level 17's crossing mirrored).

### Nesting

Each concept leaves a mechanic, and later levels put it back into play with others. The card's `builds_on:` lists those earlier levels by id; the card and the journal show them as "Builds on: …", and the campaign refuses a level that names a later one.

| Mechanic | Introduced by | Comes back in |
|---|---|---|
| Ground that holds in only one view; SHIFT in mid-air | Paradigm (1) | Every platform level |
| Straw that collapses | Straw man (3) | 5, 10, 11, 12, 13, 15, 18 |
| Two obvious routes closed, a third left out | False dilemma (4) | 12, 15 |
| The long jump | Anomaly (6) | 8 |
| Platforms that alternate between the views | Synthesis (7) | 8, 10, 16, 18 |
| Rising noise | Signal and noise (9) | 10, 11, 13 |
| The Steelman | Principle of charity (12) | Needed in 13, 17 and 18 |
| A countdown | Veil of ignorance (16) | 18 |

For every level, keep a small design brief: the question it raises, whose perspective the traveler enters, what becomes visible or possible, what remains outside that view, and what changes in the story after the puzzle. This keeps the concept, mechanic and character moment connected without turning levels into lectures.

## Concepts and how they could play

| Area | Concept | Mechanic | Status |
|---|---|---|---|
| Philosophy of science | Paradigm (Kuhn) | Ground and walls exist in only one perspective | Level 1 |
| Anthropology | Emic and etic (Pike, Harris) | Each view has its own stairway; SHIFT shows the other one, but either crosses | Level 2 |
| Philosophy of science | Anomaly | The jump carries farther than either map predicts; a star marks it, then each map opens its own gate | Level 6 |
| Philosophy of science | Paradigm shift (Kuhn) | The anomaly's jump, a full-height wall of the old view and a crossing that needs both views | Level 8 |
| Psychology | Confirmation bias (Wason) | A straw bridge says what you hoped to hear; the real route climbs through both views | Level 5 |
| Fallacies | Straw man | A bridge built from a distorted account of another person's view collapses; understanding what they mean reveals a route | Level 3 |
| Fallacies | False dilemma | Two obvious routes fail; another appears when the traveler questions the framing | Level 4 |
| Dialectics | Synthesis | The traveler carries useful parts of conflicting views into a route neither map showed alone | Level 7 |
| Semantics | The map is not the territory (Korzybski) | Word search for what a map is made of | Challenge after level 3 |
| Ethics | Orienting ideas toward the good | Rotating-angle shot toward a target | Opening challenge |
| Political philosophy | Emotion and reason in deliberation | Shift between a resident's concern and evidence about a proposal | Before the vote |
| Ethics | Virtues in public service | Timed selection from a variable, mixed list of qualities and red flags | Before the vote |
| Fallacies | Ad hominem | Sort campaign messages; a person is attacked instead of a proposal | Challenge after level 13 |
| Political philosophy | Deliberative democracy (Bessette, Habermas, Fishkin) | Hear the people a decision affects, then vote | Challenge after level 18 |
| Communication | Signal and noise (Shannon) | Follow a warning through sender and listener perspectives | Level 9 |
| Communication | One cannot not communicate (Watzlawick et al.) | Read silence while checking how much of its meaning is inferred | Level 10 |
| Media | Echo chamber (Sunstein) | One view only repeats what you believe while the noise rises | Level 11 |
| Argumentation | Principle of charity | Restate a claim in its strongest reasonable form before challenging it | Level 12 |
| Communication | Dialogue (Bohm) | One view holds the other's platform up (the Steelman) while the noise rises | Level 13 |
| Epistemology | Appeal to authority | Weigh expertise alongside method, scope and local knowledge | Level 14 |
| Political philosophy | Veil of ignorance (Rawls) | Choose a rule before learning which position in the community will be yours | Level 16 |
| Ethics | Ethics of care (Gilligan and later care ethicists) | Consider relationships and concrete needs alongside shared rules | Level 17 |
| Political philosophy | Overlapping consensus (Rawls) | Alternating views, the Steelman and a countdown: ground that holds for different reasons | Level 18 |
| Useful tools | Steelmanning | Unlockable ability: "strengthen" a platform of the other view so it holds | Gadget from level 12; required in levels 13, 17 and 18 |
| Useful tools | Socratic questions | Unlockable ability, e.g. reveal a route no lens shows | Idea |
| Fallacies | Slippery slope | A straw floor that promises one step leads all the way down; the route over a shared wall is the one left out | Level 15 |
| Philosophy | Plato's cave | A shadow level where what you see is not what is there | Idea |

## Scope for the jam

Submission closes 2026-12-01 13:37 PST. The campaign has three worlds, eighteen platform levels and eleven challenges across six challenge modes. The opening challenge is a rotating-angle shot toward the good; before voting, the player considers emotion and evidence, then selects desirable qualities from a variable list mixed with red flags. Campaign messages are split into thematic rounds of at most three, enforced by content validation. The jam release still needs the author's playthrough and submission on itch.io (see [Submission](submission.md)); concepts marked "Idea" remain outside the jam target.

## Direction beyond the jam prototype

The longer-term game should offer short, varied challenges that make players curious enough to try another one and share it. The traveler keeps learning across worlds, but SHIFT is a reusable mechanic rather than a requirement for every level or minigame. This is a design target beyond the current platformer, which now has keyboard and on-screen controls. See [Gameplay architecture](gameplay-architecture.md) for the proposed layers, first-release boundary and challenge brief.

## Open questions

- Art direction: pixel art painted in code (`src/draw.rs`) behind `build_bank` in `src/art.rs`, plus particle effects (`src/particles.rs`). The lenses differ by tile pattern as well as colour; third-party packs enter only through `src/external.rs` (see `assets/README.md`). For the larger game, each world should have a visual identity, and perspectives should change details, composition and meaning as well as colour.
- Sound: synthesized for now (`src/synth.rs`), behind `build_bank` in `src/audio.rs` so recorded audio can replace it without touching the rest of the game. The music's two lens versions are an idea worth keeping when real tracks arrive.
- Languages: Spanish (default), English and German are built in; a first visit follows the browser's language when it is English or German, and L or Settings switches. The German and Spanish texts have not been reviewed by native speakers.
- More challenge modes are catalogued for after the jam (hangman, crossword, reflective choice, classification of virtues and flaws; see [First Playable Slice](first-playable-slice.md)). Add them when a level needs them.
