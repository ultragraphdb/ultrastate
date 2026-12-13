# Carried over from `add-core-generation`

`add-tla-generation` generates Rust from TLA+ and verifies the generated
code. It replaces `add-core-generation`, which did the same from Lean. This
file lists what the new design starts from: the code that stays, the
requirements that hold whatever the source language, and the lessons the
Lean pipeline paid for. It decides nothing; the design draft,
[`../../notes/2026-12-11-design.md`](../../notes/2026-12-11-design.md),
decides what to adopt.

## Built, and kept

| What | Where | State |
|---|---|---|
| The explorer `ultrastate_sweep`: stateright 0.31 ported and made exhaustive (a run ends on an empty frontier or names the bound that ended it: states, depth, time); breadth and depth first on several threads; symmetry; actor models; and longshore's techniques for a world of real code (one world in an arena, copies only where a decision has answers left, merges by digest with each first merge audited, a chooser asked every random decision, explorations side by side) | `crates/ultrastate_sweep` | Built and reviewed: 329 tests, a deliberate bug in each of its 13 models, a mutation run with every viable mutant caught, Miri on the clone and arena paths |
| `statechart!`: a machine's dispatch, compile-time checks, `GRAPH`, drawing and coverage; coverage counted in shards, one a thread, nothing counted under `--cfg ultrastate_explore` | `crates/ultrastate_statechart` | Built |
| The dispatch benchmark | `crates/ultrastate_bench`, `bench/results/ultrastate_statechart_dispatch.md` | Built |

Open in `ultrastate_sweep`:
- **The benchmark against stateright 0.31** (task 5.5) was deferred.
- **With a depth bound, the states a run visits depend on the search
  order.** A state first reached at the bound by a long path hides
  successors a shorter path would reach. `max_depth` documents this.
