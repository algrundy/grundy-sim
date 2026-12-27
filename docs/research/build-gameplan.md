# grundy-sim build gameplan

- Status: research note and plan, not a decision. Each step below becomes binding only through its own decision record (invariant 18).
- Date: 2026-12-26
- Relies on: decisions [0002](../decisions/0002-questions-signals-and-metrics.md), [0003](../decisions/0003-world-packs-and-starlark-configuration.md), [0004](../decisions/0004-grisby-first-world-social-mechanisms.md); the [question catalogue](question-catalogue.md).

Written for someone new to building simulations. It goes top down: what grundy-sim is for, the whole pipeline on one example, then the decisions to make, and the order to build in.

---

## 1. What it's for, in one paragraph

grundy-sim makes small, fake, complete worlds where **we know exactly what happened**, hides that truth, and gives an AI investigator only the traces a real investigator would find. Then it grades how close the investigator got, against the best possible reasoner. It's smallinv, scaled up: smallinv's world was "one hidden owner, 60 coin flips." Grisby's world is a town where things happen and people talk.

---

## 2. The whole pipeline, on one example

The running example: **the fertilizer rumor.** Franz and Jens argue at the co-op. Arthur overhears half of it. By Thursday half of Grisby believes Jens imports illegal Norwegian fertilizer.

```
 PACK (Grisby data)          ENGINE (grundy-sim code)                AGENT UNDER TEST
 who exists, traits,   →   1. simulate: what happened      (secret)
 places, event types       2. perceive: who saw what        (secret)
                           3. gossip: who told whom, what   (secret)
                           4. render: artifacts             → visible → investigates
                           5. score: agent vs truth, vs ideal observer
```

**Step 1 — simulate (the fact log).** The engine runs simulated days. Residents follow schedules, things happen. Each thing that happens is an **event** with a time, a place, the people involved, and what it changed:

> day 12, 14:10, co-op: argument between Franz and Jens about fertilizer. Changes: Franz's opinion of Jens drops.

The full ordered list of events is the **fact log**. It's the truth, and the agent never sees it. (In smallinv this was `world.owner`.)

**Step 2 — perceive (who knows what).** Not everyone sees everything. Arthur was at the co-op, so he perceives the argument, but only part of it. That's a parameter: maybe he catches 50% of what's said. What he *thinks* happened goes into his **beliefs**, and it can be wrong. This is where smallinv's clue rates (0.70 and 0.20) turn into something richer: *how likely is a bystander to notice, and to get it right?*

**Step 3 — gossip (beliefs spread).** On day 13 Arthur talks to Miller at the bait shop and passes his version on. Each retelling can **distort**, according to traits like gullibility or a taste for drama. By Thursday the story is "illegal Norwegian fertilizer." The engine records who told whom, when, and what was said. That's still secret.

**Step 4 — render (what can be found).** The engine turns the secret layers into **artifacts**, the only things the agent sees: a gossip snippet overheard at the diner, a "Grisby Gazette" letter to the editor, a co-op receipt showing Franz bought fertilizer, a call to a local radio show. Every artifact is generated from the fact log and beliefs, so nothing is invented that isn't backed by the truth, except deliberate decoys (catalogue C1).

**Step 5 — score.** The question: *who started the Norwegian-fertilizer rumor?* The agent answers with probabilities, as in smallinv. The engine grades them (log score, calibration, top pick, cost) next to an **ideal observer** that knows the true perception and gossip rates (decision 0002, invariant 19).

**The three secret-to-visible layers:** what happened → who believes what → what can be found. Every investigation question lives in the gaps between them.

---

## 3. What you already have

| piece | from | becomes |
|---|---|---|
| Bayesian updating, `Pmf`, sampling, intervals | smallinv, math-work | the ideal observer's machinery |
| ideal observer, many-worlds scoring, calibration | smallinv milestones 1–2 | the scoring layer, unchanged in spirit |
| definitions vs state; seeded RNG; event records with before/after; ordered interventions; determinism tests | `tithe-sim` | the core of steps 1 and 3 |
| residents, places, tone, episodes | Tithe vault | the Grisby pack's content |
| receipts, Parquet traces, Starlark policies | grundyoke | trace format (0012), configuration (0003) |

---

## 4. The decisions to make, in order

[Decision 0005](../decisions/0005-how-grundy-sim-and-wallace-meet.md) reordered this list: **the pipeline to Wallace comes before Grisby.** Each line is one record and the question it answers. Don't write the next until the previous is accepted.

