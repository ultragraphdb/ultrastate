# UltraState Target Architecture

UltraState verifies distributed protocols and sequential algorithms in one toolkit. Two authoring
front ends—**TLA+** and **native Rocq**—converge on **Rocq as a common formal intermediate
representation and proof gate**. One Rust backend (`rust_gen`) generates safe, `no_std`,
zero-allocation cores and node shells from proved `Spec.v` files. Kernel-checked Rocq gates,
exhaustive and covering state exploration, deterministic simulation, and SHA-256-sealed receipts
validate every layer without trusting generated core logic or proof scripts.

For migration status, active legacy components, and gap tracking against this reference, see
[`ARCHITECTURE_TRANSITION_ROCQ.md`](ARCHITECTURE_TRANSITION_ROCQ.md).

## Reference Architecture Diagram

```mermaid
flowchart TB
  subgraph FrontEnds["1. Authoring Front Ends"]
    TLA["TLA+ (TLA-core)\nDistributed protocols & concurrency\nDesign, liveness & refinement via tla-rs"]
    NativeRocq["Native Rocq (source rocq)\nAlgorithms, tables, state machines & decision functions\nNon-emptiness via Witness.v"]
  end

  subgraph FormalIR["2. Common Formal IR & Proof Gate (Rocq)"]
    RocqGen["rocq_gen (ultrastate_rocq)\nSymbolic Spec.v, Exec.v, Inv, lemmas & Safety.v\n--cases translation check against tla-rs"]
    SpecIR["Proved Rocq Core (Spec.v + Exec.v)\nLibraries: UltraState, UltraStep, UltraCluster\nUnbounded safety, functional & cross-layer theorems"]
    ProofGate["Rocq Proof Gate (ultrastate_receipts)\nParallel capped runs, Print Assumptions\nSelf-test via conformance/refused/rocq.txt"]
  end

  subgraph Codegen["3. Unified Rust Code Generation (rust_gen)"]
    RustGen["rust_gen (reads Rocq-printed Spec.v)\n64-bit/unsigned sizing, sets, tables, in-place step\nEmits core, node shell & Rocq validation lemmas"]
    CoreCrate["Core Crate (name_core)\nno_std, zero-alloc, #![forbid(unsafe_code)]\nPure step(Node, Event) -> NodeOut or pure f(x)"]
    NodeCrate["Node Crate (name_node)\nChecked codec, durable store, restart & step-store-send loop\nThin I/O adapter for sim or production"]
  end

  subgraph Validation["4. Kernel-Checked Code, Cluster & Program Validation"]
    CoreGate["Core Gate (UltraStep + ultrastate_reads)\nStep_reads, Step_closed, Step_bounds, Cover & exhaustive cases\nStructural same-but-constants across shipped sizes"]
    ClusterGate["Cluster & Covering Gate (UltraCluster + ultrastate_sweep)\nNext_covers, Still, P_covered\nFull BFS / covering search + Rocq state verification"]
    ProgramGate["Program & Simulation Gate (ultrastate_sim)\nRestart_stored, Number_kept, Restart_agrees\nExhaustive single-node crashes + seeded cluster faults"]
  end

  subgraph Trust["5. Receipts, Statecharts & External Boundaries"]
    Receipts["Sealed Receipt Chain (ultrastate_receipts)\nrocq.receipt.md, core.receipt.md,\ncluster.receipt.md, program.receipt.md"]
    Statechart["ultrastate_statechart\nCompile-time hierarchical state machines\nTransition coverage"]
    External["Outside Generated Cores\nLoom (multi-thread atomics)\nCaller contracts & real OS/storage/network"]
  end

  TLA -->|"rocq_gen + --cases"| RocqGen
  RocqGen --> SpecIR
  NativeRocq --> SpecIR
  SpecIR <-->|"lemmas, theorems & cases"| ProofGate
  ProofGate -->|"rocq.receipt.md"| Receipts
  SpecIR -->|"printed Spec.v + core.txt"| RustGen
  SpecIR -->|"gate-owned probes"| CoreGate
  SpecIR -->|"Spec.v + Exec.v"| ClusterGate
  SpecIR -->|"Spec.v"| ProgramGate
  RustGen --> CoreCrate
  RustGen --> NodeCrate
  RustGen -->|"core lemmas"| CoreGate
  RustGen -->|"covering lemmas & Text.v"| ClusterGate
  RustGen -->|"restart lemmas"| ProgramGate
  CoreCrate -->|"check program cases"| CoreGate
  CoreCrate -->|"explore feature"| ClusterGate
  NodeCrate -->|"restored & RESTARTS + sim"| ProgramGate
  NodeCrate -->|"production I/O"| External
  CoreGate -->|"core.receipt.md"| Receipts
  ClusterGate -->|"cluster.receipt.md"| Receipts
  ProgramGate -->|"program.receipt.md"| Receipts
  Statechart -->|"transition coverage"| ClusterGate
  CoreCrate -->|"wrapper / oracle / decision"| External
```

