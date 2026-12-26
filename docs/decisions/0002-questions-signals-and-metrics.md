# 0002 — Questions, signals and metrics

- Status: **Accepted** by the human lead on 2026-12-25, including invariant 19.
- Date: 2026-12-25
- Decided by: the human lead. The lead set the direction on 2026-12-25: keep questions, signals and metrics as separate layers, and require a floor of signals per question so that a question can be shown to be measurable. The details were written by a development agent.
- Subsystems: scoring layer, observers, question and signal definitions in world packs, INVARIANTS.md (invariant 19)
- Invariants: relies on 02, 03, 04, 05, 06, 10, 16. Adds invariant 19 (decision 6).
- Builds on / supersedes: 0001. Mirrors grundyoke invariant 26 (decision 0026).

## Context

The learning crate `grundycraft/research/smallinv` ran an ideal Bayesian detective against thousands of generated worlds: one hidden account owner among N people, and three yes/no clue kinds. Four results shape this record.

1. **The evidence sets a ceiling that no reasoner can beat.** With 40 people, the ideal detective's top pick was right 40% of the time. Three yes/no clues produce only 2 × 2 × 2 = 8 patterns, and people who share a pattern can't be told apart. About 15% of owners showed an innocent-looking pattern and ranked 11th or lower. With 1,000 people, the top pick was right 7% of the time.
2. **A good score is relative.** 40% is the best possible result with those clues, not a failing grade. A score only means something next to two reference points: guessing, and the best the evidence allows.
3. **Calibration was measurable.** The ideal detective's average confidence on its top pick (0.40) matched its hit rate (40%). Model-based agents won't get that for free, and the decision rules grundyoke intends to use (escalate, corroborate, publish) depend on it.
4. **Small differences need many worlds.** In one 1,000-world run, rank 2 beat rank 1 by luck. The order reversed at 10,000 worlds.

The words used in design discussions had also drifted. "Metric" was being used both for things the world gives off (writing style, image reuse) and for how an agent is graded (calibration). Mixing those leads to claims like "writing style matters," which is a statement about a world we designed, being read as a statement about an agent.

## Decision

### 1. Three layers, declared separately

Every experiment declares three things, each in configuration (invariant 04), and never in code:

| layer | what it is | examples |
|---|---|---|
| **Question** | a hidden truth the agent must recover, generated from the fact graph (invariant 06), with a defined answer form | "Who runs this account?" (one of N), "Are these two accounts one person?" (yes or no), "When did X first know about Y?" (a time) |
| **Signals** | the evidence the world gives off about that truth, each with a generative model: how often it appears under each hypothesis, and what it is correlated with | writing style, posting times, image reuse, shared follows |
| **Metrics** | how an agent's answers are graded against the truth | log score, calibration, top pick right, cost |

A result is always reported as "agent A, on question Q, with signal set S, scored M," never as "agent A is good at investigation."

### 2. A floor of signals per question

Each question ships with at least **five signals** (configurable, with five as the default) that together cover these situations:

- at least one **strong** signal: a likelihood ratio of 5 or more in at least one direction;
- at least one **weak** signal: both ratios between 0.5 and 2;
- at least one **lopsided** signal: strong when seen, weak when missing, or the reverse;
- at least one **decoy**: ratio 1 in both directions, meaning pure noise;
- once correlated signals are supported, at least one **correlated pair**, to test double-counting.

The floor isn't there for realism. It makes sure every question tests the situations a reasoner has to handle: red herrings, crowding, weak evidence, noise and, later, double-counting. A question with fewer signals may exist as a prototype, but it isn't used to compare agents.

### 3. A question is measurable only if its ceiling shows it

A signal count is only a proxy. Ten decoys would meet a count-only floor and measure nothing. So every question also ships with an **ideal observer**: exact Bayesian updating that uses the true signal model, like the smallinv detective. Its scores are the question's **ceiling**.

A question is measurable when, at its configured crowd size:

- the ceiling is **clearly above guessing**: its log score gain over the uniform prior is larger than the sampling wobble, and
- the ceiling is **not saturated**: the ideal observer's top pick is right well under 100% (95% by default). If even an ideal reasoner almost always wins, the question can't tell good agents from mediocre ones.

