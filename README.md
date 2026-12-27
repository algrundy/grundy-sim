# grundy-sim

Simulation environment for [grundyoke](https://gitlab.com/algrundy/grundyoke). grundy-sim generates synthetic investigation worlds with planted ground truth, runs agents against them, and writes traces and scores that grundyoke reads.

**Status:** milestone M1 of the [happy-path roadmap](docs/research/happy-path-roadmap.md). The workspace exists with its first two crates; nothing simulates yet. The project is designed decisions first.

## Build

```sh
cargo test          # all crates
cargo clippy --all-targets
```

| Crate | Directory | Contents |
|---|---|---|
| `proto` | `crates/proto` | The contracts (decision 0007). So far: the record envelope. |
| `sim-core` | `crates/core` | Deterministic RNG, `Pmf` (beliefs), simulated time. Moved in from smallinv. |

More crates arrive with the milestones that need them (decision 0006).

## Orientation

| Document | Contents |
|---|---|
| [INVARIANTS.md](INVARIANTS.md) | Binding requirements. Read these first. |
| [AGENTS.md](AGENTS.md) | Protocol for development agents, human or AI. |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to contribute: decisions first. |
| [docs/decisions/](docs/decisions/) | Architectural decision records. |

## The idea in one paragraph

A world is simulated as a graph of structured facts over simulated time, with secrets planted in it. The facts are then rendered into mediums (documents, posts, records, datasets), each artifact recording which facts it renders. An agent investigates the world through tools, and because the answer was planted, every run is scored automatically. The same seed and configuration always produce the same world. Everything except model inference runs on a mini PC.
