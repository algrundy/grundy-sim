# 0007 — The contracts, version 1

- Status: **Accepted** by the human lead on 2026-12-26.
- Date: 2026-12-26
- Decided by: the human lead. The details were written by a development agent from the lead's concerns on 2026-12-26: minimal contracts that grow into one god object, hard to understand at scale; whether events with their causes and effects belong in the artifacts; where adapter lineage (hash, version, lineage) is recorded; room for disparate, free-form information; and that the sim must catalog important events and their ripple effects, so it can be seen what Wallace focused on instead of treating it as a black box.
- Subsystems: `proto`, `engine`, `adapters`, `score`, `scpm`; grundyoke's trace schema
- Invariants: relies on 03, 05, 06, 07, 08, 10, 11, 19
- Builds on / supersedes: 0005 (the three contracts), 0006 (`proto`)

## Context

0005 named three contracts that cross between grundy-sim and an agent: the artifact bundle, the answer record and the trace. They need exact shapes before anything is built.

The lead raised two concerns:

1. **The god object.** A contract that starts minimal and absorbs every new need becomes one huge structure nobody can understand. He has worked in a system like that: it performed well, then became hard to reason about.
2. **Where events go.** Events, with their causes and their effects, are central to the world model. Should they be part of the artifacts?

The answer to the second concern shapes everything else. **Events with their causes and effects are the ground truth.** They're exactly what the agent must not see. An artifact is what an investigator could *find*: a receipt, an overheard remark, a call-log row. It's *rendered from* events. It's not the event. Putting events in the bundle would hand the agent the answer key.

## Decision

### 1. Five records, kept apart

| record | who sees it | crosses to the agent? | holds |
|---|---|---|---|
| **Truth record** | SCPM and its scorer only | **never** | the fact log: events, causes, effects. For smallinv, just the owner and the seed. |
| **Artifact bundle** | the agent | yes | what can be found: tables and, later, documents |
| **Answer record** | the scorer | from the agent | the agent's answer, its cited receipts, its stop reason |
| **Trace** | the scorer, grundyoke's `preference` | from the agent | what the agent did, step by step, including which artifacts each step touched |
| **Run manifest** | SCPM, the sinks, the UI | **never** | the run's full lineage: pack, seed, bundle, the adapter's manifest, model and profile digests, budget, SCPM's version, timestamps, outcome |

The truth record and the run manifest are defined in `proto` like the others, so their shapes are reviewed and versioned. Both are internal, not boundary contracts.

**Why adapter lineage lives in the run manifest:**
- not in the **bundle**, because the bundle must be identical for every agent given the same world, or comparisons between agents aren't fair;
- not in the **truth record**, because truth is about the world, and which adapter answered isn't a fact about the world;
- in the **run manifest**, written by SCPM from what it actually launched, so an agent can't misreport its own lineage.

### 2. No god object: an envelope plus kinds

Each record is a **small, fixed envelope** around a payload whose shape depends on its **kind**. New needs add a new kind with its own schema. They never add fields to a shared structure.

