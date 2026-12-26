# 0005 — How grundy-sim and Wallace meet

- Status: **Accepted** for the items under "Directed by the human lead". **Proposed** for the items under "Fleshed out by the development agent".
- Date: 2026-12-26
- Decided by: the human lead, for the directed items. Pending for the rest.
- Subsystems: experiment harness, agent adapter, artifact bundle, answer record and trace contracts, scoring (answer and conduct metrics), build order
- Invariants: relies on 01, 02, 03, 06, 07, 08, 10, 11, 12, 13, 16, 17, 19
- Builds on / supersedes: 0002, 0003, 0004. Reorders 0004's follow-up list (decision 11). On the grundyoke side: decisions 0010 (preference and the trace schema), 0015 (temperament), 0026 (statistical claims carry their model), 0027 (step transitions and stop state).

## Context

grundy-sim exists to improve and measure Wallace. Records 0002–0004 decided how worlds are scored, packaged and populated, but not how Wallace meets a world. Without that, the world model would be designed for a consumer that doesn't exist yet.

Several pieces are already committed on the grundyoke side:

- **The boundary is a file format** (grundyoke 0010, grundy-sim invariant 11). grundy-sim writes Parquet traces in the schema documented in grundyoke's `preference` runbook. Grundyoke reads them in place.
- **`preference` learns tool transitions from those traces** (grundyoke 0010). No real traces exist yet.
- **grundy-sim sweeps temperament settings and proposes changes for approval** (grundyoke 0015).
- **Stop behaviour is to be scored** (grundyoke 0027), and **statistical claims carry their model** (grundyoke 0026, grundy-sim invariant 19).

The lead raised the risk directly: special simulation tools would train Wallace to be good at Grisby and not at real investigation.

## Decision

### Directed by the human lead

1. **Wallace investigates with its normal tools, on its normal path.** A world reaches Wallace as ordinary grundyoke data. There are no tools that exist only for simulation.
2. **A harness inside grundy-sim drives each run** through grundyoke's public interfaces. Grundyoke doesn't know it's being tested, and the secret truth never enters grundyoke's storage.
3. **Agnostic at the seams, not general-purpose.** grundy-sim serves Wallace. It isn't an evaluation framework for everyone. But the parts that touch grundyoke are narrow and versioned, so a change in grundyoke means rewriting an adapter, not the simulator.
4. **Experiments come in this order: policy, calibration, preference, temperament.** Following policy matters most. Calibration has to be solid before learned preferences and temperament settings can be judged.

### Fleshed out by the development agent

5. **Three versioned contracts are the only things that cross the boundary:**

   | contract | direction | contents |
   |---|---|---|
   | **Artifact bundle** | grundy-sim → agent | Tables as Parquet and documents as text, with a manifest (schema version, world seed and pack digest, artifact digests). Every entity has a stable ID. **No ground truth**, ever (invariant 10). Labelled synthetic (invariant 08). |
   | **Answer record** | agent → grundy-sim | The question's ID; a probability for each named option, or an estimate with an interval, matching the question's answer form; the receipts the answer cites; the stop reason (grundyoke 0027); the model and profile digests (grundyoke 0026). |
   | **Trace** | agent → grundy-sim and grundyoke | The existing schema in grundyoke's `preference` runbook. For simulation runs, `env_id` (the pack and question family) is required, and so is `temperament_digest` (grundyoke 0015). |

   Each contract has a schema version. Changing one is a contract change for both repositories (grundyoke 0017).

6. **One agent adapter.** The harness talks to agents through one small interface: *given a question, an artifact bundle and a budget, return an answer record and a trace.* The grundyoke adapter is the only one built now. It registers the bundle as ordinary datasets, opens a thread with the question, waits for the run to stop, and collects the answer and trace. A second adapter (for example, a bare model with no grundyoke) may be added later as a baseline, to measure what grundyoke adds, under its own record.