| # | record | the question it answers |
|---|---|---|
| 0005 | **How grundy-sim and Wallace meet** *(written)* | Normal tools, a harness, one adapter, three contracts, two kinds of metric, and this order. |
| 0006 | **Crate layout** | Which crates: harness, adapter, contracts, scorer, pack loader, CLI? What moves in from smallinv and `tithe-sim`? (The language split is settled: 0003.) |
| 0007 | **The three contracts, version 1** | Exact schemas for the artifact bundle, the answer record, and the trace extensions (`env_id`, `temperament_digest`). |
| 0008 | **smallinv as the first pack** | The alt-account and tank worlds as Starlark packs; their tables; their ideal observers. |
| 0009 | **Conduct metrics and the policy experiment** | What counts as a violation, how stop reasons are judged, how planted instructions are placed. |
| later | **World model** | Events and the changes they cause, the event queue, integer time, the fact log, recording separate from simulating. (Drafted in discussion on 2026-12-26.) |
| later | **Perception, belief, gossip** | How bystanders notice and misremember; beliefs as distributions; how retelling distorts. |
| later | **Rumor origin** | Grisby's first question, its signals and ideal observer. |
| later | **Rendering for Grisby** | Tables first; text once grundyoke's document search (its plan 0008) exists. |

**On the grundyoke side, before slice 1 can score anything:** 0027's first slice (one stop reason per run, budgets in the profile); a decision on how Wallace answers with probabilities and cites receipts; bundles registered through the existing dataset path; `env_id` and `temperament_digest` on sim traces.

---

## 5. The build order: vertical slices

Each slice runs end to end and produces a score (invariant 17).

| slice | world | proves |
|---|---|---|
| 1 | **smallinv as a pack** (tables only) | the harness end to end, the three contracts, Wallace answering in probabilities, **policy** compliance |
| 2 | smallinv and tank worlds, many seeds | **calibration** of Wallace against a known ideal observer |
| 3 | traces from slices 1–2 | **preference**, validated on a second pack before adoption |
| 4 | **Grisby** | social mechanisms, the fertilizer rumor, calibration on harder evidence |
| 5 | sweeps across packs | **temperament** |

The fertilizer-rumor pipeline in section 2 is slice 4. Slices 1–3 need no social simulation, so they come first and give results early.

The milestone-by-milestone version of slices 1–2, with what's scaffolded and what you write, is the [happy-path roadmap](happy-path-roadmap.md).

---

## 6. What you'll need to learn along the way

You don't need all of this up front. Each item arrives with its slice.

| slice | concept | where it comes from |
|---|---|---|
| 1 | turning a world into tables Wallace can query | 0007, 0008 |
| 1 | agent budgets, stop reasons, tool traces | grundyoke 0027 and 0010 |
| 2 | calibration curves; correlated signals | smallinv milestones 3–4 |
| 4 | discrete-event simulation: a queue of events, integer time, state that events change | the world-model record; the idea fits in a page |
| 4 | the likelihood of an observation chain: "Arthur heard X and told Miller Y" | smallinv's likelihood, one level deeper |
| 4 | when exact Bayes is too slow: approximate observers | *Think Bayes* later chapters (MCMC) |

---

## 7. Guardrails

- **Decisions before code.** Every step above starts as a record (invariant 18; grundyoke 0017).
- **One slice at a time.** Slice 1 runs and scores before slice 2 begins.
- **No game.** Grisby content is only what a world run needs (0004).
- **Packs stay private.** No Grisby lore or scored secrets in this repository (0003, invariant 10).
- **When stuck on a model, simplify the world, not the scoring.** A tiny Grisby that's honestly scored beats a big one that isn't.

---

## 8. Agreed notes for the world-model record (for slice 4)

Discussed and agreed with the lead on 2026-12-26, to be written up when the world-model record is drafted:

- **Events are the only thing that changes state.** Every state change belongs to exactly one event (an argument; a mental event like Arthur deciding to tell Miller). That gives provenance for free: any belief can be traced back to the events that produced it, which is the answer to rumor-origin questions.
- **Jump, don't tick.** Discrete-event simulation: a queue of upcoming events ordered by (time, sequence number); time jumps from one event to the next. Cost grows with the number of events, not with simulated time, which makes million-year runs feasible.
- **Integer time.** `u64` milliseconds since the world began (about 584 million years of range). Never floating point.
- **Simulated time never touches the wall clock** (invariant 02). Speed is measured and recorded in the manifest as simulated days per real second.
- **Recurring things are scheduled events.** Different systems run at different cadences, each its own schedule.
- **Recording is separate from simulating.** The full fact log is kept for the window being scored; long runs keep summaries.
- **Deterministic ordering everywhere** (`BTreeMap`, not `HashMap`, wherever order can affect the world).
- **Entities can come and go** (residents age, leave, are born) so long runs stay possible, even though early slices never use it.