The ceiling, its thresholds and the number of worlds behind it are recorded in the question's manifest (invariant 03).

### 4. Per-signal diagnostics

Agents are graded per question, not per signal. Each signal still gets diagnostics, so we know it carries what we think it carries:

- its likelihood ratios, seen and missing;
- its base rate among non-matching hypotheses at the configured crowd size: how many bystanders show it;
- an **ablation**: the ideal observer's ceiling with that signal removed. A signal whose removal changes nothing is a decoy, whether or not it was meant to be one.

### 5. A fixed set of core metrics, with declared extras

Every question reports the same core metrics, so results can be compared across questions and domains:

- **log score** (primary): it rewards confident correct answers and punishes confident wrong ones hardest;
- **Brier score**;
- **calibration**: a reliability diagram (stated confidence buckets against hit rate) and its summary error;
- **top pick right** and **rank of truth**;
- **cost**: observations or tool calls used, plus tokens and wall time. Tokens and wall time are recorded as non-deterministic measurements (invariant 01).

Extra metrics are allowed, but must be **declared in the experiment configuration before it runs**. A metric chosen after seeing results can be reported only as exploratory.

Every metric is reported **next to guessing and the ideal ceiling**, along with the number of worlds and its sampling wobble. A bare number isn't a result.

These metrics don't depend on the domain. The same scoring layer serves investigation, RF and later robotics. Only questions and signals are domain-specific.

### 6. Invariant 19: scores carry their ceiling and their assumptions

Added to INVARIANTS.md, section III:

> **19 — Scores carry their ceiling and their assumptions.** Every question ships with an ideal-observer baseline. Every score is reported with that ceiling, the guessing baseline, the number of worlds, and the signal model it assumed. No result is presented as evidence of real-world performance unless its signal model is grounded in real data, under its own decision record.

This mirrors grundyoke invariant 26, "Statistical claims carry their model."

## Alternatives

- **A count-only floor of signals.** Simple, but ten noise signals would pass. Rejected as sufficient on its own. The count stays because it guarantees variety. The ceiling test (decision 3) proves measurability.
- **The ceiling test without a floor.** It proves a question is measurable, but a question with one strong signal could pass while testing nothing about red herrings or noise. Rejected: both are required.
- **Metrics per signal, scored per agent.** Agents answer questions, not signals, so per-signal grading would reward agents for describing evidence and not for reaching conclusions. Kept as diagnostics (decision 4).
- **Realistic signal rates from the start.** We don't have grounded rates yet, and inventing realistic-looking numbers would add false confidence. Rejected for now. Grounding is a later record, and invariant 19 keeps claims honest until then.
- **Top pick right as the primary metric.** Easy to read, but it throws away confidence (smallinv: right at 51% and right at 99% score the same). Rejected as primary and kept as a core secondary.

## Consequences

**Easier**
- Results compare across questions and domains on one scoring layer.
- A weak question is caught before agents are compared on it.
- Calibration, the property grundyoke's decision rules depend on, is measured from the first experiment.
- smallinv's ideal detective becomes the first reference implementation of an ideal observer.

**Harder**
- Every new question needs an ideal observer. For questions where exact updating is intractable, an approximate observer needs its own record.
- Experiments need enough worlds for the wobble to be small, which costs compute (invariant 13). smallinv's 10,000 worlds of 1,000 people took about 50 seconds, and the cost grows with crowd size times observations.

**Follow-up**
- 0001 listed suggested follow-ups numbered 0002–0006. This record takes 0002, and those suggestions move up by one when written.
- A record for the first question (attribution, carried over from smallinv) and its signal set.
- A record for correlated signals, which completes the floor in decision 2.

## Acceptance

Accepted by the human lead on 2026-12-25, including invariant 19. The lead noted that the invariant also serves HBCUT lore and the ARG-style elements (steganography among them): each puzzle's detectability can be measured against an ideal observer, and one observer implementation serves many generated runs.

Reconfirmed by the lead on 2026-12-26.