## Layer Reference

### 1. Authoring Front Ends

Each front end handles the specifications it expresses best:

- **TLA+ (`TLA-core` + `tla-rs`):** distributed protocols, nondeterministic concurrency,
  relational `Next`, refinement mappings (`INSTANCE ... WITH`), liveness, fairness, and short
  counterexamples.
- **Native Rocq (`source rocq`):** sequential algorithms, algebraic types, bounded tables, state
  machines, and pure decision functions. For cluster and single-machine specifications,
  `Witness.v` proves non-emptiness: some constants satisfy `Assumptions` and at least one
  non-initial state is reachable. For pure decision functions, `Witness.v` proves `Assumptions`
  and non-emptiness of the input domain without fabricating states or reachability. Native
  folders may also supply a hand-written `Exec.v` checked against gate-authored statements.

The architecture supports three specification shapes across both front ends: **cluster**
(communicating nodes with monotonic `net` and optional history variables), **single machine**
(`InitNode` and `Step` without a network), and **pure decision function** (direct functional
theorems without fabricating a state machine).

### 2. Common Formal IR & Proof Gate (Rocq)

Both front ends land in one Rocq universe checked by one kernel:

- **`Spec.v`** keeps `Constants` symbolic and declares explicit domain predicates. For cluster and
  single-machine specifications, it separates computable programs (`InitNode`, `Step`, and their
  helpers) from state propositions (`Init`, `Next`, properties) and declares `NodeOK`,
  `MessageOK`, and `EventOK` or `LocalEventOK`. For pure decision functions, it declares symbolic
  `Constants`, `Assumptions`, input/output domain predicates, and the pure function `f` with
  direct functional theorems and no fabricated `Init`, `Next`, or `Exec.v`.
- **`Exec.v`** provides a computable form over lists and proves equivalence to `Spec.v` for every
  size: `init_ok`, `next_sound`, `next_complete`, `<Property>_ok`, `Next_same`,
  `<Property>_same`, `<Property>_explored`, `StateXOK` (tied by `reflexivity` to `TypeOK`
  conjuncts), and `stillX` / `stillX_ok` when a covering search declares `still computed`.
- **Shared libraries:** `UltraState` ([`rocq/lib/`](rocq/lib/)), `UltraStep`
  ([`rocq/step/`](rocq/step/)), and `UltraCluster` ([`rocq/cluster/`](rocq/cluster/)).
- **Translation validation (`rocq_gen --cases`):** for TLA+-authored specifications, compares
  `Exec.v` against `tla-rs` on bounded small configurations—`InitNode`, node equality, `Init`,
  `Assumptions`, `Step`, full `Next` successor sets (including histories), and properties on both
  reachable and mutated violating states—while unbounded Rocq theorems hold of authoritative
  `Spec.v`. A `proof.txt` without an `invariant` line requests translation and comparison alone
  (`compared, nothing is proved`).
- **Proof gate (`ultrastate_receipts`):** compiles units in parallel under RSS and wall-time
  process-group caps, skips unchanged claims by SHA-256, checks `Print Assumptions` to refuse
  `Admitted` proofs and unlisted axioms, writes every claim statement itself, supports external
  repositories (`--root` / `--library`), and validates itself against planted errors in
  [`conformance/refused/rocq.txt`](conformance/refused/rocq.txt).

### 3. Unified Rust Code Generation (`rust_gen`)

`rust_gen` reads Rocq-printed `Spec.v` (so notations, coercions, and implicit arguments resolve in
Rocq before code generation) together with `rocq/core.txt` (`crate`, the single exhaustively
checked `instance`, `cluster`, `set`, `search`, `covered`, `still`, `restart`). Shipped crates at
larger constants use separate instance configurations verified structurally against that checked
core rather than placing a second `instance` line in `core.txt`. It emits:

- **Core crate (`<name>_core`):** `no_std`, zero-allocation, `#![forbid(unsafe_code)]`, pure
  `step(Node, Event) -> NodeOut` (or pure decision function), supporting signed and unsigned
  integers up to 64 bits, bit sets past 64 members, bounded sequences and tables, in-place `&mut`
  steps, `Option` and pair results, and standalone crate manifests.
