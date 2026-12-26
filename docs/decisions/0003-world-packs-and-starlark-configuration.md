# 0003 — World packs and Starlark configuration

- Status: **Accepted** in full by the human lead on 2026-12-26. The directed items were accepted on 2026-12-25.
- Date: 2026-12-25
- Decided by: the human lead. The items under "Fleshed out by the development agent" were written by a development agent and accepted with the rest.
- Subsystems: pack loader, configuration, schemas, manifests, repository contents
- Invariants: relies on 01, 02, 03, 04, 05, 10, 16. Affects how 04 and 05 are carried out; changes neither.
- Builds on / supersedes: 0001, 0002. Replaces 0001's suggested "HBCUT canon as a fixed backbone" follow-up.

## Context

grundy-sim's repository is public on GitHub. Until now it held only design documents. The first world grundy-sim will generate draws on HBCUT, whose lore, characters and ARG secrets live in a private Obsidian vault. Invariant 10 already forbids publishing the secrets used for scoring. In practice, keeping them out depends on everyone remembering which files are which.

Decision 0001 suggested a follow-up record making "HBCUT canon a fixed backbone" of the sim. That would tie the engine to one story. The lead prefers an engine that knows nothing about any particular world, so it could later run something entirely different (an RF world, a plain test world like `smallinv`).

Invariant 04 puts world content and parameters in configuration. As worlds grow (dozens of people, events, places, traces, branches), flat formats get hard to read and keep consistent. YAML adds ambiguity (implicit typing, indentation), JSON has no comments, and TOML suits flat settings but not deep, repetitive structures. The lead asked whether configuration could be Python-like.

## Decision

### Directed by the human lead

1. **The engine is world-agnostic.** grundy-sim's code and repository contain mechanisms only: generation, rendering, observers, scoring. No story content.
2. **Worlds are packs kept outside the repository.** HBCUT's story stays in its private vault. grundy-sim loads a world pack from a path given at run time. HBCUT is one pack among possible others.
3. **Configuration is written in Starlark**, the same language grundyoke uses for recipes and policies.

### Fleshed out by the development agent

4. **What a world pack is.** A directory with Starlark files (`*.star`) that define the world's question families, signals, people, events, places, things and traces, in the structure of decision 0002 and the HBCUT ledger's event template. Its own manifest records a name, a version and a content digest. The pack decides *what exists*. The engine decides *how it's generated, rendered and scored*.
5. **Story can bleed in only through a pack.** If a world needs a mechanism the engine lacks (for example, a steganography carrier), the mechanism goes into grundy-sim as generic code under its own record. The story content that uses it stays in the pack.
6. **Starlark evaluates to plain data, and the data is what's validated.** grundy-sim runs a pack's Starlark in a sealed interpreter (no file system, network, clock or ambient randomness), gets a data structure, and checks it against a versioned schema (invariant 05) before generating anything. Randomness comes only from the run's seed, passed in explicitly (invariant 02).
7. **Manifests record both forms.** A run's manifest records the digest of the Starlark source and the digest of the evaluated, canonically serialized data (invariant 03). The evaluated data can be exported for inspection.
8. **Flat machine settings may stay TOML.** Where configuration is genuinely flat (inference endpoint, paths, thread counts), plain TOML is allowed. Worlds and experiments are always Starlark.
9. **Implementation:** the `starlark` crate (Meta's Rust implementation, used by the Buck2 build system), matching decision 0001's suggested Rust direction.
10. **Public repository contents:** engine code, schemas, generic documentation and, at most, a small synthetic example pack written for testing, with no HBCUT content. Scored secrets never enter the repository, private packs included (invariant 10).

## Alternatives

- **Real Python as configuration.** Familiar, and as expressive as anything. Rejected: a Python config can import `random` or `time` and quietly break reproducibility (invariants 01–03). It can read files and reach the network, so running someone else's pack is unsafe. And it needs an embedded Python runtime in a Rust engine.
- **YAML, JSON or TOML for everything.** Widely known and well tooled. Rejected for worlds: no functions or loops, so large worlds become copied blocks that drift apart. YAML's implicit typing and indentation add ambiguity. TOML is kept for flat settings (decision 8).
- **A custom domain-specific language.** Could fit worlds exactly. Rejected: it's a language to design, document and maintain alone (invariant 16), with no tooling.
- **HBCUT canon inside the repository** (0001's suggestion). Rejected: it couples the engine to one story and puts private lore one commit away from publication.
- **A private grundy-sim repository.** Avoids the publication risk without splitting worlds out. Rejected: it gives up the public engine, and still doesn't make the engine reusable for other worlds.

## Consequences

**Easier**
- The repository can stay public without risk to the story or the scored secrets.
- New worlds, including non-HBCUT ones, need no engine changes.
- Large worlds stay readable: a helper written once, like `firefighter(name, on_roster = True)`, replaces repeated blocks.
- Packs from other people can be run safely.
- One configuration language across grundyoke and grundy-sim.

**Harder**
- Starlark is less widely known than YAML or JSON, its standard library is small, and its error messages are basic.
- Packs need schema validation to catch what types would catch elsewhere.
- Two places to keep in step: the engine's schema and each pack.

**Containing the risk of Starlark.** If Starlark ever becomes a problem, only the front end is affected. Because packs evaluate to plain, schema-checked data (decision 6), a different front end (another language, or generated data files) can produce the same data, and the engine and existing manifests are untouched. Starlark is also not obscure in practice: it's the configuration language of the Bazel and Buck2 build systems.

**Follow-up**
- 0001's suggested follow-ups move again. The world-source record is replaced by this one. The others (simulate-then-render and the fact graph, real versus stub tools, trace and manifest formats, implementation language and first world family) keep their places in the queue, renumbered when written.
- The pack schema version 1, derived from decision 0002 and the HBCUT ledger's event template, needs its own record.
- A small synthetic example pack (`smallinv` as a pack) for tests and for the public repository.

## Acceptance

Accepted in full by the lead on 2026-12-26. The lead confirmed the language split: **Rust** for the engine, **Starlark** for worlds and experiments, and **TOML** only for genuinely flat settings.
