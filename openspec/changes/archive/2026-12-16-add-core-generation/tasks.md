> **Superseded** by [`add-tla-generation`](../2026-12-16-add-tla-generation/) on
> 2026-12-11. Groups 1–5 are built: the Lean library (`Core`, charts,
> obligations, the emitter) and the explorer `ultrastate_sweep`. Groups 6–11
> will not be built. The Lean library, `examples/*/proof`, the Lean spike
> and the Lean CI job were removed on 2026-12-11; commit `427604d` is the
> last to hold them. `ultrastate_sweep` stays. What
> carries over is listed in
> [`add-tla-generation/carried-over.md`](../2026-12-16-add-tla-generation/carried-over.md).

Each group ends with a review of its own diff, its findings fixed before
the next group starts. The no-mistakes gate runs once, at the end. Every
check that needs Lean runs in `scripts/test-lean.sh`; nothing in a plain
`cargo test` does. The first core is the spike's machine
(`bench/spikes/lean_refinement/`), moved onto the library and generated
whole. The showcase is the big three of consensus, Paxos, Raft and
Viewstamped Replication, each written in `Core` from its paper, proved,
generated, explored and replayed, each in `examples/<protocol>/` with its
`paper/`, `proof/` and `code/`.

## 1. Counting at scale

- [x] 1.1 Counters in shards, one a thread up to a fixed number, each on cache lines of its own, summed by `read`,
  cleared by `reset`; the counting tests unchanged, and a test of eight threads counting one machine type whose sum is
  exact
- [x] 1.2 No counting under `--cfg ultrastate_explore`; an exploration of one of the crate's own test machines, built
  with the cfg, shown to count nothing and to visit the same states as without it
- [x] 1.3 The cost measured again (one thread, eight threads, counting off) and recorded in
  `bench/results/ultrastate_graph_dispatch.md`
- [x] 1.4 Review of group 1

## 2. `Core`, the language

- [x] 2.1 `crates/ultrastate_graph/lean/`, the Lake package `UltrastateGraph`: pinned toolchain, Lean's core only,
  license headers, left out of the crate's Cargo package
- [x] 2.2 Domains (bounds required, the representation chosen from them, the predicate language with its `eval`), size
  parameters with their outer domains, records with their relations (tokens, bounds known only at run time, go to the
  reconfiguration change)
- [x] 2.3 The types, expressions and statements of G1, each operator with Rust's meaning: bounded sequences and their
  operations, `Option`, lexicographic order of records, `let mut` locals assigned in `for` loops; `Core.check`,
  decidable; `Core.eval`, total
- [x] 2.4 Readable syntax by Lean macros; the program logic (a rule for each form of statement, proved from `Core.eval`)
  and `core_vc`, which applies it one statement at a time, proving a definition equal to a plain Lean function
- [x] 2.5 Durable and ghost fields: `Core.check` refusing a read or an assignment of a ghost field outside a ghost
  update; the library's theorem that erasing ghost fields leaves every other field's run unchanged
- [x] 2.6 Review of group 2

## 3. Charts, and their dispatch flattened

- [x] 3.1 Charts in `Core` with every construct of the notation (S0); `WellFormed`, the rules (S3), decidable
- [x] 3.2 The notation's semantics (S1) as a function; labels, and the theorem that they identify outcomes
- [x] 3.3 `flatten`, and the theorem that the flat table is the hierarchical semantics for every well-formed chart
- [x] 3.4 Review of group 3

## 4. Obligations, and the generator

- [x] 4.1 The obligations of G3 as Lean propositions over a core; their discharge by `omega` and `decide` from the
  domains, with the core refused, naming the obligation and the function, when one is unproved
- [x] 4.2 The printer: each construct of `Core` to Rust, syntax-directed, each with its own tests; domains, records,
  enumerations, functions, the state with the flat dispatch, `GRAPH` and coverage marks