- **Node crate (`<name>_node`):** checked message and storage codecs with checksums and group
  tags, durable storage covering all restart-relevant fields, restart construction, and the
  `step -> store -> send` loop over a thin I/O adapter shared by simulation and production.
- **Validation lemma files:** Rocq proofs for the core, covering search, exploration-state text,
  and restart contract.

Applications adopt generated cores in three modes: **Replace** (ship the core behind a thin
wrapper), **Oracle** (run the core beside hand-written code in tests and explorations), or
**Decision function** (invoke pure transition/decision logic from hand-written table owners).

### 4. Kernel-Checked Code, Cluster & Program Validation

Every generated artifact passes a kernel-checked gate before its receipt records acceptance:

- **Core gate (`--core`, `UltraStep` + `ultrastate_reads`):** for state-machine cores, proves
  `Assumptions`, `Step_reads_<Arm>`, `Step_closed`, `Domain_read`, `Step_index`, `Step_bounds`
  (symbolic no-overflow at shipped widths), and `Cover` over exhaustive two-filling cases
  (compiled with `-C overflow-checks=on`); for pure decision functions, checks domain closure,
  `Step_bounds`/no-overflow, `ultrastate_reads` purity/read-set isolation, and exhaustive or
  two-filling cases on `f`'s inputs. In both shapes it verifies `#![no_std]` and
  `#![forbid(unsafe_code)]` via `ultrastate_reads`, audits `src/bin/check.rs` via `syn`, compares
  library-function counterparts against Rocq, and checks structural AST `same-but-constants` plus
  boundary spot checks across shipped sizes.
- **Cluster & covering gate (`--covering`, `--states`, `--cluster`, `UltraCluster` +
  `ultrastate_sweep`):** proves `Covers_refl`, `Covers_trans`, `Step_NodeEq`, `Next_covers`,
  `Still` (`still proved` or `still computed` via `stillX`), and `<Property>_covered`.
  `ultrastate_sweep` runs full BFS or rank-ordered antichain covering search with symmetry and an
  independent certificate checker; `ultrastate_statechart` records compile-time hierarchical
  state-machine transition coverage across explored states during `ultrastate_sweep` runs. Rocq
  verifies kept states (`Text.v`, `Start.v`, `States_<k>.v`) against `inside'` and `compare'`, and
  the check program reads files back to prove completeness.
- **Program & simulation gate (`--program` + `ultrastate_sim`):** proves `Restart_stored`,
  `Number_kept`, `Number_set`, and `Restart_agrees` against `<name>_node`'s `restored` code and
  `RESTARTS` table. Multi-machine `ultrastate_sim`—combining the chooser, simulated disk (short,
  torn, lost, misdirected, and failed-sync faults), stream sockets, datagrams, `PacketLink`,
  scripted peers, independent drifting clocks, and silent one-way partitions—exhaustively explores
  single-node crashes against the six durable-storage rules and runs seeded cluster fault tests
  checked by linearizability testing. Single machines also explore generated cores side-by-side
  with hand-written callers against explicit caller contracts.

### 5. Sealed Receipts, Verification Partition & Minimal TCB

Four SHA-256-sealed receipt families bind every claim to source files, shared libraries, pinned
tool versions, and refused-error lists:

- `rocq.receipt.md` ([`conformance/refused/rocq.txt`](conformance/refused/rocq.txt)) — translation comparison, lemmas, theorems, and optional hand-written `Exec.v`
- `core.receipt.md` (`conformance/refused/rust.txt`) — generated `<name>_core`, library-function checks, and `UltraStep` lemmas
- `cluster.receipt.md` (`conformance/refused/cluster.txt`) — exploration/covering run, `UltraCluster` lemmas, and verified kept states
- `program.receipt.md` (`conformance/refused/program.txt`) — `<name>_node` restart lemmas and durable-storage check results

`make check-receipts` validates the full chain offline. Adding an entry to any list under
[`conformance/refused/`](conformance/refused/) changes its SHA-256 and marks prior receipts stale.

| Verification Goal | Tool |
|---|---|
| Unbounded safety, functional correctness, cross-layer theorems | Rocq (`Spec.v` + proof gate) |
| Core isolation, covering soundness, restart preservation | Rocq (`UltraStep`, `UltraCluster`) |
| Liveness, fairness, refinement, shortest counterexamples | `tla-rs` and full-BFS `ultrastate_sweep` |
| Large-bound safety exploration | `ultrastate_sweep` covering search |
| Hierarchical state-machine transition coverage | `ultrastate_statechart` + `ultrastate_sweep` |
| Outer I/O shell, disk crashes, network faults | `ultrastate_sim` |
| Multi-threaded shared memory and atomics | `loom` |