- **Fairness for `eventually` is built** (task group 6). `Model::fairness`
  declares classes of actions weakly or strongly fair (default none, so a
  model without them keeps its results). Under fairness, Tarjan's
  components of the states where the property does not hold replace the
  back-edge test, with enabledness counted over all next states, and a
  strong class removes the states that enable it before the rest is split
  again (after Stateright PRs #90 and #94). A run with no fair behavior
  fails its outcome with `SweepError::NoFairBehavior`. The three-state
  oracle, extended with every weak and strong assignment over the graph's
  three actions (774,144 cases), matches a reference that enumerates fair
  lassos with BFS, DFS and three threads.
- **Deadlock is not a built-in property:** "no step enabled while work is
  pending" is checked only where a model states it.

## Requirements that hold for any source language

### The generated Rust (from G5)
A generated module:
- forbids `unsafe` (`#![forbid(unsafe_code)]`) and allocates nothing after setup;
- has no `panic!`, `unwrap`, `expect` or `unreachable!`, and no unchecked indexing;
- prints each operation in a form that cannot panic:

  | Operation | Rust |
  |---|---|
  | `+`, `-`, `*` | `wrapping_add`, `wrapping_sub`, `wrapping_mul` |
  | `/`, `%` | divided by a `NonZero…` divisor; unsigned only |
  | `<<`, `>>` | `wrapping_shl`, `wrapping_shr` |
  | `a[i]` | a constant index as `a[k]`; any other through `get` and `get_mut` |
  | a narrowing conversion | `TryFrom`, its `Err` arm the domain's outcome for a value out of range |
  | iteration over a domain | `for v in Domain::VALUES` |

  The wrapping forms mean the same in the dev and release profiles. Plain
  `+` panics in one and wraps in the other, so it differs between them
  exactly where an overflow obligation would be false;
- holds no path to a panic in its compiled object: the release profile that
  ships (`opt-level = 3`, one codegen unit, `panic = "abort"`), every item
  compiled (`-C link-dead-code`), no reference to `core::panicking`,
  `panic_bounds_check` or a `*_fail` helper. A deliberate fixture, an array
  indexed by a plain integer, must be refused. `Ord` is not derived, because
  its `clamp` can panic;
- is the same bytes on every host;
- names on each item the definition it came from and that definition's
  reference section;
- passes clippy under the workspace's lints;
- is committed and held to the generator's output (after rustfmt), and is
  rewritten on request;
- builds and runs its tests without the generator's toolchain.

### Obligations before generation (from G3)
Every way a generated step could fail is ruled out before anything is
generated:
- overflow;
- an index out of bounds;
- a divisor that is zero;
- a shift as wide as its operand;
- a sequence appended past its capacity;
- outputs past the outbox's capacity, for a whole step.

Over finite domains, an exhaustive check of every state the types admit
rules them out for every input.

### Traceability (from G6)
From each reference section to the definitions that implement it and their
generated items, and from each checked or proved claim to the section that
states it, readable in both directions.

### Explicit bounds (from G7)
A model declares the bounds it is explored within: its initial states, its
size parameters, and a finite range for each event field. Every choice the
model leaves to a node or its environment arrives as a field of an event,
so the code is deterministic: the ballot a priest starts, the quorum he
picks, the moment a timer fires. A guard refuses an event whose choice the
protocol does not permit. The bounds are written on the receipt.

### Back-to-back testing (from G8)
Every step the generated code takes in an exploration is written to a
trace: state before, event, outcome, outputs, state after. Each line carries
its whole state, so lines are independent and can be replayed in any order.
The specification's semantics replays every line and must agree. A run
fails unless it replayed as many steps as its states offered events. Two
runs:
- **Step agreement:** one step from every state the types admit, reachable
  or not, and every event within the domains. Exhaustive while the count fits
  the budget; otherwise the domains' edges plus values drawn from a recorded
  seed.
- **Cluster exploration:** the reachable clusters within the bounds,
  explored exhaustively, with the network's faults between steps.

A paper's own scenarios are scripted runs: a list of the chooser's answers
replayed as an ordinary test. The run uses the release profile and the
target that ship.

### A receipt for every core (from G9)
Beside the generated module, a receipt records:
- the model and its reference;
- each claim, and how it is established: proved, model-checked within stated
  bounds, held by construction, or explored;
- the generator's and the tools' versions;
- the bounds, the states, the steps offered and replayed, the outcomes
  covered, and the mismatches (none, or the run fails).

### Speed (from G10)
A generated step is no slower than the same step written by hand, at the
median of five runs. Dispatch is a flat `match`, and nothing is allocated.

### CI (from G13)
Each gate has a deliberate fixture it must refuse; a gate that cannot fail
proves nothing. The library's own part stays within three minutes on CI.
Each example's default run, all its sizes included, stays within ten
minutes on a GitHub-hosted runner, the examples in parallel jobs. Larger
bounds run on a schedule.

**New: every check is bounded in memory.** A Lean build grew past 100 GB
and forced a machine restart. Checks inside the workspace are bounded by
`ultrastate_sweep`'s state bound. An external checker runs under a watchdog
that kills it past a memory cap, because `RLIMIT_AS` is not enforced on
macOS.

## The examples' method (from G16)
Each protocol is an example of its own, `examples/<protocol>/`, followed
from the publication to the Rust:
1. **Read.** The paper's sections in scope become rows of the traceability
   table, and its claims become properties to check or prove. Its own
   scenarios become scripted runs.
2. **Depart in the open.** Every difference from the paper is listed with
   its reason. A departure not listed is a defect of the model.
3. **Check, or prove, the paper's claims** over every reachable cluster
   within the bounds.
4. **Generate, explore and replay,** with a deliberate bug of the paper's
   own kind caught.

| Protocol | Paper, in scope | Claims | Durable across a crash |
|---|---|---|---|
| Paxos | *The Part-Time Parliament* (Lamport, 1998): §2 and its appendix, the Synod; §3, the Parliament | B1–B3 (§2.1); the Synod's consistency (appendix A2); no two ledgers with different decrees under one number (§1.2, §3.2) | Each priest's ledger |
| Raft | *In Search of an Understandable Consensus Algorithm*, extended (Ongaro and Ousterhout, 2014): §5, Figure 2 | Figure 3: Election Safety, Leader Append-Only, Log Matching, Leader Completeness, State Machine Safety | `currentTerm`, `votedFor`, the log |
| Viewstamped Replication | *Viewstamped Replication Revisited* (Liskov and Cowling, 2012): §4 | §8.1 committed operations survive view changes; §8.2 recovery keeps them | Nothing (§4.3); recovery restores from the other replicas |

**Known departures:**
- A paper's unbounded numbers are bounded. A step that would take one past
  its bound is an outcome of its own that changes nothing.
- Viewstamped Replication's recovery nonce is fresh by assumption: the
  explorer offers only nonces no message in flight holds.
- Raft's state machine and VR's service are outside the core: applying an
  entry is an output.

**Out of scope:** membership changes, log compaction and state transfer,
Revisited's optimizations (§6). Liveness under fairness can now be checked
at the specification level: tlx reproduced TLC's liveness counterexamples
in the measurements behind the draft.

**Existing specifications and proofs.** tlaplus/Examples holds Lamport's
Paxos specifications (`specifications/Paxos`), which tlx, `tla-rs` and TLC
checked with identical state counts; a TLAPS proof of Paxos can serve as
the abstract specification's proof, the implementation held to it by
refinement. Other mechanized proofs exist outside TLA+: Paxos in Ivy, Raft
in Coq (Verdi).

Each example keeps the folders `paper/` and `out/`. A `spec/` folder
replaces `proof/`.

Material:
- **`examples/paxos/paxos_simple/paper/README.md`:** the sections in scope, the claims,
  the state kept across a crash, the deliberate bug, and the fifteen
  departures the Synod node needed (bounded ballots; `owner(b) = b mod n`;
  −∞ and BLANK as "none"; the history variable 𝓑 left to the cluster; every
  action an event with its choices as fields; and the rest).
- **The Synod priest as an implementation-level model,** in commit
  `427604d` at `examples/paxos/proof/Paxos/Synod.lean`, a reference for the
  implementation specification:
  - **Fields:** the ledger durable, the slip of paper plain, `status` as the
    chart's three states.
  - **Events and outputs:** 14 events and 5 messages.
  - **Scripted runs:** one ballot end to end, and a second ballot keeping
    the decree.
  - **The deliberate bug:** a vote below `nextBal`.
- **`examples/raft/paper/`, `examples/vsr/paper/`:** the publications.

## How to choose a domain (a guide, unchanged)
- **Name both bounds:** a replica count is `1 ≤ n ≤ 7` with `n % 2 = 1`.
- **Make the domain the precondition:** a function that needs `n ≠ 0` takes
  a domain without 0.
- **A bound fixed for an instance is a size parameter.**
- **Values in a relation are a record carrying the relation.**
- **A result that may leave its domain is an `Option`.**
- **Something the language cannot express** (parsing bytes, I/O) belongs at
  the edge, in hand-written code whose inputs and outputs are still domains.

## Qualification readiness (unchanged in substance)
Nothing is certified. The design keeps qualification possible:
- a small, syntax-directed generator, each construct with its own tests;
- a documented semantics of its input;
- deterministic output with traceability;
- back-to-back evidence for every core, exhaustive within declared bounds.

The milestone beyond that is the same: a semantics of the printed Rust
subset, the printer shown to preserve the input's semantics, and a
qualified compiler.

## Lessons the Lean pipeline paid for
- **The printer needs its own checks against the source semantics,**
  exhaustively up to 16 bits and in both profiles. They found:
  - two names that collide in Rust (`xY` and `x_y` printed as one);
  - an element assignment that borrowed its own array;
  - arrays of records indexed by a variable, which did not compile;
  - `Ord::clamp`, which can panic;
  - indexing that left a bounds check in the binary.
- **A machine step runs several actions on one outbox,** so a function's
  own obligations do not bound a whole step's outputs. The step needs an
  obligation of its own.
- **A gate can pass vacuously.** One held no generated module, one skipped
  `example`s. Hence the fixture every gate must refuse.
- **Editors and `cargo fmt` reformat generated modules.** Hold them to the
  generator's output after rustfmt.
- **Proof automation costs time and memory nobody bounds.** The obligations
  of a 14-event node did not finish in Lean, and a build exhausted the
  machine's memory. Checking must be bounded, automatic, and repeatable
  after every design change without manual proof repair.
- **stateright stopped early** once each `sometimes` property had an
  example: 2,071 of 136,124 steps in the spike. `ultrastate_sweep` is
  exhaustive by construction.

## Not carried over
Removed on 2026-12-11; commit `427604d` is the last to hold them:
- **The Lean library:** `Core`, its semantics and program logic, charts in
  Lean, the obligation tactic, the emitter.
- **The Lean examples' proof folders:** `examples/*/proof`.
- **The Lean gates and CI job:** `scripts/test-lean.sh` and the `lean` job.
- **The Lean refinement spike:** `bench/spikes/lean_refinement`, whose
  stateright model of the spike's machine remains a reference in that
  commit.
