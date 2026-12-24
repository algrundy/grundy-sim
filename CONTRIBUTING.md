# Contributing to grundy-sim

grundy-sim is built **decisions first**, the same way as [grundyoke](https://gitlab.com/algrundy/grundyoke). Most contributions start as a written argument about a design, not as code. This applies the same way to the project lead, outside contributors, and AI development agents.

## Before you start

1. Read [INVARIANTS.md](INVARIANTS.md). Where anything disagrees with it, the invariants win.
2. Read [docs/decisions/](docs/decisions/).
3. Agents: follow [AGENTS.md](AGENTS.md).

## Does my change need a decision record?

**Yes, write one first** if your change would:

- change a file format or contract, especially anything grundyoke reads (the trace schema);
- change the simulation model, the rendering model, question generation, or scoring;
- add a dependency on another repository, a service, or a new language;
- introduce non-determinism anywhere (invariant 01);
- hard-code something that would otherwise be configuration (invariant 04);
- raise the hardware floor above the reference mini PC (invariant 13);
- change or add an invariant.

**No, go straight to a merge request** for bug fixes, tests, documentation, new content inside an existing world family's configuration, and work an existing decision already describes. Say which decision and invariants your change implements.

When unsure, write a short Proposed record.

## How to propose a decision

Copy the template in [docs/decisions/README.md](docs/decisions/README.md) to `docs/decisions/NNNN-short-title.md`, set **Status: Proposed** and **Decided by: pending**, add it to the index, and open a merge request with only the record. Only the project lead marks a record **Accepted**.