- [ ] 4.3 The module: `#![forbid(unsafe_code)]`, no allocation, no panicking construct, each operation in the form G5's
  table gives it (wrapping arithmetic and shifts, `NonZero` divisors, indexes by domain), clippy clean, deterministic
  bytes, each item naming its `Core` definition and reference section; the traceability table beside it
- [x] 4.4 The printers' checks: every generated constructor and function against its Lean meaning, exhaustively up to 16
  bits, edges and 10,000 seeded values above
- [x] 4.5 `scripts/test-lean.sh`: `lake build`; the axioms of every theorem and obligation held to `propext`,
  `Classical.choice` and `Quot.sound`, a deliberate `sorry` and a deliberate `native_decide` each caught; every
  generated module held to the emitter; the printers' checks; every generated core's release object checked for a path
  to a panic, an index printed deliberately without its enum caught; in CI on every pull request, its time recorded
- [x] 4.6 Review of group 4

## 5. The explorer, `ultrastate_sweep`

- [x] 5.1 `crates/ultrastate_sweep`, ported from stateright 0.31 as the fork `marvin-hansen/stateright` has it:
  stateright's MIT notice kept beside the workspace's (each ported file naming both), the workspace's lints and
  conventions, its tests and examples carried over and passing
- [x] 5.2 Exhaustive by construction: a run ends only on an empty frontier or fails naming the bound that ended it;
  never on `sometimes` examples; states, events offered and steps reported
- [x] 5.3 longshore's techniques: one world in an arena, a copy put in place only where a decision has answers left, states merged by a digest with each first merge audited, a chooser asked every random decision (a failing list of answers replays as a test), explorations side by side, one to a core
- [x] 5.4 A deliberate bug for each of its own models found; its mutation run (`scripts/mutants.sh`) over its frontier, merging and bounds
- [ ] 5.5 Measured against stateright 0.31 on the spike's machine: the same states, no slower at the median of five runs; recorded in `bench/results/` (deferred: not run in this pass)
- [x] 5.6 Review of group 5

## 6. Bounds, exploration, back-to-back testing and the receipt

- [ ] 6.1 Bounds declared in Lean beside a core, sizes and event fields included, every choice of a node or its
  environment an event field; the `ultrastate_sweep` model of the generated core over them, the core's invariants as
  `always` properties, its scenarios as `sometimes`; a `full` tier where an example declares one, run by
  `scripts/test-lean.sh --full` on a schedule
- [ ] 6.2 The generated trace codec, ghost fields left out; the Lean replay of every line on label, state and outputs;
  exhaustive by count; every outcome taken
- [ ] 6.3 Step agreement: every state the record predicates admit and every event within the domains, one step each,
  exhaustive while within the budget, edges and seeded values above; in parallel, without a frontier
- [ ] 6.4 Scripted runs: a paper's scenario as a list of the chooser's answers, replayed as an ordinary test
- [ ] 6.5 The receipt of G9, written by the emitter and the replay
- [ ] 6.6 A deliberate printer error caught by the back-to-back run (`%` printed as `/` for one construct)
- [ ] 6.7 Review of group 6

## 7. The first core
- [ ] 7.1 The spike's machine written in `Core` with its reference (`add-vsr`'s V4 and V6), its theorems proved again about `Core.eval`, its obligations discharged, generated whole, explored and replayed, its receipt written
- [ ] 7.2 Its generated step benchmarked against the spike's hand-written one, five runs, recorded in `bench/results/`
- [ ] 7.3 Review of group 7

## 8. Protocols across nodes

- [ ] 8.1 The network in `Core`: messages in flight as a bounded multiset, delivery in any order, loss, duplication,
  delay, partitions, a send to a full network lost; crash keeping only `durable` fields, restart to declared initial
  values and the declared restart state, the durable fields exposed as one value; its obligations discharged; generated
- [ ] 8.2 The cluster's step in Lean from the nodes' cores and the network, with ghost fields for the history its
  theorems need; the theorem that it commutes with renaming interchangeable nodes; symmetry merging in
  `ultrastate_sweep` licensed by it
