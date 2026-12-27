# grundy-sim happy-path roadmap

- Status: plan, not a decision. Milestones become binding only through their decision records (invariant 18).
- Date: 2026-12-26
- Relies on: decisions [0002](../decisions/0002-questions-signals-and-metrics.md)–[0005](../decisions/0005-how-grundy-sim-and-wallace-meet.md); the [build gameplan](build-gameplan.md).

The **happy path** is the shortest route to the first real result: *Wallace investigates a smallinv world, and grundy-sim scores it.* Nothing fancy, nothing optional. Every milestone below is about an evening's work and ends with something that runs.

---

## The trick that makes this easy: the first agent is the ideal observer

Before Wallace ever touches grundy-sim, the harness runs two built-in "agents" that need no grundyoke at all:

- **The ideal observer**: smallinv's detective, which you already wrote. It should score **at the ceiling**.
- **The guesser**: spreads probability evenly. It should score **at the floor** (guessing).

If the ideal observer lands at the ceiling and the guesser at the floor across 1,000 worlds, the whole pipeline is proven correct: packs, bundles, answers, scoring. **That's a built-in test of the harness.** When Wallace finally plugs in, any score between floor and ceiling means something, because the two ends are pinned.

---

## Milestones

Each one says what's **scaffolded** (written for you, as with smallinv), what **you write** (the exercises), what you'll **learn**, and when it's **done**.

### M0 — Two short decisions *(before any code)* ✅ done 2026-12-26

- **[0006](../decisions/0006-crate-layout-and-proctor.md) Crate layout, SCPM and adapters**: which crates exist, which way they depend on each other, what supervises a run, and how parts plug in.
- **[0007](../decisions/0007-contracts-v1.md) The contracts, version 1**: the truth record, artifact bundle, answer record and trace extensions, as envelope-plus-kind schemas. Only what smallinv needs.
- **You:** read them, push back, accept.
- **Done when:** both are Accepted. *(0006 and 0007 accepted 2026-12-26.)*

### M1 — The workspace, with smallinv's machinery moved in ✅ done 2026-12-26

- **Scaffolded:** an empty Cargo workspace matching 0006; tests that check determinism.
- **You write:** move `rng` and `pmf` from smallinv into the core crate (they're yours, and you know them). Fix what breaks.
- **Learn:** Cargo workspaces, crates depending on crates.
- **Done when:** `cargo test` passes in the new workspace, including your old smallinv tests. *(Done 2026-12-26: 17 tests pass, clippy clean. The lead had the agent do the move. The core package is `sim-core`, see 0006's implementation notes.)*

### M2 — smallinv as a Starlark pack

- **Scaffolded:** the Starlark plumbing (sealed interpreter, evaluate to data, schema check, digests). That's the fiddly part.
- **You write:** `packs/smallinv/world.star`: 20 people, three clue kinds and their rates, as Starlark. Then a second pack with different rates, without touching Rust.
- **Learn:** Starlark (Python-shaped, so it should feel familiar); config versus code.
- **Done when:** `grundy-sim pack check packs/smallinv` evaluates, validates and prints the digests.

### M3 — The artifact bundle

- **Scaffolded:** the bundle writer, the manifest, and the Parquet sink adapter.
- **You write:** the mapping from a world to an **observations table**: one row per clue, with person ID, clue kind and seen or not. And the rule that `owner` never goes in.
- **Learn:** what "the agent only sees artifacts" means in practice; Parquet; why IDs must be stable.
- **Done when:** a bundle for seed 1 opens in DuckDB, and the true owner is nowhere in it.

### M4 — The answer record and the scorer

- **Scaffolded:** the answer-record type and its file format.
- **You write:** the scorer. Port `score.rs` (posterior on truth, top pick, rank), then add **log score** and **Brier score**. Both are a few lines, explained in the comments with hand examples.
- **Learn:** proper scoring rules, the scores that reward honest confidence.
- **Done when:** the scorer's tests pass on hand-worked examples.

### M5 — The harness and two built-in agents

- **Scaffolded:** SCPM's run loop (pack → world → bundle → agent adapter → answer → score → sink) and the adapter framework.
- **You write:** the **ideal-observer adapter** (wrap your smallinv detective so it reads a *bundle*, not the world) and the **guesser adapter**.
- **Learn:** traits as seams; why the adapter keeps grundyoke swappable.
- **Done when:** `grundy-sim run --pack smallinv --agent ideal --worlds 1000` matches smallinv's milestone 2 numbers, and `--agent guesser` lands on the guessing line. **The pipeline is proven.**

### M6 — Calibration report

- **Scaffolded:** the report layout.
- **You write:** the reliability buckets (stated confidence against hit rate), as in the day 2 review.
- **Learn:** reliability diagrams, by building one.
- **Done when:** the ideal observer's report sits on the diagonal. That's the reference line every Wallace report will be compared with.

---

### Grundyoke track (in parallel, any time before M7)

| step | what | why |
|---|---|---|
| G1 | grundyoke 0027, slice 1: one stop reason per run, budgets in the profile | conduct metrics need stop reasons |
| G2 | a grundyoke decision, then its build: Wallace answers with probabilities over named options and cites receipts | the answer record has to come from somewhere |
| G3 | `env_id` and `temperament_digest` on sim traces | keeps sim habits labelled (0005, decision 9) |

---

### M7 — The grundyoke adapter

- **Scaffolded:** the calls to grundyoke's public interface (register the bundle as a dataset, open a thread with the question, wait for the run to stop, collect the answer and trace).
- **You write:** turning Wallace's answer into an answer record, and handling the ways a run can fail (no answer, budget exhausted, malformed probabilities). Each is a conduct metric, not a crash.
- **Learn:** integration at a file boundary; why failures are data.
- **Done when:** one Wallace run on one smallinv world produces a score.

### M8 — First real result *(slice 1 done)*

- **You:** run Wallace on 100 smallinv worlds. Read the conduct metrics: did it stay within policy, stop for the right reason, cite receipts?
- **Done when:** a short write-up with the numbers, the ceiling and the floor, and what surprised you.

### M9 — Wallace's calibration *(slice 2 done)*

- **You:** the M6 report, now for Wallace, next to the ideal observer's diagonal.
- **Done when:** you can say, with numbers, whether Wallace's 70% means 70%.

---

## Where this leaves Grisby

After M9 the pipeline is proven and Wallace has a measured baseline. Grisby (slice 4) then plugs into a working machine: it's "just" a richer pack with its own ideal observer.

## How to use this

- One milestone at a time. Don't read ahead into code that doesn't exist yet.
- Every milestone ends with something you can run and explain.
- Stuck means the milestone is too big. Split it, don't push through.
