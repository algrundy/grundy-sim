# 0006 — Crate layout, SCPM, adapters, and supporting surfaces

- Status: **Accepted** in full by the human lead on 2026-12-26.
- Date: 2026-12-26
- Decided by: the human lead. The items under "Fleshed out by the development agent" were written by a development agent and accepted with the rest.
- Subsystems: repository layout, all crates, the adapter framework, the CLI, storage, the UI
- Invariants: relies on 01, 02, 03, 05, 10, 11, 13, 16, 17, 23
- Builds on / supersedes: 0003 (Rust, Starlark, TOML), 0005 (harness, adapters, contracts). 0005's "harness" is **SCPM** here.

## Context

0005 decided that a harness drives runs through agent adapters and three contracts. It didn't decide how the code is organized, what supervises a run, how parts are swapped, or how a human looks at the results.

The lead set these directions on 2026-12-26:

- a supervisor like grundyoke's CPM, which proctors runs and handles crashes, errors and failures, **named SCPM**, the *Simulated Certified Project Manager*. It does in grundy-sim what CPM does in grundyoke. (CPM once stood for Codiak Project Manager; officially it now stands for *Certified Project Manager*.) The S keeps the name and the joke, and removes any doubt about which one is meant.
- **adapters as the main way to extend the sim**: agents, observers and storage all plug in as adapters, behind a superb adapter interface, so a part can be swapped without touching the core, including for one written in another language;
- contracts in their own crate;
- a Cargo workspace under `crates/`, and room for other languages later;
- one CLI for both projects: `grundyctl` as a base station that sends commands to grundyoke and grundy-sim, both running as servers;
- one UI, in grundyoke's desktop, where Wallace's lineage already lives;
- eventually, archives in object storage and an append-only ClickHouse for analysis (MinIO feeding ClickHouse has worked before);
- as few crates to maintain as is sensible.

## Decision

### Directed by the human lead

1. **SCPM supervises every run.** It owns each run's lifecycle and durable record, and turns crashes, errors and timeouts into recorded outcomes, not lost runs.
2. **Adapters are how the sim is extended.** Agents (Wallace, ideal observers, a guesser) and storage sinks are adapters, behind one well-designed adapter framework.
3. **Contracts live in their own crate**, `proto`.
4. **A Cargo workspace under `crates/`**, with room planned for other languages.
5. **Pack loading stays separate from adapters for now.** Once both exist, compare their jobs; packs may become an adapter role under a later record.
6. **One CLI for both projects: `grundyctl` as a base station.** grundyoke and grundy-sim run as servers, so their work isn't restarted for every command. `grundyctl` sends commands to both and does no simulation or investigation work itself. It's a relay. The projects stay separate, but they're coupled on purpose at the depth they need to work together, and the single client is the canary: if either server drifts, it breaks first.
7. **One UI, in grundyoke's desktop.** Sim dashboards live alongside Wallace's existing views of runs, receipts and threads, instead of in a second application.
8. **Object storage and ClickHouse are the intended analytics direction.**

### Fleshed out by the development agent

9. **Seven crates**, each created when its milestone starts, not up front:

   | crate | owns | depends on |
   |---|---|---|
   | `proto` | the contracts (0007): artifact bundle, answer record, trace extensions, manifests, the private truth record, **and the adapter protocol messages**. Versioned types, plus exported schemas for other languages | — |
   | `core` | deterministic RNG, `Pmf`, IDs, integer simulated time. Moved in from smallinv | `proto` |
   | `packs` | Starlark evaluation in a sealed interpreter, schema validation, digests (0003) | `proto`, `core` |
   | `engine` | world generation and rendering into artifact bundles. smallinv's generator first; social mechanisms later (0004) | `proto`, `core` |
   | `score` | answer metrics (0002) and conduct metrics (0005) | `proto`, `core` |
   | `adapters` | the **adapter framework** (decision 10) and the built-in adapters: agents `ideal` and `guesser`, a Parquet storage sink, later `grundyoke` | `proto`, `core` |
   | `scpm` | the run lifecycle and durable run records; **sole custody of ground truth**; turns failures into recorded outcomes; scores finished runs. **Also holds the server binary**, `grundy-sim` (`serve`, plus a few local commands for development such as `pack check`) | all of the above |

   Dependencies point one way: `proto` at the bottom, `scpm` at the top. The binary sits in `scpm` because it runs the run loop. Placing it lower (in `engine`, say) would make that crate depend on `scpm`, which depends on it: a cycle.

