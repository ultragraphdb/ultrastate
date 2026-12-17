## Why

The core of a protocol, such as a replication protocol, a log's life or a cache's consistency, is
where a bug costs most and a test finds least. Engineers already specify such cores in TLA+ and
check them, but the code is still written by hand, and nothing holds it to the specification it
was checked against. The Synod spike showed the gap can close. Rust generated from a TLA+ node
spec matched the spec's cluster: the same state graph on all 3,085,868 states, explored in 2 s.
`tla-rs` needed 6 min 38 s to check the same cluster
(`../../../notes/archive/2026-12-11-design.md`, *Evidence*).

## What Changes

- **Two levels of specification.**
  - A **protocol spec** states the protocol and its claims in plain TLA+, reused where one
    exists.
  - An **implementation spec** states one node in `TLA-core`, an executable, typed subset of
    TLA+.
  - A **cluster spec** composes the nodes with a network and refines the protocol spec.
- **`tla-rs` as the only TLA+ tool:** bbcvc's `tla-rs`, pinned by commit, as checker, front end
  and oracle. No JVM; TLC remains an optional audit reference.
- **A subset checker** refuses a module outside `TLA-core` and names the construct.
- **Obligations before generation:** every way a generated step could fail is checked as a
  property of the spec over every type-admitted state. Nothing is generated until each holds.
- **A generator** writes a `no_std` Rust crate from an implementation or cluster spec.
  - **What the crate is:** it allocates nothing, forbids `unsafe` and has no implicit panic.
  - **Layout:** one file, or one module per type with `--multiple_out_files`. The crate goes to
    `out/<name>/` with `--folder_out_name=<name>`.
  - **Committed and held fresh:** each file carries a provenance header with its command and
    content hash, and the crate is committed as a workspace member. `make check-generated`
    holds it to its hashes and to a fresh generation.
- **The generated code held to its spec:**
  - step agreement with `tla-rs`'s evaluator on every reachable (node, event) pair;
  - equal successor sets on every reachable cluster state, through an injective α, which makes
    the two graphs bisimilar within the bounds;
  - a deliberate bug of the paper's kind, which both checks must catch.
- **A conformance gate for `tla-rs`:** TLC's recorded results on the measured models and on this
  repository's specs, rerun in CI against the pinned commit.
- **A receipt for every core:** each claim and how it is established, the bounds, the counts, and
  the tools' commits.
- **`ultrastate_sweep`:**
  - built: `eventually` violations on cycles, and deterministic BFS depth;
  - to build: fairness, and a report when no fair behaviour exists.
- **The examples:** single-decree Paxos first (`examples/paxos/paxos_single`), then Multi-Paxos,
  Viewstamped Replication and Raft, each with `paper/`, `spec/` and `out/`.
- **Supersedes `add-core-generation`.** Its Lean pipeline is already removed; what carries over is
  in `carried-over.md`.

## Capabilities

### New Capabilities
- `tla_core`: the executable subset of TLA+ for implementation and cluster specs, its domains,
  and the checker that refuses anything outside it.
- `tla_obligations`: the properties each arm of a step must satisfy over every type-admitted state
  before generation, and how they are checked within a budget.
- `tla_generator`: the generated Rust crate: its code style, sizing and printing rules, layout,
  provenance header, and the committed, hash-checked output.
- `tla_conformance`: step agreement, equal successor sets, bug controls and the receipt, which
  hold a generated core to its spec.
- `tla_toolchain`: the pinned `tla-rs`, the conformance gate against TLC, memory-bounded runs, one
  model per process, and the vendored library modules.
- `protocol_examples`: each protocol followed from its paper through its specs to its generated
  crate, with departures listed and the paper's claims checked.
- `ultrastate_sweep`: the explorer's exhaustiveness, its walk over a world of real code, its
  liveness checking (`eventually` on cycles, fairness, no fair behaviour) and the determinism of its
  BFS depth. The first two come from the superseded `add-core-generation`, without Lean.

### Modified Capabilities
None. `ultrastate_statechart` is unchanged: generated cores are flat, and statecharts stay for
machines declared in Rust.

## Impact

- **New crates:**
  - `ultrastate_tla`: front end, subset checker, obligations and oracle over `tla-rs`;
  - `ultrastate_codegen`: the generator and its `gen` binary.

  Together they replace the spike that tested the design.
- **Generated crates** under `examples/**/out/<name>/`, workspace members, each with a second
  crate that holds the generated cluster and its checks.
- **Dependencies:** `tla-rs` as a git dependency pinned to `f1f6c668965d`; `sha2` and `regex` in
  the generator.
- **`ultrastate_sweep`:** a fairness API on `Model` and a new outcome for "no fair behaviour".
  Both are additive.
- **CI and scripts:**
  - the conformance gate;
  - `make check-generated` with the generator built from the workspace;
  - a memory watchdog for `tla-rs` runs;
  - per-example time budgets.
- **Specs and modules in the repository:** TLA+ specs and their library modules live under
  `examples/`.