- [ ] 8.3 Paxos's Synod protocol (*The Part-Time Parliament* §2 and its appendix) among three priests: B1–B3 proved
  inductive over every reachable cluster, and consistency (no two different decrees chosen) proved from them; each
  priest's ledger declared durable; the cluster's bounds declared beside it
- [ ] 8.4 The cluster explored by `ultrastate_sweep` and every step replayed by the Lean cluster semantics; a node keeping an undeclared field across a crash caught; its receipt
- [ ] 8.5 The cluster measured against stateright 0.31 on the same model (states, time), recorded with 5.5
- [ ] 8.6 Review of group 8

## 9. The big three

Each protocol follows the same method (G16): its paper's sections in scope
read into a traceability table; each departure from the paper listed with
its reason; the model written in `Core`; the paper's safety claims proved
over the cluster; generated whole into its `code/`; explored and
replayed; a deliberate bug of the paper's own kind caught; its receipt
written.

- [ ] 9.1 `examples/paxos`, `examples/raft` and `examples/vsr`, each with `paper/` (the publication, its scope, its
  claims, its durable state, its deliberate bug, its departures), `proof/` (a Lake package depending on
  `UltrastateGraph` alone) and `code/` (a workspace crate `ultrastate_example_<protocol>`, generated, built and tested
  without Lean); `scripts/test-lean.sh` running each
- [ ] 9.2 Multi-Paxos, the Parliament of *The Part-Time Parliament* §3 on the Synod of 8.3: consistency of the ledgers
  proved (no two different decrees with the same number); the ledgers declared durable; a deliberate bug caught (a
  priest voting in a ballot below the one it promised)
- [ ] 9.3 Raft, *In Search of an Understandable Consensus Algorithm* §5 (Figure 2): the five properties of its Figure 3
  proved, State Machine Safety last; `currentTerm`, `votedFor` and the log declared durable, as Figure 2 declares them;
  a deliberate bug caught (a vote granted to a candidate whose log is behind, against §5.4.1)
- [ ] 9.4 Viewstamped Replication, *Viewstamped Replication Revisited* §4: normal operation, view changes and recovery;
  §8.1's claim proved (every committed operation survives into every later view at the same position) and §8.2's (a
  recovering replica rejoins only with a state that keeps it); nothing declared durable, as §4.3 assumes; a deliberate
  bug caught (a recovering replica answering before its recovery completes)
- [ ] 9.5 Each protocol's theorems listed with their axioms, proved for every cluster size in its outer domain; each
  instantiated at the sizes it declares, explored within its declared bounds, every step replayed, and its step
  agreement run; its paper's scenarios as scripted runs (Raft's Figures 7 and 8 among them)
- [ ] 9.6 Each example's bounds raised to the largest that keep its default run within its budget (ten minutes on a
  GitHub-hosted runner), measured; a `full` tier declared only where coverage that matters needs larger bounds; states,
  steps and times of each tier recorded in `bench/results/`; their receipts
- [ ] 9.7 Review of group 9

## 10. Machines declared in Rust

- [ ] 10.1 `Machine::memory`, the history memory read-only
- [ ] 10.2 The test machines that together use every construct, written in `Core` and emitted for the macro; the walks
  with a recording context; the Lean replay; a deliberate change of the macro's order caught
- [ ] 10.3 `Trace` and the replay through an application's abstraction, for machines declared in Rust; their receipts
  saying the code is hand-written
- [ ] 10.4 Review of group 10

## 11. Documentation

- [ ] 11.1 `docs/ultrastate_graph.md` and a page of its own on generated cores: the method from reference to receipt;
  `Core`; domains and records, with the guide to choosing a domain; obligations; generation; bounds and
  back-to-back testing; the explorer, `ultrastate_sweep`, and its origin; protocols as clusters; the big three, each
  from its paper, with its departures; what is proved, by construction, explored and trusted; where the idea comes from;
  qualification readiness and the next milestone; how to run each part
- [ ] 11.2 Review of group 11