10. **The adapter framework.** One framework, typed roles on top:
    - **The framework, built once:** registration, configuration (TOML for flat settings, per 0003), version checks against `proto`, health checks, start and stop, budgets and timeouts. SCPM uses it for every adapter.
    - **Roles, each with its own small interface:**
      - **agent**: given a question, an artifact bundle and a budget, returns an answer record and a trace. Wallace (through grundyoke), ideal observers and the guesser are agents.
      - **sink**: given records SCPM chooses to store, writes them somewhere: Parquet files, MinIO, later ClickHouse.

      New roles (for example, packs as a source role) need their own record.
    - **The role decides what an adapter may receive.** An agent can never be given a truth record. The types enforce it. Sinks receive only what SCPM hands them. The truth archive stays SCPM's own.
    - **In process or out of process.** A Rust adapter implements its role's trait in process. An adapter in another language runs as a separate process and speaks the same messages as JSON lines over stdin and stdout, with the message schemas exported from `proto`. SCPM treats the two identically, and a misbehaving out-of-process adapter is killed and recorded as a failure, not a crash of SCPM.
    - **The ceiling is an adapter's score.** A pack declares its **reference agent** (its ideal observer). The ceiling is that agent's score on the same worlds. A reference agent carries tests showing it matches the exact computation on hand-worked cases.
    - **What stays core, as a rule of thumb:** if swapping it could change *what counts as a correct score*, it's core (`proto`, `core`, `packs`, `engine`, `score`, `scpm`). If it changes *who answers or where results go*, it's an adapter.
    - **Keeping it from becoming a junk drawer:** every adapter has exactly one role, a manifest (name, role, version, protocol version), and tests against its role's contract. Something that fits no role isn't an adapter. It needs a decision.

11. **SCPM, concretely.** For each run it records `queued → running → finished | failed | interrupted`, as grundyoke's CPM does, in one small SQLite database it alone writes. The steps are: generate the world and keep its truth record; hand the bundle to an agent adapter with a budget; collect the answer and trace; score them; hand the results to the configured sinks. A crash, a timeout, a malformed answer or an adapter that never stops each becomes a recorded outcome with a reason. Failures are data, and some are conduct metrics (0005). It runs as a **server** (`grundy-sim serve`, under systemd like grundyoke's `serve`) with a small local API for submitting runs, checking status and fetching results. Tests run the same SCPM in-process, with no server.

12. **Ground truth never leaves SCPM.** Bundles go to agents; truth records go only to the scorer, inside SCPM (invariant 10, 0005).

13. **Other languages.** Rust crates live under `crates/`. Out-of-process adapters written in another language live under a top-level `adapters/` directory (for example, `adapters/go-observer/`), created when the first one is needed. What makes that possible is `proto` exporting **language-neutral schemas** (JSON Schema for records and adapter messages, Arrow schemas for Parquet tables) to `schemas/`. Protocol Buffers aren't used: nothing crosses a network as an RPC (invariant 11).

14. **The base station, concretely.** `grundyctl` lives in grundyoke and gains a client for each server: grundyoke's existing interface, and grundy-sim's local API. Each client is small and swappable. The rules that keep it a relay:
    - it depends only on each server's **public interface and contracts** (for grundy-sim, the `proto` schemas), never on SCPM's or grundyoke CPM's internals, or on `engine`;
    - it holds no state beyond its configuration;
    - every command it sends is something the server's own API offers, so either server can still be driven without it.

    The grundyoke side needs its own grundyoke decision. grundy-sim's part is a stable, versioned local API and machine-readable output.

15. **Storage: the seam now, the infrastructure later.** The built-in Parquet sink writes through an object-store interface (the `object_store` crate covers a local directory and S3-compatible storage such as MinIO), with paths laid out by pack, run and date. Analysis starts with DuckDB over those files, as grundyoke's `preference` already does. Moving to MinIO is a sink configuration change. ClickHouse can read Parquet straight from S3-compatible storage, and a ClickHouse sink can be added as another adapter, so nothing in the core changes. MinIO and ClickHouse arrive when data volume or query needs show up (invariant 16), and the SER8's capacity for them is checked then (invariant 13).

