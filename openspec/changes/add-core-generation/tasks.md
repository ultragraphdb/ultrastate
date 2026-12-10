Each group ends with a review of its own diff, its findings fixed before
the next group starts. The no-mistakes gate runs once, at the end. Every
check that needs Lean runs in `scripts/test-lean.sh`; nothing in a plain
`cargo test` does. The first core is the spike's machine
(`bench/spikes/lean_refinement/`), moved onto the library and generated
whole; a core of longshore's follows on a change of its own there.

## 1. Counting at scale
- [ ] 1.1 Counters in shards, one a thread up to a fixed number, each on cache lines of its own, summed by `read`, cleared by `reset`; the counting tests unchanged, and a test of eight threads counting one machine type whose sum is exact
- [ ] 1.2 No counting under `--cfg ultrastate_explore`; an exploration of a machine shown to count nothing and to cover the same states (longshore's `longshore_wal`, which sets the cfg in its explorations, as the first)
- [ ] 1.3 The cost measured again (one thread, eight threads, counting off) and recorded in `bench/results/ultrastate_graph_dispatch.md`
- [ ] 1.4 Review of group 1

## 2. `Core`, the language
- [ ] 2.1 `crates/ultrastate_graph/lean/`, the Lake package `UltrastateGraph`: pinned toolchain, Lean's core only, license headers, left out of the crate's Cargo package
- [ ] 2.2 Domains (bounds required, the representation chosen from them, the predicate language with its `eval`), tokens with their owners, records with their relations
- [ ] 2.3 The types, expressions and statements of G1, each operator with Rust's meaning; `Core.check`, decidable; `Core.eval`, total
- [ ] 2.4 Readable syntax by Lean macros; the denotation tactic proving a definition equal to a plain Lean function
- [ ] 2.5 Review of group 2

## 3. Charts, and their dispatch flattened
- [ ] 3.1 Charts in `Core` with every construct of the notation (S0); `WellFormed`, the rules (S3), decidable
- [ ] 3.2 The notation's semantics (S1) as a function; labels, and the theorem that they identify outcomes
- [ ] 3.3 `flatten`, and the theorem that the flat table is the hierarchical semantics for every well-formed chart
- [ ] 3.4 Review of group 3

## 4. Obligations, and the generator
- [ ] 4.1 The obligations of G3 as Lean propositions over a core; their discharge by `omega` and `decide` from the domains, with the core refused, naming the obligation and the function, when one is unproved
- [ ] 4.2 The printer: each construct of `Core` to Rust, syntax-directed, each with its own tests; domains, tokens, records, enumerations, functions, the state with the flat dispatch, `GRAPH` and coverage marks
- [ ] 4.3 The module: `#![forbid(unsafe_code)]`, no allocation, no panicking construct, clippy clean, deterministic bytes, each item naming its `Core` definition and reference section; the traceability table beside it
- [ ] 4.4 The printers' checks: every generated constructor and function against its Lean meaning, exhaustively up to 16 bits, edges and 10,000 seeded values above
- [ ] 4.5 `scripts/test-lean.sh`: `lake build`, every generated module held to the emitter, the printers' checks; in CI on every pull request, its time recorded
- [ ] 4.6 Review of group 4

## 5. The explorer, `ultrastate_sweep`
- [ ] 5.1 `crates/ultrastate_sweep`, ported from stateright 0.31 as the fork `marvin-hansen/stateright` has it: stateright's MIT notice kept beside the workspace's (each ported file naming both), the workspace's lints and conventions, its tests and examples carried over and passing
- [ ] 5.2 Exhaustive by construction: a run ends only on an empty frontier or fails naming the bound that ended it; never on `sometimes` examples; states, events offered and steps reported
- [ ] 5.3 longshore's techniques: one world in an arena, a copy put in place only where a decision has answers left, states merged by a digest with each first merge audited, a chooser asked every random decision (a failing list of answers replays as a test), explorations side by side, one to a core
- [ ] 5.4 A deliberate bug for each of its own models found; its mutation run (`scripts/test-mutants.sh`) over its frontier, merging and bounds
- [ ] 5.5 Measured against stateright 0.31 on the spike's machine: the same states, no slower at the median of five runs; recorded in `bench/results/`
- [ ] 5.6 Review of group 5

## 6. Bounds, exploration, back-to-back testing and the receipt
- [ ] 6.1 Bounds declared in Lean beside a core; the `ultrastate_sweep` model of the generated core over them, the core's invariants as `always` properties, its scenarios as `sometimes`
- [ ] 6.2 The generated trace codec; the Lean replay of every line on label, state and outputs; exhaustive by count; every outcome taken; states generated at the domains' edges
- [ ] 6.3 The receipt of G9, written by the emitter and the replay
- [ ] 6.4 A deliberate printer error caught by the back-to-back run (`%` printed as `/` for one construct)
- [ ] 6.5 Review of group 6

## 7. The first core
- [ ] 7.1 The spike's machine written in `Core` with its reference (`add-vsr`'s V4 and V6), its theorems proved again about `Core.eval`, its obligations discharged, generated whole, explored and replayed, its receipt written
- [ ] 7.2 Its generated step benchmarked against the spike's hand-written one, five runs, recorded in `bench/results/`
- [ ] 7.3 Review of group 7

## 8. Protocols across nodes
- [ ] 8.1 The network in `Core`: messages in flight as a bounded multiset, delivery in any order, loss, duplication, delay, partitions, crash keeping only declared durable state, restart; its obligations discharged; generated
- [ ] 8.2 The cluster's step in Lean from the nodes' cores and the network; the theorem that it commutes with renaming interchangeable nodes; symmetry merging in `ultrastate_sweep` licensed by it
- [ ] 8.3 The spike's machine as a primary with two backups: `committed_held_by_two` proved over every reachable cluster; the cluster's bounds declared beside it
- [ ] 8.4 The cluster explored by `ultrastate_sweep` and every step replayed by the Lean cluster semantics; a node keeping an undeclared field across a crash caught; its receipt
- [ ] 8.5 The cluster measured against stateright 0.31 on the same model (states, time), recorded with 5.5
- [ ] 8.6 Review of group 8

## 9. Machines declared in Rust
- [ ] 9.1 `Machine::memory`, the history memory read-only
- [ ] 9.2 The test machines that together use every construct, written in `Core` and emitted for the macro; the walks with a recording context; the Lean replay; a deliberate change of the macro's order caught
- [ ] 9.3 `Trace` and the replay through an application's abstraction, for machines declared in Rust; their receipts saying the code is hand-written
- [ ] 9.4 Review of group 9

## 10. Documentation
- [ ] 10.1 `docs/ultrastate_graph.md` and a page of its own on generated cores: the method from reference to receipt; `Core`; domains, tokens and records, with the guide to choosing a domain; obligations; generation; bounds and back-to-back testing; the explorer, `ultrastate_sweep`, and its origin; protocols as clusters; what is proved, by construction, explored and trusted; where the idea comes from; qualification readiness and the next milestone; how to run each part
- [ ] 10.2 Review of group 10
