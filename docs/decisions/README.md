# Architectural decision records

Significant decisions are recorded here (invariant 18). Each record states the problem, the alternatives considered, the chosen approach, and its consequences. The structure follows grundyoke's `docs/decisions/`.

## Conventions

- One file per decision: `NNNN-short-title.md`, numbered sequentially.
- Status is one of: **Proposed** (an agent's or human's recommendation, not yet approved), **Accepted** (approved by a human), **Superseded by NNNN**, or **Rejected**.
- Agents may write *Proposed* records. Only the human lead can make a decision *Accepted* (see AGENTS.md, "Human authority").
- Architectural changes start here, before implementation. See [CONTRIBUTING.md](../../CONTRIBUTING.md) for the threshold.
- Do not rewrite an accepted record to reflect a new direction. Write a new record that supersedes it.
- Every record names the invariants it relies on or affects.

## Template

```markdown
# NNNN — Title

- Status: Proposed | Accepted | Superseded by NNNN | Rejected
- Date: YYYY-MM-DD
- Decided by: (human name/role, or "pending")
- Invariants: (numbers this record relies on or affects)

## Context
What problem is being solved, and what forces apply.

## Decision
What was decided.

## Alternatives considered
What else was considered and why it was not chosen.

## Consequences
What becomes easier, what becomes harder, what follow-up is required.
```

## Index

| # | Title | Status |
|---|---|---|
| [0001](0001-governance-and-initial-invariants.md) | Governance and initial invariants | Accepted for the directed items; Proposed for the rest |
| [0002](0002-questions-signals-and-metrics.md) | Questions, signals and metrics | Accepted 2026-12-25 (adds invariant 19) |