16. **The UI: sim views in grundyoke's desktop.** grundyoke's desktop (Electron, grundyoke decision 0007) gains read-only views over what the sinks store: score against ceiling and floor per agent; reliability diagrams; conduct metrics; drill-down into one run (its bundle, answer, trace and score), linked to Wallace's own run and receipts for the same investigation. The views **never read the truth database**. They start after M6 in the happy-path roadmap, once there's real data. Until then, reports come from the CLI and DuckDB. The grundyoke side needs its own grundyoke decision.

## Alternatives

- **One interface for every kind of adapter.** Simplest. Rejected: it shrinks to what agents and sinks have in common, and could let an adapter that must never see the truth receive it. One framework with typed roles keeps the isolation.
- **Separate `observers` and `store` crates.** Considered in the first draft. Replaced by adapters at the lead's direction: two fewer crates, and both become swappable.
- **Naming the crate `cpm`, like grundyoke's.** Considered in the draft. Replaced by the lead with SCPM: the same name and joke, without ambiguity wherever both appear.
- **The binary in its own crate, or in `engine`.** Its own crate is one more to maintain. In `engine` it creates a dependency cycle. It lives in `scpm`.
- **One extension manager for packs and adapters now.** Deferred by the lead until both exist and their jobs can be compared.
- **Two separate CLIs.** Rejected by the lead: a higher bar for contributors, and drift between them goes unnoticed.
- **A CLI that links both repositories' internal crates** and runs their routines itself. Rejected: it couples the code, not just the contracts (invariant 11). The base station talks to public interfaces only.
- **A command dispatcher that runs each repository's binary** (`git`-style). Considered by the agent. Rejected by the lead in favour of a relay to servers.
- **A separate UI for grundy-sim.** Rejected by the lead: grundyoke's desktop already holds Wallace's lineage.
- **Protocol Buffers for contracts.** Rejected: designed for RPC, which the file boundary doesn't need.
- **MinIO and ClickHouse from the first slice.** Deferred: no data volume yet, and the sink seam makes adding them cheap.
- **Creating every crate on day one.** Rejected: empty crates are structure without need (invariant 16).

## Consequences

**Easier**
- Seven crates, each with one job and one direction of dependency.
- New observers, storage targets and agents, in Rust or another language, arrive as adapters without core changes.
- Small, isolated units: an adapter can be understood, written or reviewed without the whole project in mind.
- Failures can't vanish: every run ends in a recorded state.
- One CLI and one UI for both projects, with drift surfacing in one place.

**Harder**
- The adapter framework has to be designed well from the start, because everything leans on it.
- Two grundyoke decisions are needed: the grundy-sim client in `grundyctl`, and the sim views in the desktop.
- grundy-sim needs a stable, versioned local API from slice 1.

**Follow-up**
- grundy-sim: the adapter framework and protocol, version 1; SCPM's local API, version 1.
- grundyoke: `grundyctl` as the base station; sim views in the desktop.
- Later: MinIO and ClickHouse sinks; possibly packs as an adapter role.

## Revisions before acceptance

- 2026-12-26: the lead pushed back on the first draft's CLI and UI (a `git`-style dispatcher and a separate UI). Revised to the lead's direction: both projects run as servers; `grundyctl` relays to both through their public interfaces; the UI lives in grundyoke's desktop. The agent agreed: invariant 11 allows public interfaces, and the coupling is at the contract level, where it already exists.
- 2026-12-26: at the lead's direction, the supervisor is renamed CPM; observers and storage become adapters, with a framework and typed roles; the binary moves into the supervisor's crate (the lead suggested `engine`, which would create a dependency cycle). Seven crates instead of ten.
- 2026-12-26: at the lead's direction, CPM is named **SCPM** (Simulated Certified Project Manager) to remove the ambiguity with grundyoke's CPM. Accepted in full the same day.

## Implementation notes

- 2026-12-26 (M1): the `core` crate lives in `crates/core` but its package is named **`sim-core`**, because a crate named `core` collides with Rust's built-in `core` library. It doesn't depend on `proto` yet; that arrives with shared IDs.
