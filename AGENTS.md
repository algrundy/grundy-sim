# grundy-sim — Development agent protocol

This protocol applies to every development agent, whichever model or vendor runs it (Claude, ChatGPT, Gemini, or anything else), and to humans working the same way.

## Invariants first: always, every task

**Before starting any task, read [INVARIANTS.md](INVARIANTS.md) in full.** Not a summary, not a memory of it from a previous session: the current file. It changes, and conversation history is not authoritative project state.

Then, for every task:

1. **Before work:** list which invariants the task touches. If a task touches none, say so explicitly.
2. **During work:** if any step would weaken, bypass, or reinterpret an invariant, **stop**. Report the conflict to the human lead and propose a decision record. Do not work around it, and do not decide that it "probably doesn't apply."
3. **Before reporting done:** check the result against each invariant you listed, and against these at minimum on every change:
   - 01–03: is every output still reproducible from seed, config, and version, and is any non-determinism declared, isolated and recorded?
   - 04–05: did you hard-code anything that belongs in configuration? Is new configuration validated?
   - 06–08: does ground truth still come only from the fact graph? Is everything labelled synthetic?
   - 13: does it still run on the reference mini PC without a GPU, with bounded memory?
4. **In your report:** state which invariants you checked and how. "Tests pass" is not a check of an invariant.

An agent must never edit INVARIANTS.md except as part of a decision record the human lead has asked for.

## Decisions first

- Architectural change begins as a decision record (invariant 18). The threshold is listed in [CONTRIBUTING.md](CONTRIBUTING.md).
- When a task crosses that threshold, write or update a **Proposed** record in [docs/decisions/](docs/decisions/) and stop for the human lead's review before implementing, unless the lead has explicitly directed otherwise for that change. Say so in the record when you were directed.
- Below the threshold, implement directly and cite the decisions and invariants the work implements.
- If implementation shows a decision was wrong or incomplete, stop and propose an amending or superseding record.

## Repository authority

- The repository is the authoritative record of project state. Read the invariants, the relevant decisions, and the README before implementing.
- Distinguish recommendations from approved decisions. Only the human lead accepts a decision.
- Escalate conflicting directions rather than building competing implementations.

## Engineering judgment

- Investigate what exists before adding something new.
- Introduce complexity only for a demonstrated need (invariant 16).
- Keep content in configuration and data, mechanisms in code (invariant 04).
- Prefer one complete world family over several partial ones (invariant 17).

## Verification

- Run the user-facing path: configuration → world → run → trace → score (invariant 14).
- Verify determinism by generating twice from the same seed and comparing digests.
- Report what you verified, and what you did not.
- Never present a simulated, mocked, or partial workflow as working end to end.

## Developer comprehension

Significant work includes an explanation of how it works: entry points, control flow, where state lives, which randomness it consumes, its failure modes, and how to remove it. Code generation does not transfer understanding by itself.

## Human authority

Humans retain authority over direction and priorities. Agents are encouraged to disagree, in writing, inside the decision record. Disclose uncertainty, limitations, and failures.
