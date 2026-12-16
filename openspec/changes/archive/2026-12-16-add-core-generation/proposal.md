# Change: Cores generated from proved Lean models

> **Superseded** by [`add-tla-generation`](../2026-12-16-add-tla-generation/) on
> 2026-12-11. Groups 1–5 are built: the Lean library (`Core`, charts,
> obligations, the emitter) and the explorer `ultrastate_sweep`. Groups 6–11
> will not be built. The Lean library, `examples/*/proof`, the Lean spike
> and the Lean CI job were removed on 2026-12-11; commit `427604d` is the
> last to hold them. `ultrastate_sweep` stays. What
> carries over is listed in
> [`add-tla-generation/carried-over.md`](../2026-12-16-add-tla-generation/carried-over.md).

## Why
The algorithms and protocols at the heart of a system (a replication
protocol, a log's life, a cache's consistency; in longshore, `ultrastate_graph`'s
first user, all three) are where a bug costs the most and a test finds the
least. Hand-written code for them can be explored
within bounds and checked against a model, but it stays hand-written: every
line is a place where the code and the proof can part. Avionics settled
this question decades ago by moving to model-based engineering: the model
is the source, a code generator writes the code, and the generator is
qualified once instead of every program being verified again. SCADE's
qualified generator emits code from statecharts of the same kind as
`statechart!`'s.

This change gives `ultrastate_graph` that discipline, in Lean and safe Rust: **the
entire core of an algorithm or protocol is generated from a Lean model
whose theorems are proved, as a safe Rust implementation that is correct
by construction through its equivalence to the Lean model, and explored to
be safe within explicit bounds.** Outside regulated industries, for cloud
providers and the systems they run on, we know of nothing comparable in
common use.

The pieces exist: `ultrastate_graph` (a statechart declared once, its
dispatch, graph, drawing and coverage), stateright and the explorer of
longshore, where this work began, and the spike `bench/spikes/lean_refinement/`, which proved a
small machine's theorems in Lean, generated its declaration, and replayed
136,124 explored Rust steps against the compiled Lean model with no
mismatch, catching a deliberate bug at its first step. Google's Anneal,
which links Lean to compiled Rust, was evaluated and rejected the same day
(x86-64 Linux only, no closures, function pointers or statics).

## What Changes
- **`Core`, a language embedded in Lean** for writing an algorithm's or a
  protocol's core: bounded integer domains, booleans, records, fixed
  arrays, bounded sequences, enumerations with payloads, and a bounded outbox;
  expressions and statements with Rust's meaning; functions without
  recursion; loops only over bounded domains. Its semantics, `Core.eval`,
  is a total Lean function, and the theorems of a core are proved about it.
- **Charts in `Core`**: a statechart's structure as Lean data with every
  construct of the notation, its guards and actions `Core` functions, its
  hierarchical semantics in Lean, and its dispatch flattened in Lean into a
  table of leaf and signal, proved equal to the hierarchical semantics.
- **Obligations discharged before generation**: every way a generated step
  could fail (an overflow, an index out of bounds, a division by zero, an
  outbox overrun, a value outside its domain) is a proof obligation, and
  nothing is generated until each is proved.
- **The whole core generated as safe Rust**: domains as newtypes, records,
  enumerations, functions and the flat dispatch, in a module that forbids
  `unsafe`, allocates nothing and has no path to a panic; deterministic
  output, each item naming the Lean definition and the reference section it
  came from; committed, held fresh in CI, and built without Lean.
- **Explicit bounds and a generated exploration**: the bounds a core is
  explored within are declared in Lean beside the model; an
  `ultrastate_sweep` model of the generated core over them is generated too, with the core's
  invariants, written in `Core`, as properties.
- **Back-to-back testing**: every explored step of the generated Rust is
  replayed by the compiled Lean semantics and must agree on state, outputs
  and outcome, exhaustive by count, every outcome of the chart taken. The
  trace's codec is generated, so no hand-written abstraction stands between
  the two.
- **A receipt for every core**: the theorems and their axioms, the
  obligations, the generator's version, the bounds explored, the steps
  replayed, the outcomes covered, the compiler.
