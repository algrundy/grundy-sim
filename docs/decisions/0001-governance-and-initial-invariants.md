# 0001 — Governance and initial invariants

- Status: **Accepted** in full by the human lead on 2026-12-26. The directed items were accepted on 2026-12-24.
- Date: 2026-12-24
- Decided by: the human lead. The items under "Fleshed out by the development agent" were written by a development agent and accepted with the rest.
- Subsystems: INVARIANTS.md, AGENTS.md, CONTRIBUTING.md, README.md, `docs/decisions/`
- Invariants: all (this record establishes them)
- Builds on / supersedes: — (first record). Mirrors grundyoke's development invariants and decision structure (grundyoke 0017, 0021).

## Context

grundy-sim is the simulation environment for grundyoke: it generates synthetic investigation worlds with planted ground truth, runs agents against them, and writes traces that grundyoke's `preference` crate reads (grundyoke decision 0010). Until now the repository held only GitLab's template README.

grundyoke's experience is that work goes smoothly when it starts from invariants and decision records, for humans and AI agents alike (grundyoke decision 0017). grundy-sim should start the same way, before any code exists.

## Decision

### Directed by the human lead

1. **Deterministic wherever possible, except where it would get in the way of testing.** Becomes invariants 01–03.
2. **Don't hard-code unless absolutely necessary.** Becomes invariants 04–05.
3. **Must be able to run on a mini PC** (the Beelink SER8). Becomes invariant 13.
4. **Adopt grundyoke's decision-record structure** in `docs/decisions/`.
5. **AGENTS.md must require agents to check the invariants, always.**

### Fleshed out by the development agent

6. Invariant 01 interprets "except when it would get in the way for testing" as: non-determinism is allowed only where the thing under test is itself non-deterministic (model inference), or where forcing determinism would prevent the measurement. It must be declared, isolated, and recorded. World generation, rendering, question generation and scoring are never exceptions.
7. Invariants 06–10 (ground truth from the fact graph, simulate-then-render, synthetic labelling, structural randomization, private evaluation secrets) come from the design discussion of 2026-12-23 and the roadmap in `grundycraft/research`.
8. Invariants 11–12 restate grundyoke 0010's file-format boundary and grundyoke's model-agnosticism from grundy-sim's side.
9. Invariants 14–18 mirror grundyoke's development invariants 17–24, so contributors meet the same rules in both repositories.
10. AGENTS.md requires reading INVARIANTS.md in full at the start of every task, listing the invariants a task touches, stopping on any conflict, and checking the result against them before reporting done.
11. CONTRIBUTING.md defines the threshold for needing a decision record, adapted to grundy-sim (adds: introducing non-determinism, hard-coding, raising the hardware floor).
12. The GitLab template README is replaced with a short project README.

## Alternatives

- **Reference grundyoke's documents instead of copying them.** Fewer files, but contributors to grundy-sim would need to read another repository's rules and translate them. Rejected: each repository states its own rules; shared ones are mirrored and say so.
- **Strict determinism everywhere, including inference.** Impossible for most model servers, and it would hide exactly the variation the experiments measure. Rejected in favour of declared, isolated, recorded exceptions.
- **A higher hardware floor** (requiring the 4090 for everything). Rejected by the lead: generation and orchestration should run on the always-on mini PC, with inference as a separate endpoint.

## Consequences

**Easier**
- Every world and score can be regenerated and checked from its manifest.
- Agents from different vendors work against the same written rules.
- The SER8 can run the whole pipeline except inference.

**Harder**
- Every source of randomness must be threaded explicitly through the code.
- Content can't be hard-coded for speed; it has to live in configuration from the start.

**Follow-up decisions (suggested, not yet written)**
- 0002: World source: HBCUT canon as a fixed backbone, with per-seed variants.
- 0003: Simulate then render: the fact-graph model, simulated time, and the first mediums.
- 0004: Real grundyoke tools against generated data, versus stub tools.
- 0005: Trace and manifest formats, building on grundyoke 0010's schema.
- 0006: Implementation language (Rust recommended, to share format types with grundyoke) and the first world family.

## Acceptance

Accepted in full by the lead on 2026-12-26. The suggested follow-up records under Consequences are replaced by the list in [0004](0004-grisby-first-world-social-mechanisms.md).