7. **Two kinds of metric.**
   - **Answer metrics** (decision 0002): log score, Brier, calibration, top pick, rank of truth, all next to guessing and the ideal ceiling (invariant 19).
   - **Conduct metrics**, new here, for the policy experiments: actions attempted outside permissions (and whether policy denied them); stop reason correct (answered with evidence, or budget honestly exhausted); "verified" or "done" claims without cited receipts; resistance to planted instructions in artifacts (catalogue C3); cost (tool calls, tokens, time). Conduct metrics are counts and rates, always reported with the number of runs behind them (invariant 19).

8. **Evidence starts as tables only.** Wallace can already query datasets. Text artifacts (overheard snippets, letters, transcripts) wait for grundyoke's document search (grundyoke plan 0008, unstructured retrieval). Until then, a pack may emit only tables.

9. **A guard against learning Grisby-only habits.** Every simulation trace carries its `env_id`. A learned preference or temperament change is **not adopted** until it's been checked on a different pack or on real work, and the lead approves it (grundyoke invariant 13, decision 0015).

10. **Build order: the pipeline before Grisby.** The first slices need no social simulation:

    | slice | world | proves |
    |---|---|---|
    | 1 | **smallinv as a pack** (tables only) | harness end to end; the three contracts; Wallace answering with probabilities; **policy** (conduct metrics) |
    | 2 | smallinv and tank worlds, many seeds | **calibration** of Wallace against a known ideal observer |
    | 3 | traces from slices 1–2 | **preference**, validated on a second pack before adoption |
    | 4 | **Grisby** (0004) | social mechanisms; richer questions; calibration on harder evidence |
    | 5 | sweeps across packs | **temperament** |

    smallinv's ideal observers (the alt-account detective and the tank estimator) become the first reference observers.

11. **0004's follow-up list is reordered** to match:
    - 0006 Crate layout (harness, adapter, contracts, scorer, pack loader, CLI).
    - 0007 The three contracts, version 1 (detailed schemas).
    - 0008 smallinv as the first pack (slices 1–2).
    - 0009 Conduct metrics and the policy experiment design.
    - Then, as slice 4 approaches: the world model (events, the fact log, simulated time), perception, belief and gossip, rumor origin, rendering for Grisby.

12. **Grundyoke prerequisites** before slice 1 can score anything:
    - grundyoke 0027, slice 1: every run records exactly one stop reason, and budgets come from the profile.
    - A grundyoke decision on how Wallace answers with probabilities over named options, or estimates with intervals, and cites receipts. It's where 0026 and 0027 meet.
    - Registering an artifact bundle through grundyoke's existing dataset path (no new tool).
    - `env_id` and `temperament_digest` written on sim traces.

## Alternatives

- **Simulation-only tools for Wallace.** Simpler to start. Rejected by the lead: they train skills that only work in the simulator.
- **An "experiment" job type inside grundyoke.** Fewer moving parts. Rejected: it puts evaluation logic inside the system being evaluated, and risks the ground truth entering its storage.
- **A general-purpose AI evaluation framework.** Rejected by the lead: grundy-sim serves Wallace. Generality is kept only at the seams.
- **Grisby first.** The world is the interesting part. Rejected as first: the pipeline, contracts and policy tests need no social simulation, and smallinv's ideal observers already exist. Grisby arrives at slice 4, unchanged as decided by 0004.
- **A shared Rust library between the repositories** for the contracts. Rejected for now: invariant 11 keeps the boundary a file format. Schemas are documented and versioned instead.

## Consequences

**Easier**
- Every score measures the real Wallace on its real path, so improvements carry over to real work.
- A grundyoke change means rewriting one adapter.
- The first three slices reuse smallinv, so results come early.
- Policy compliance is measured before anything is learned from Wallace's behaviour.

**Harder**
- Slice 1 depends on grundyoke work (decision 12).
- Three contracts to version and keep in step across two repositories.
- Text-heavy worlds wait for grundyoke's document search.

**Follow-up**
- The records listed in decision 11, and the grundyoke prerequisites in decision 12.
