# 0004 — Grisby is the first world pack; social simulation is an engine mechanism

- Status: **Accepted** in full by the human lead on 2026-12-26.
- Date: 2026-12-26
- Decided by: the human lead. The items under "Fleshed out by the development agent" were written by a development agent and accepted with the rest.
- Subsystems: engine (social simulation mechanisms), the Grisby world pack (private), `docs/research/build-gameplan.md`
- Invariants: relies on 01, 02, 03, 04, 06, 07, 08, 09, 16, 17, 19.
- Builds on / supersedes: 0002, 0003. Its follow-up list replaces 0001's.

## Context

Decision 0003 made grundy-sim world-agnostic: mechanisms live in the engine, story lives in packs outside the repository. It didn't choose the first world.

Two candidates exist, both the lead's own fiction:

- **HBCUT** (private vault `hbcut-vault`): an episodic surreal investigation game. Its design deliberately leaves the deepest truths ambiguous. Coherence is something the player *constructs*, not something discovered.
- **Tithe** (private vault `vaults/tithe`): a comedic town simulation set in **Grisby, Minnesota**. About 25–30 authored residents with traits, schedules, relationships, memories, beliefs and gossip, plus seasonal tourists. Its own design says the town must exist headless (`tithe-sim --days 100000`), with data defining residents and stateless systems simulating them.

Invariant 06 requires generated ground truth. A world whose answers are ambiguous by design can't be scored. Grisby, in contrast, produces investigation questions as a side effect of normal life. The Tithe docs' own example: Arthur overhears half an argument, and by Thursday half the town believes Jens is importing illegal Norwegian fertilizer. Who started it, through whom did it travel, and how did it change? Every rumor has a real origin in the simulation.

An earlier prototype, `grundycraft/tithe-sim` (about 740 lines of Rust, two commits, abandoned), already implements part of the Tithe architecture.

## Decision

### Directed by the human lead

1. **Grisby is grundy-sim's first world pack.** Its content stays in the private Tithe vault or a private pack directory, never in this repository (0003, invariant 10).
2. **Social simulation is an engine mechanism inside grundy-sim** ("option A"). Residents, events, perception, beliefs and gossip spread are generic engine code. Grisby supplies the people, places, traits and event types as pack data.
3. **grundy-sim stays the simulator. The Tithe game is not being built.** Work on Grisby is limited to the lore and data that world runs need.
4. **`tithe-sim` is a reference to harvest, not a dependency.** Useful ideas and code are brought across deliberately. Nothing depends on that repository.

### Fleshed out by the development agent

5. **What's worth harvesting from `tithe-sim`**, inventoried 2026-12-26:

   | from `tithe-sim` | use in grundy-sim |
   |---|---|
   | definitions and mutable state kept apart (`ResidentDefinition` vs `ResidentState`) | the same split: packs hold definitions; runs hold state |
   | one seeded generator owned by the simulator | already invariant 02 |
   | ordered external inputs (`Intervention`), same-day ties broken by order | scripted "episodes" that start a situation in a world |
   | event records listing their exact state changes, with before and after values | the seed of the **fact log**: ground truth as an ordered list of what happened and what it changed |
   | validation that refuses unknown fields and bad references | invariant 05 |
   | determinism tests (same inputs, same history) | a required test for every mechanism |

   What it lacks, and grundy-sim needs: places and time of day; **who witnessed what**; beliefs (as distributions); gossip that passes on, and distorts, what someone believes; and rendering into artifacts an agent can read. Its JSON resident files are replaced by Starlark packs (0003).

6. **Three layers in every world.** They mirror HBCUT's "world continuity, Mack's account, player knowledge" and smallinv's world/observer split:
   - **What happened**: the fact log. Generated, complete, secret. This is the ground truth (invariant 06).
   - **Who knows what**: each resident's perceptions and beliefs, including wrong ones. Generated from the fact log by perception and gossip mechanisms.
   - **What can be found**: rendered artifacts (overheard conversations, the town paper, a call log, receipts). Generated from the first two layers. This is all the agent under test ever sees (invariant 07).

   Investigation questions come from the gaps between layers: what residents believe compared with what happened, and what the artifacts show compared with either.

7. **The first question family is rumor origin** (catalogue A1, A3, A4 and A7 in combination): given the artifacts, which resident started a rumor, and how did it reach its current form? It's attribution with a timeline and unreliable sources, and the generator always knows the answer. It gets its own record meeting 0002's signal floor and ideal-observer requirement.

8. **Build order follows invariant 17:** the smallest complete slice first. A few residents, one rumor, no language model, an ideal observer and scores. Then rendering, then a real agent. The sequence is in `docs/research/build-gameplan.md`.

## Alternatives

- **HBCUT as the first world.** Better for hidden-message mechanics. Rejected as *first*: its ambiguity is designed in, and scoring needs a known answer. It stays a candidate later pack.
- **A separate `tithe-sim` world generator** whose logs grundy-sim reads ("option B"). Keeps a game-ready sim independent. Rejected: two systems to keep in step before either works, against invariant 16.
- **A shared social-sim library** used by grundy-sim and a future game ("option C"). Cleanest long term. Rejected for now: designing for two users before having one. It can be extracted later if the game is ever built, which is what invariant 23 (remain removable) allows.
- **Reviving `tithe-sim` as-is.** Rejected: it's small, game-shaped (mood meters, insults), and has no beliefs, perception or rendering. Its ideas are worth more than its code.

## Consequences

**Easier**
- A first world with endless seeded variations and a clean ground truth.
- Social mechanisms built once, usable later by the game if it ever happens.
- A comedic, harmless setting: no real people, no trauma (invariant 08).

**Harder**
- Social simulation is a real modelling problem: perception, belief and gossip need their own decisions.
- Grisby's content needs a pack schema before any world runs (follow-up below).

**Follow-up records**, in the order of `docs/research/build-gameplan.md`:
- 0005 The world model: entities, events, the fact log, simulated time.
- 0006 Crate layout (the language split is settled by 0003's acceptance).
- 0007 World pack schema, version 1.
- 0008 Perception, belief and gossip mechanisms.
- 0009 The first question family: rumor origin.
- 0010 Rendering, version 1: which artifacts exist, and how they're produced.
- 0011 Agent runs: real grundyoke tools against generated worlds, or stubs.
- 0012 Trace and manifest formats, building on grundyoke decision 0010.

These replace the follow-up list in 0001, which this record and 0002–0003 have overtaken.

## Acceptance

Accepted in full by the lead on 2026-12-26, the same day it was written.
