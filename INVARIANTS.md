# grundy-sim — Foundational invariants

These are binding. Where any other document, decision, or piece of code disagrees with them, the invariants win. Report the disagreement; don't settle it silently.

Invariants change only through a decision record (invariant 18). Origin of each invariant is recorded in [decision 0001](docs/decisions/0001-governance-and-initial-invariants.md), except where an invariant names a later decision. Numbers are assigned in order of adoption, so a later invariant can sit in an earlier section.

## I. Determinism and reproducibility

### 01 — Deterministic wherever possible.

The same seed, the same configuration, and the same generator version must produce the same world, the same rendered artifacts, and the same scores, byte for byte.

Non-determinism is permitted only where the thing under test is itself non-deterministic, chiefly model inference, or where forcing determinism would prevent a test from measuring what it is meant to measure. Every such exception must be:

- declared in a decision record or in the configuration that enables it;
- isolated behind an explicit boundary, so the deterministic parts stay deterministic around it;
- recorded in the run's output (sampling parameters, model identity and digest, any seed the provider accepts).

World generation, rendering from facts, question generation, and scoring are never exceptions.

### 02 — One source of randomness, and no wall clock.

All randomness flows from a seeded generator passed explicitly through the code. There is no ambient or global RNG, and no hidden reseeding.

Generated worlds use simulated time only. The system clock may be read for run metadata (when a run happened), never to decide anything inside a world.

### 03 — Every output is reproducible from its recipe.

Every world, artifact set, question set, and trace file carries a manifest recording the seed, the digest of the configuration, the generator version or commit, and the content digests of its outputs. Anyone holding the manifest and the same version of grundy-sim can regenerate the output and verify the digests.

## II. Configuration over hard-coding

### 04 — Don't hard-code unless absolutely necessary.

World content (templates, canon, vocabularies), simulation parameters, mediums, tool costs, thresholds, and scoring rules live in versioned configuration or data files. Code holds mechanisms, not content.

A hard-coded value is acceptable only when it is a true constant of a format or contract (a schema version, a file magic, a protocol field name), or when a decision record justifies it. Either way it is named, defined once, and commented with its reason.

### 05 — Configuration is validated, not trusted.

Configuration is parsed against a schema. Unknown keys, missing required keys, and out-of-range values are errors that stop the run before any world is generated. A run never silently falls back to a default the user did not choose. Defaults that do apply are written into the run's manifest.

## III. Ground truth and evidence

### 06 — Ground truth is generated, never inferred.

Every planted fact, secret, and answer comes from the simulated fact graph. Scores are computed by querying that graph. No model, and no heuristic over rendered text, decides whether a planted fact was found.

### 07 — Simulate, then render.

Worlds are simulated as structured facts first, then rendered into mediums (documents, posts, records, transcripts, datasets). Every rendered artifact records which facts it renders.

A rendered artifact must not introduce a fact that is absent from the graph. Any rendering that could do so (for example, a language model writing prose) must be checked against the facts it was given, and an artifact that fails the check is rejected, not repaired silently.

### 08 — Synthetic is always labelled.

Every world, artifact, trace, and score is marked as synthetic in its metadata and its provenance. Nothing grundy-sim produces may be mistaken for real-world evidence, by a human or by grundyoke.

### 09 — Randomize structure, not only names.

Variation between worlds must include structure: the number of hops to an answer, where evidence sits, which mediums carry it, decoys, conflicting sources, missing data, and planted injections. A world family whose answers are always reachable by the same shape of path is a defect.

### 10 — Evaluation secrets stay private.

Canon (setting, factions, tone, the kinds of secrets) may be published. The specific secrets, answers, and worlds used to score agents must not be, because anything public can reach future model training data and invalidate the scores. Scored secrets are per seed.

### 19 — Scores carry their ceiling and their assumptions.

Every question ships with an ideal-observer baseline: exact (or recorded-approximate) Bayesian updating with the true signal model. Every score is reported with that ceiling, the guessing baseline, the number of worlds, and the signal model it assumed. No result is presented as evidence of real-world performance unless its signal model is grounded in real data, under its own decision record. Added by [decision 0002](docs/decisions/0002-questions-signals-and-metrics.md); mirrors grundyoke invariant 26.

## IV. Boundaries

### 11 — The interface with grundyoke is a file format and its public interfaces.

grundy-sim and grundyoke share no library code and depend on each other at no build time. grundy-sim exchanges data with grundyoke only through documented file formats (the trace schema in grundyoke's `docs/components/preference.md`, decision 0010, and any formats added by decision) and grundyoke's public operational interfaces (MCP).

A change to a shared format is a contract change for both repositories and requires a decision record in each.

### 12 — Model-agnostic.

Inference is reached through a configurable endpoint. No code path depends on a particular model, provider, or prompt quirk. Model identity is data recorded in every trace, never a branch in the code.

### 13 — Runs on a mini PC.

Everything except model inference must run on a mini PC without a discrete GPU. The reference machine is a Beelink SER8.

- Generation, rendering, orchestration, and scoring must not require a GPU.
- Memory use is bounded and documented. Large outputs are streamed to disk, not held whole in memory.
- Inference runs on a separate endpoint (the 4090 workstation, a rented GPU, or an API), named in configuration.
- A change that breaks this must be raised as a decision, not discovered later.

## V. Development

These mirror grundyoke's development invariants, so contributors meet the same rules in both repositories.

### 14 — Development must exercise the user-facing path.

A feature is demonstrated by running grundy-sim the way a user would: from configuration to world to run to trace to score. Isolated tests supplement this; they don't replace it.

### 15 — The developer must understand the system being built.

Nothing is complete because it compiles or passes tests. Its purpose, control flow, state, failure modes and trade-offs must be explainable, and agents must make that understanding available to the human.

### 16 — Complexity must be justified by demonstrated need.

No abstraction, service, language, or infrastructure for a hypothetical future requirement. Simpler alternatives are considered first, and the choice is recorded.

### 17 — Deliver complete vertical slices; remain removable.

Build one world family end to end before broadening. Components are designed so they can be replaced or removed without destabilizing the rest.

### 18 — Architectural change begins as a decision.

Changes to formats and contracts, repository boundaries, dependencies, the simulation or rendering model, scoring, or these invariants are proposed as a decision record before they are implemented. Invariants change only through such a record. This applies equally to the human lead, outside contributors, and development agents. When implementation contradicts a decision, return to the record; don't let the code become the decision.