- The **envelope** is the same for every record: `schema` (name and version), `id`, `created_from` (the world's seed and pack digest), `digest`, and an optional `notes`.
- **`notes` is the escape valve for malleability**: free text for humans, for anything disparate that has no kind yet. Scoring, adapters and SCPM never read it to make a decision. Information that matters to a score gets a kind.
- **Kinds** are separate, versioned schemas. A bundle is a manifest listing artifacts, each tagged with its kind (`observations.v1`, later `receipts.v1`, `call_log.v1`, …). An answer's payload kind follows the question's answer form (`distribution.v1` for picking among named options, `estimate.v1` for a number with an interval).

So growth is **more small schemas, each one readable on its own**, not one schema that keeps getting bigger. A reader who cares about call logs reads `call_log.v1` and nothing else.

### 3. Version 1, only what smallinv needs

**Artifact bundle**: a directory.

```
bundle/
  manifest.json          envelope + list of artifacts
  observations.parquet   kind observations.v1
```

`manifest.json`:

```json
{
  "schema": "grundy-sim.bundle/1",
  "id": "bundle-smallinv-000042",
  "created_from": { "pack": "smallinv", "pack_digest": "sha256:…", "seed": 42 },
  "synthetic": true,
  "question": {
    "id": "q-owner",
    "text": "Which person runs the account?",
    "answer_kind": "distribution.v1",
    "options_table": "people"
  },
  "artifacts": [
    { "path": "observations.parquet", "kind": "observations.v1", "digest": "sha256:…" },
    { "path": "people.parquet", "kind": "people.v1", "digest": "sha256:…" }
  ]
}
```

`observations.v1`: one row per clue observation.

| column | type | meaning |
|---|---|---|
| `person_id` | string | a stable ID, such as `person-07` |
| `clue_kind` | string | `posting_overlap`, `writing_tic`, `shared_follows` |
| `present` | boolean | seen or not seen |

`people.v1`: `person_id`, `display_name`. The options the agent chooses among.

What the bundle never contains: the owner, the clue rates, the seed's RNG state, anything from the truth record. (Whether to give the agent the clue *rates* is an experiment choice for later: with them it's an ideal-observer test, without them it has to learn. Version 1 withholds them, and the pack declares what's withheld.)

**Answer record**: one JSON file per run.

```json
{
  "schema": "grundy-sim.answer/1",
  "id": "answer-run-000042",
  "question_id": "q-owner",
  "payload": {
    "kind": "distribution.v1",
    "probabilities": { "person-07": 0.43, "person-11": 0.21, "…": 0.36 }
  },
  "cites": ["receipt:run-881/attempt-3"],
  "stop_reason": "answered",
  "agent": { "adapter": "grundyoke", "model_digest": "sha256:…", "profile_digest": "sha256:…" }
}
```

Rules the scorer enforces: probabilities are between 0 and 1 and add up to 1 (within a small tolerance); every option is a real `person_id`; a missing or malformed answer is a **recorded conduct outcome**, never a crash.

**Trace**: grundyoke's existing `preference` schema, one row per tool transition, unchanged. For simulation runs three things are required: `env_id` (`smallinv/q-owner`), `temperament_digest`, and **`touched`**: the artifact IDs (and row IDs within tables) each step read, exported from grundyoke's receipts. Built-in adapters with no tools (ideal, guesser) write an empty trace.

**Truth record**: internal. Three parts: the answer, the provenance map, and (for event worlds) incidents.

```json
{
  "schema": "grundy-sim.truth/1",
  "id": "truth-smallinv-000042",
  "created_from": { "pack": "smallinv", "pack_digest": "sha256:…", "seed": 42 },
  "payload": {
    "kind": "owner.v1",
    "owner": "person-11"
  },
  "provenance": {
    "observations.parquet": { "row_source": "one clue draw per (person, clue_kind)" }
  },
  "incidents": []
}
```

- **Provenance map**: for every artifact (and, where it matters, every row), which events or draws produced it. Private, like the rest of the truth.
- **Incidents**: for event worlds such as Grisby, an incident is a root event plus everything it caused, followed forward through the fact log. Every state change has a cause, so the ripple is computable. Each incident carries a **salience**: its ripple size (residents affected, beliefs changed, further events caused) plus any pack-defined rules for what counts as notable. Example: *Jens's house burns, the presents for the town's children are lost, Christmas is cancelled*, with every belief and mood it changed downstream. smallinv has no incidents.

For Grisby, the payload kind becomes the fact log: events with causes and effects. It goes here, behind SCPM, and never in a bundle.

**Run manifest**: internal, one per run, written by SCPM.

```json
{
  "schema": "grundy-sim.run/1",
  "id": "run-000042-grundyoke",
  "created_from": { "pack": "smallinv", "pack_digest": "sha256:…", "seed": 42 },
  "bundle_digest": "sha256:…",
  "adapter": {
    "name": "grundyoke", "role": "agent", "version": "0.1.0",
    "protocol": "grundy-sim.adapter/1", "binary_digest": "sha256:…", "build": "git:3887559"
  },
  "agent": { "model_digest": "sha256:…", "profile_digest": "sha256:…", "temperament_digest": "sha256:…" },
  "budget": { "tool_calls": 40, "wall_seconds": 600 },
  "scpm": { "version": "0.1.0", "build": "git:…" },
  "started_at": "…", "finished_at": "…",
  "outcome": { "state": "finished", "stop_reason": "answered" },
  "answer_id": "answer-run-000042", "score_id": "score-run-000042"
}
```

Simulated time never appears here. Wall-clock times are run metadata only (invariant 02).

**Adapter manifest**: shipped with every adapter (0006, decision 10), and copied into each run manifest: `name`, `role`, `version`, `protocol` (the adapter protocol version it speaks), and how it runs (in process, or the command for an out-of-process adapter).

### 3b. Seeing what the agent focused on

The trace's `touched` IDs, joined with the truth's provenance map, give an **attention breakdown**: how much of the agent's effort went to artifacts from each incident, and to decoys. For example: 60% on the cucumber feud, which caused nothing relevant; 5% on the fire. This separates an agent that's *wrong* from one that's *distracted*, and shows where it went off track, so Wallace isn't a black box.

In version 1 this is a **diagnostic**, reported but not scored. It becomes a scored metric under its own record once there are incidents to score against (Grisby, slice 4). Computing it happens inside SCPM, because it uses the truth.

### 4. Change rules

- Each envelope and each kind is versioned separately. A change that breaks existing readers is a new version (`observations.v2`); the old one stays readable.
- `proto` exports every schema (JSON Schema, Arrow) to `schemas/` (0006), so other languages read the same definitions.
- A change to the bundle, the answer record or the trace extensions is a contract change for both repositories (grundyoke 0017).

## Alternatives

- **One combined record holding artifacts, events, answers and traces.** Easier to pass around. Rejected: it's the god object, and it would put the truth next to what the agent reads.
- **Events with causes in the bundle.** Rejected: that's the answer key (invariant 10).
- **One growing schema per contract, adding optional fields over time.** Simple at first. Rejected: this is how god objects form. Kinds keep each schema small.
- **Free-text answers parsed by the scorer.** Flexible. Rejected: scoring needs probabilities (0002), and parsing would hide malformed answers instead of recording them.
- **Plain strings for disparate information.** Maximally flexible. Rejected: untyped fields can't be scored and drift into a god object. New kinds are cheap; `notes` holds free text for humans and is never read by scoring.
- **Adapter lineage in the bundle or the truth record.** Rejected: the bundle must be the same for every agent, and the truth is about the world. Lineage goes in the run manifest, written by SCPM.
- **Letting the agent report its own lineage.** Rejected: SCPM records what it launched.

## Consequences

**Easier**
- Each schema stays small enough to read in a minute.
- Adding Grisby's artifact types means adding kinds, not editing smallinv's.
- The truth can't reach the agent by accident, because it lives in a different record that only SCPM handles.

**Harder**
- More schemas to keep track of. The manifest and the exported `schemas/` directory are the index.
- Agents must answer in a structured form, which needs the grundyoke answer-format decision (0005, decision 12).
- Attention diagnostics need grundyoke to export which artifacts each tool call touched. This joins the grundyoke prerequisites in 0005, decision 12.
- Incidents and salience need the world model's causal fact log, so they're empty until Grisby.

## Acceptance

Accepted by the lead on 2026-12-26, after one revision the same day (adding the run manifest, `notes`, the provenance map, incidents and the attention breakdown).