**Scope and non-guarantees:** covering search verifies safety (not liveness, fairness, or shortest
counterexamples); multi-machine cluster fault testing in `ultrastate_sim` is seeded rather than
exhaustive; and for TLA+-authored specifications, unbounded Rocq theorems prove properties of
`Spec.v`, linked to TLA+ by bounded `--cases` checks against `tla-rs`.

**Target trusted computing base:** the Rocq kernel, `tla-rs` (conformance-checked against TLC)
and the bounded `TLA+ ↔ Spec.v` `--cases` seam for TLA+-authored specifications, `rustc`,
`ultrastate_reads` (small `syn`-based Rust read-set and purity analyzer), the audited and
SHA-256-sealed check/read-back and restart-test harnesses (`src/bin/check.rs`, `Text.v` reader,
`restarts.rs` / `RESTARTS`), `ultrastate_sim` (for dynamic crash and fault coverage),
filesystem/hardware durability for confirmed syncs, and external OS/caller boundaries. Generated
core logic (`lib.rs`, `types.rs`, `ops.rs`, `step.rs`) and proof scripts stay outside the TCB.

## Reference Measurement Criteria

| ID | Criterion |
|---|---|
| C1 | TLA+ (`tla-rs`) and native Rocq (`source rocq` + `Witness.v`) converge on one `Spec.v` IR |
| C2 | Three specification shapes supported: cluster, single machine, and pure decision function |
| C3 | `Exec.v` proves `init_ok`, `next_sound`, `next_complete`, `<Property>_ok`, `Next_same`, `<Property>_same`, `<Property>_explored`, `StateXOK`, and optional `stillX_ok` |
| C4 | `rocq_gen` translates TLA-core with symbolic constants and compares `Exec.v` against `tla-rs` via `--cases` (with optional translation-only `proof.txt`) |
| C5 | Rocq proof gate runs capped parallel jobs, enforces `Print Assumptions`, writes its own statements, supports `--root`/`--library`, and passes planted-error self-tests |
| C6 | One backend (`rust_gen`) reads Rocq-printed `Spec.v` and generates both cores (64-bit/unsigned sizing, sets >64 members, bounded sequences/tables, in-place steps, `Option`/pairs, standalone crates) and `<name>_node` shells (checked codecs, durable store, restart loop) |
| C7 | Core gate proves `Assumptions`, `Step_reads`, `Step_closed`, `Domain_read`, `Step_index`, `Step_bounds`, `Cover`, and library-function agreement (plus domain closure, bounds, and input cases for pure decision functions); checks Rust read-set isolation (`ultrastate_reads`), `#![forbid(unsafe_code)]`, audited `src/bin/check.rs`, and structural `same-but-constants` across shipped sizes |
| C8 | Cluster/covering gate proves `Next_covers`, `Still`, `<Property>_covered`, runs `ultrastate_sweep` (full BFS or covering + symmetry), and checks kept states in Rocq with program read-back |
| C9 | Program gate proves `Restart_stored`, `Number_kept`, `Number_set`, and `Restart_agrees` tied directly to `<name>_node`'s `restored` and `RESTARTS` definitions |
| C10 | Multi-machine `ultrastate_sim` (disk, sockets, datagrams, `PacketLink`, drifting clocks, silent partitions, `ScriptedPeer`, and split-completion `IoQueue` for Rule 4 checking) checks single-node crashes exhaustively and clusters from seeds |
| C11 | Single-machine caller contracts and side-by-side core/caller exploration validate non-cluster wrappers |
| C12 | Complete four-receipt chain (`rocq`, `core`, `cluster`, `program`) sealed with SHA-256 and refused-error lists; single Rust backend (`rust_gen`) with kernel-checked spec-side read, covering, and restart proofs |

## Supporting References

- [`rocq/README.md`](rocq/README.md) — translation rules, shared libraries, and gate formats
- [`docs/compressed_state_exploration.md`](docs/compressed_state_exploration.md) — covering search, symmetry, and certificate verification
- [`docs/ultrastate_receipts.md`](docs/ultrastate_receipts.md) — receipt format, skipping, and offline checks
- [`docs/PROOF_TRANSFER.md`](docs/PROOF_TRANSFER.md) — durable-storage and delivery rules for calling programs
