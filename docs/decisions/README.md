# Architectural decision records

Significant decisions are recorded here (invariant 18). Each record states the problem, the alternatives considered, the chosen approach, and its consequences. The structure follows grundyoke's `docs/decisions/` (grundyoke decisions 0017 and 0021), so both repositories read the same way.

## How to use this index

Read this index, not the whole archive. Find the records whose **subsystems** or **invariants** your task touches, and open those. Before proposing a dependency, mechanism, or format, check [Rejected and removed](#rejected-and-removed). If what you want is listed there, supersede that record first; don't quietly reintroduce it.

## Conventions

- One file per decision: `NNNN-short-title.md`, numbered sequentially.
- **Decision status** is one of:
  - **Proposed**: a recommendation, not yet approved;
  - **Accepted**: approved by the human lead;
  - **Superseded by NNNN**;
  - **Rejected**.

  Agents may write Proposed records. Only the human lead makes a record Accepted (AGENTS.md, "Human authority").
- **Implementation status** is tracked separately, in this index only:
  - **Not started**;
  - **Partial**: some slices are built;
  - **Implemented**: built and tested, but not demonstrated end to end, or not recorded;
  - **Verified**: demonstrated end to end (a world generated, run and scored), with the evidence linked.

  A decision can be Accepted and Not started. Update this column in the same change as the work. Never mark Verified without an evidence link.
- Architectural changes start here, before implementation. [CONTRIBUTING.md](../../CONTRIBUTING.md) sets the threshold.
- Do not rewrite an accepted record to reflect a new direction. Write a new record that supersedes it.
- Every record lists the alternatives it rejected and why. Add lasting rejections to [Rejected and removed](#rejected-and-removed).
- Every record names the invariants it relies on or affects.

## Template

```markdown
# NNNN — Title

- Status: Proposed | Accepted | Superseded by NNNN | Rejected
- Date: YYYY-MM-DD
- Decided by: (human name/role, or "pending"; say what the lead directed)
- Subsystems: (crates, components, documents, packs, or processes affected)
- Invariants: (the invariants it relies on or changes)
- Builds on / supersedes: (earlier records)

## Context
What problem is being solved, and what forces apply.

## Decision
What was decided.

## Alternatives
What else was considered, including options that add or keep a dependency, and why each was not chosen.

## Consequences
What becomes easier, what becomes harder, what follow-up is required.
```

Then add a row to the index below, with the implementation status **Not started**.

## Index

| # | Title | Decision | Implementation | Subsystems | Invariants | Builds on | What building it means |
|---|---|---|---|---|---|---|---|
| [0001](0001-governance-and-initial-invariants.md) | Governance and initial invariants | Accepted 2026-12-26 | Implemented (the documents exist; there is no code to check yet) | INVARIANTS.md, AGENTS.md, CONTRIBUTING.md, README.md, `docs/decisions/` | all | — | Nothing more to build. It's the rulebook every later record and line of code is checked against. |
| [0002](0002-questions-signals-and-metrics.md) | Questions, signals and metrics (adds invariant 19) | Accepted 2026-12-25 | Not started | scoring, observers, pack question and signal definitions | 02–06, 10, 16, 19 | 0001 | A scoring layer (log score, Brier, calibration, top pick, rank, cost); an ideal observer per question; the signal-floor and measurability checks; scores always reported next to guessing and the ceiling. smallinv is the prototype. |
| [0003](0003-world-packs-and-starlark-configuration.md) | World packs and Starlark configuration | Accepted 2026-12-26 | Not started | pack loader, configuration, schemas, manifests | 01–05, 10, 16 | 0001, 0002 | A Rust engine that runs a pack's Starlark in a sealed interpreter, validates the result against a schema, and records both digests in the manifest; TOML for flat settings; a small synthetic example pack for the public repo. |
| [0004](0004-grisby-first-world-social-mechanisms.md) | Grisby is the first world pack; social simulation is an engine mechanism | Accepted 2026-12-26 | Not started | engine social mechanisms, Grisby pack (private), build gameplan | 01–04, 06–09, 16, 17, 19 | 0002, 0003 | Engine mechanisms for residents, events, perception, belief and gossip; the Grisby pack's data; the first question family, rumor origin. The details come in 0005–0012 (see the [build gameplan](../research/build-gameplan.md)). |
| [0005](0005-how-grundy-sim-and-wallace-meet.md) | How grundy-sim and Wallace meet | Accepted (directed items); Proposed (details) | Not started | harness, agent adapter, the three contracts, answer and conduct metrics, build order | 01–03, 06–08, 10–13, 16, 17, 19 | 0002, 0003, 0004 | A harness that drives grundyoke through its public interfaces; one agent adapter; three versioned contracts (artifact bundle, answer record, trace); conduct metrics for policy; smallinv as the first pack; Grisby at slice 4. Needs grundyoke prerequisites first (0027 slice 1, an answer-format decision). |
| [0006](0006-crate-layout-and-proctor.md) | Crate layout, SCPM, adapters, and supporting surfaces | Accepted 2026-12-26 | Partial (M1: `proto` envelope and `sim-core`; see the roadmap) | all crates, adapter framework, CLI, storage, UI | 01–03, 05, 10, 11, 13, 16, 17, 23 | 0003, 0005 | Seven crates (`proto` at the bottom, `scpm` with the server binary at the top); SCPM records every run and alone holds the truth; one adapter framework with typed roles (agent, sink), in process or out of process in any language; language-neutral schemas; `grundyctl` (in grundyoke) relays to both servers; Parquet sink behind an object-store seam (MinIO and ClickHouse later); read-only sim views in grundyoke's desktop after M6. |
| [0007](0007-contracts-v1.md) | The contracts, version 1 | Accepted 2026-12-26 | Not started | `proto`, `engine`, `adapters`, `score`, `scpm`; grundyoke trace schema | 02, 03, 05–08, 10, 11, 19 | 0005, 0006 | Five records kept apart (truth, bundle, answer, trace, run manifest); every record is a small envelope plus a versioned kind, with free-text `notes` never read by scoring; adapter lineage in SCPM's run manifest; truth carries a provenance map and incidents (root events and their computable ripple); trace `touched` IDs give an attention breakdown by incident. smallinv's v1 shapes shown in full. |

## Rejected and removed

Options that a record deliberately rejected. Reintroducing one needs a record that supersedes the one named here.

| Option | Rejected by | Why, in short |
|---|---|---|
| Referencing grundyoke's rules instead of stating them here | [0001](0001-governance-and-initial-invariants.md) | Each repository states its own rules; shared ones are mirrored and say so. |
| Strict determinism everywhere, including model inference | [0001](0001-governance-and-initial-invariants.md) | Impossible for most model servers, and it hides the variation experiments measure. Exceptions are declared, isolated and recorded. |
| Requiring the 4090 for the whole pipeline | [0001](0001-governance-and-initial-invariants.md) | Generation and orchestration run on the mini PC; inference is a separate endpoint (invariant 13). |
| A count-only signal floor, or a ceiling test without a floor | [0002](0002-questions-signals-and-metrics.md) | Ten decoys pass a count; one strong signal passes a ceiling. Both checks are required. |
| Grading agents per signal; top pick right as the primary metric | [0002](0002-questions-signals-and-metrics.md) | Agents answer questions, not signals. Top pick throws away confidence. |
| Invented "realistic" signal rates before grounding data exists | [0002](0002-questions-signals-and-metrics.md) | False confidence. Grounding gets its own record; invariant 19 keeps claims honest until then. |
| Real Python as configuration | [0003](0003-world-packs-and-starlark-configuration.md) | Can import `random` or `time` and break reproducibility; unsafe for shared packs; needs an embedded runtime. |
| YAML or JSON for worlds; a custom DSL | [0003](0003-world-packs-and-starlark-configuration.md) | No functions or loops, so worlds drift into copied blocks; a DSL is a language to maintain alone. TOML stays for flat settings. |
| Story canon inside the repository; a private repository instead of packs | [0003](0003-world-packs-and-starlark-configuration.md) | Couples the engine to one story and risks publishing private lore; a private repo gives up the public engine. |
| HBCUT as the first world | [0004](0004-grisby-first-world-social-mechanisms.md) | Its ambiguity is by design, and scoring needs a known answer. Stays a candidate later pack. |
| A separate `tithe-sim` generator, or a shared social-sim library now | [0004](0004-grisby-first-world-social-mechanisms.md) | Two systems before either works; designing for two users before having one. A library can be extracted later. |
| Reviving `tithe-sim` as-is; building the Tithe game | [0004](0004-grisby-first-world-social-mechanisms.md) | Game-shaped, with no beliefs, perception or rendering. grundy-sim stays the simulator. |
| Simulation-only tools for Wallace | [0005](0005-how-grundy-sim-and-wallace-meet.md) | They train skills that only work in the simulator. |
| An experiment job type inside grundyoke; a general-purpose AI evaluation framework | [0005](0005-how-grundy-sim-and-wallace-meet.md) | Puts evaluation inside the thing evaluated; grundy-sim serves Wallace, generic only at the seams. |
| A CLI that links both repositories' internals; two separate CLIs; a separate grundy-sim UI; Protocol Buffers for contracts | [0006](0006-crate-layout-and-proctor.md) | Code-level coupling (invariant 11); a higher bar and hidden drift; a second place for Wallace's lineage; RPC machinery the file boundary doesn't need. |
| One interface for every kind of adapter | [0006](0006-crate-layout-and-proctor.md) | Shrinks to the common denominator and could let a truth-blind role receive the truth. One framework with typed roles instead. |
| One combined record for artifacts, events, answers and traces; events in the bundle; one ever-growing schema per contract; plain strings for disparate data | [0007](0007-contracts-v1.md) | The god object, and the answer key next to what the agent reads. New kinds are cheap; `notes` is for humans only. |
| Adapter lineage in the bundle or truth; agents reporting their own lineage | [0007](0007-contracts-v1.md) | Bundles must be identical across agents; truth is about the world; SCPM records what it launched. |