- **Qualification-ready by construction**: a small, deterministic
  generator whose target language's semantics is `Core.eval`, traceability
  from reference to generated line, and back-to-back evidence for every
  core; the generator's printer proved against a Lean semantics of its Rust
  subset is the stated next milestone.
- **Hand-written machines keep working**: `statechart!` stays for machines
  declared in Rust, its dispatch held to the Lean semantics by random walks,
  and such machines may be replayed against a Lean model through an
  application's abstraction.
- **Counting at scale**: coverage counters sharded per thread; none in
  explored builds.
- **An explorer of the workspace's own, `ultrastate_sweep`**: stateright
  0.31 ported from the fork `marvin-hansen/stateright` under a name of its
  own (its MIT notice kept), exhaustive by construction and by count, with
  longshore's explorer's techniques (one world in an arena, copies only
  where a decision has answers left, states merged by digest, one
  exploration to a core) and symmetry merging where a theorem licenses it.
- **Protocols across nodes**: the network (loss, duplication, reordering,
  partitions, crashes keeping only durable state) a model in `Core`; the
  cluster's step defined in Lean from the nodes' cores and the network; a
  protocol's theorems proved over every reachable cluster; the cluster of
  generated cores explored by `ultrastate_sweep` and replayed against the
  Lean cluster semantics. The first: Paxos's Synod protocol among three
  priests.
- **The big three of consensus, from their papers**: Paxos (Lamport, *The
  Part-Time Parliament*, 1998), Raft (Ongaro and Ousterhout, *In Search of
  an Understandable Consensus Algorithm*, extended version, 2014) and
  Viewstamped Replication (Liskov and Cowling, *Viewstamped Replication
  Revisited*, 2012). Each is written in `Core` from
  its paper, section by section, every departure from the paper listed with
  its reason; its paper's safety claims are proved in Lean over the
  cluster; and it is generated whole as Rust, explored and replayed. Each
  is an example of its own under `examples/`, with the same three folders:
  `paper/` (the publication, the scope, the claims and the departures),
  `proof/` (the Lean package) and `code/` (the generated crate). We found no published Lean proof of any of the
  three that meets this change's bar (Lean's core only, theorems about
  `Core.eval`), so the proofs are written here; mechanized proofs in other
  tools (Verdi's Raft in Coq, Paxos in TLAPS and Ivy) guide the choice of
  invariants and are no dependency.
- **Not in this change**: a core of a user's own (longshore's `add-vsr` and its
  replica are to be rewritten on this change separately); proofs of
  liveness; the printer's proof; parsing bytes into typed messages, which
  stays at the hand-written, fuzzed edge of a core; of the big three,
  membership changes and reconfiguration (Raft §6, Viewstamped Replication
  Revisited §7), log compaction and state transfer (Raft §7, Revisited
  §5) and Revisited's optimizations (§6).

## Impact

- Affected specs: `ultrastate_graph` (ADDED: a core written in Lean; domains
  and records; obligations discharged before generation; a whole
  core generated as safe Rust; explicit bounds and a generated
  exploration; a receipt for every core; generated cores as fast as
  hand-written ones; the dispatch of hand-written machines held to the
  Lean semantics; protocols as clusters of cores; the big three generated
  from their papers. MODIFIED: coverage
  outside the machine's state); `ultrastate_sweep` (ADDED: an exhaustive
  explorer of the workspace's own; back-to-back testing of generated
  cores; clusters explored and replayed).
- Affected code: `crates/ultrastate_graph` (counters, a history
  accessor, a trace writer, the runtime types generated cores use), the new
  Lake package `crates/ultrastate_graph/lean/`, the new crate
  `crates/ultrastate_sweep` (ported from stateright 0.31, MIT notice
  kept), `examples/paxos`, `examples/raft` and `examples/vsr`, each a
  `paper/`, a Lake package in `proof/` and a generated crate in `code/`,
  `docs/`, CI (a pinned Lean toolchain, `scripts/test-lean.sh`).
- Builds on: the archived `add-statechart` (the notation's contract S0 to
  S6), `bench/spikes/lean_refinement/` (the evidence) and the three
  papers in `examples/*/paper/` (the references).
