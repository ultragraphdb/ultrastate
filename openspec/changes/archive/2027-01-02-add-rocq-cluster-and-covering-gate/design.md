# Design: Rocq Cluster/Covering Generation, Verification Gate, and `cluster.receipt.md`

## Context & Goals

UltraState's target architecture (`ARCHITECTURE.md`) keeps the proof/verification toolchain
self-contained in installable Rust binaries so external repositories (Longshore, UltraGraphDB) and
CI can run the entire workflow with `--root` and `--library` instead of vendoring Python or shell
scripts:

- `rocq_gen` (`crates/ultrastate_rocq`) translates TLA+ to `Spec.v` + `Exec.v`.
- `rust_gen` (`crates/ultrastate_rust`) reads Rocq-printed `Spec.v` (+ `Exec.v` for clusters),
  emits safe cores, `src/bin/check` (including optional `explore`), `UltraStep` lemmas,
  `UltraCluster` covering lemmas, and `Text.v`.
- `ultrastate_receipts` (`crates/ultrastate_receipts`) executes `gate`, `gate --core`,
  `gate --covering`, `gate --states`, and `gate --cluster`, plus offline `check`/`stale`/`status`,
  with **zero dependency on `ultrastate_rust`**.

Design invariants:
1. **Zero new Python scripts.** Fixture planting, self-tests, state read-back, and gate
   orchestration live in Rust binaries (`ultrastate_receipts`, `rust_gen`, and generated
   `src/bin/check`). Neither `scripts/plant-states.py` nor `scripts/rocq-cluster.sh` is created.
2. **Untrusted generator.** `ultrastate_receipts` never invokes `rust_gen` and never trusts
   lemma statements or `Text.v` definitions emitted by `rust_gen`; every claim is restated by the
   gate against Rocq-printed `Spec.v`/`Exec.v` before loading generated modules.
3. **Zero-dependency core library.** Every generated `<crate>/src/lib.rs` stays `#![no_std]`,
   `#![forbid(unsafe_code)]`, zero-allocation, and dependency-free. All `std` and optional
   `ultrastate_sweep` code lives strictly under `src/bin/check/`, which `ultrastate_reads` never
   scans and `CoreGate` never enables.

---

## Design Details

### 1. Unblocking `examples/paxos/paxos_single` (`StartPolling`)

Two concrete gaps in `ultrastate_rust` blocked `paxos_single`'s `StartPolling` arm during Stage 2
validation:

- **Intensional `Set`-typed event arguments.** `rocq/lib/Finite.v` defines
  `SubsetOf (l : list Z) (q : Z -> bool) := exists k, In k (subsets l) /\ q = mem k`. Emitting a
  lambda `(fun x => ...)` for a `Set`-typed event argument fails syntactic equality against `mem k`
  without functional extensionality. Moreover, emitting `mem [...]` alone does not close
  `snd c = StartPolling a0 a1` in `Cover_<Arm>` because `c` is an abstract element of `cases_<Arm>`
  whose `ev_a0 : Z -> bool` is only known pointwise from `matches_<Arm>`. To close the proof with
  zero axioms and without touching `rocq/lib/` (keeping every existing `rocq.receipt.md` current):
  - `check.rs`'s Gallina encoder emits `UltraState.Finite.mem [e1; e2; ...]` in canonical ascending
    `subsets (zr lo hi)` order (matching `Finite.v`: `subsets [] = [[]]` and
    `subsets (x :: l) = subsets l ++ map (cons x) (subsets l)`).
  - Add the zero-axiom intensional lemma
    `subset_of_ext : forall l f g, NoDup l -> SubsetOf l f -> SubsetOf l g -> (forall x, In x l -> f x = g x) -> f = g`
    to `rocq/step/Cover.v`.
  - Prove per-shard `Forall` `SubsetOf` over `Cases_<Arm>_<digits>.v` (trivial because each case
    literally constructs `mem [...]`), and compose it with `matches_<Arm>` and `subset_of_ext` in
    `Cover_<Arm>.v` and `CoreGate`'s `probe_cover`.
  - Refuse any `Set`-typed event argument that is not constrained by `SubsetOf` in
    `EventOK`/`LocalEventOK`/`MessageOK`.
- **Multi-file `Cases_<Arm>_<digits>.v` sharding with subterm sharing.** Inline `StartPolling`
  emitted 96,000 cases (~50 MB) in one file, exceeding the default 4,096 MB Rocq memory cap. When
  an arm exceeds `CHUNK_SIZE` (`4,096` cases), `src/bin/check.rs` emits:
  - `Cases_<Arm>_1.v`, `Cases_<Arm>_2.v`, ... (each `<= 4,096` cases, with per-shard local
    sharing `Definition n<j> : Node := ...` and `Definition o<j> : NodeOut := ...` plus a local
    `vm_compute` count lemma `cases_<Arm>_<i>_count` and check lemma `cases_check_<Arm>_<i>`);
  - an umbrella `Cases_<Arm>.v` importing the shards, concatenating `cases_<Arm>`, defining
    `cases_<Arm>_count` as the sum of shard counts, and proving `cases_check_<Arm>` from the
    shard lemmas.
  - Single-chunk arms (`<= 4,096` cases) keep the existing single-file `Cases_<Arm>.v` layout;
    multi-chunk arms (including `lease`'s `Tick` and `Release` and `paxos_single`'s `StartPolling`)
    shard cleanly while keeping the umbrella `Cases_<Arm>.v` count and `Cover_<Arm>` contract
    unchanged (`lease` keeps `88,590` cases and `18` gate-probe lemmas; `lease/rocq/core.receipt.md`
    is re-sealed after the emitter change).
  - `CoreGate` validates shard filenames strictly against `^Cases_<Arm>_[1-9][0-9]*\.v$` (no
    arbitrary `.v` files accepted), stages them beside `Cases_<Arm>.v`, and compiles shards in
    parallel using `rocq dep` under `Caps`.

### 2. `core.txt` Cluster Directives (`ultrastate_rust` and `ultrastate_receipts`)

Extend both `CoreList` (`ultrastate_rust`) and `CoreConfig` (`ultrastate_receipts`) to parse and
validate the Stage 2 cluster directives while keeping `restart` reserved for the follow-up node
change:

| Directive | Syntax | Validation |
|---|---|---|
| `cluster` | `cluster <Name>` | Optional; at most one; marks spec as cluster exploration target |
| `set` | `set <VarName>` | Optional; repeatable; names history variables modeled as sets (else sequences) |
| `search` | `search full \| covering` | Optional; defaults to `full` when `cluster` is set; at most one |
| `covered` | `covered <Property>` | Requires `search covering`; repeatable, unique |
| `still` | `still proved \| still computed \| still invariant <Name>` | At most one; `still invariant` is parsed cleanly so both `rust_gen` and `ClusterGate` refuse it explicitly with the reason stated in `rocq/README.md` |
| `restart` | `restart <Event>` | Passed over (reserved for `<name>_node` / `--program` change) |

Additional validation rules in `rust_gen` when `search covering` is declared:
- Refuse single-machine specs (no `State` / `Message`).
- Refuse clusters without at least one history field on `State`.
- Refuse missing `still` line (`Next_covers` is false without `Still`).
- Refuse `still invariant <Name>` (covering search does not establish reachability of kept states).
- Refuse any `covered <Property>` lacking `<Property>_explored` in `Exec.v`.

### 3. `UltraCluster` Covering Lemma Generation (`<dir>/covering/`)

When `rocq/core.txt` declares `search covering`, `rust_gen --files=<dir>` (and
`rust_gen --lemmas-only --files=<dir>`) reads Rocq-printed declarations from `Spec.v` and `Exec.v`
(`State`, `StateX`, `Init`, `Take`, `Next`, `StateXOK`, `<Property>`, `<Property>_explored`,
and `stillX` when `still computed`) and writes `<dir>/covering/`:

| File | Contents |
|---|---|
| `files.txt` | Ordered list of `.v` files to compile |
| `Names.v` | `EventDomain` and unfold tactics (shared contract with core lemmas) |
| `Covers.v` | `Covers`, `StateOK`, `Offered`, and `Still` (extracted directly from each history conjunct in Rocq-printed `Take` under `StateXOK` index domains; `rust_gen` never interprets history terms) |
| `Order.v` | `NodeEq_refl`, `NodeEq_sym`, `NodeEq_trans`, `NodeEq_dec`, `Covers_refl`, `Covers_trans` (via `UltraCluster.Equal` and `UltraCluster.Covering`) |
| `NodeEq_<Arm>.v`, `NodeEq.v` | Per-arm `Step_NodeEq_<Arm>` and combined `Step_NodeEq` |
| `Take.v`, `Next.v` | `Take_covers` and `Next_covers` (via `take_covers_script` / `next_covers_script`) |
| `Still.v` | `Still_all` (`still proved`, via `still_script`) or `Still_computed` (`still computed`, referencing `Proof.Exec.stillX`) |
| `Covered_<Property>.v` | `<Property>_covered` (via `covered_script`; for properties using `exists` over a set-typed history, emit the lemma header and require `rocq/cluster/hand/Covered_<Property>.v`) |

If `rocq/cluster/hand/<File>.v` exists, `rust_gen` leaves it unmodified and retains the generated
statement as the contract. Under `rocq/cluster/hand/`, no file participates in `rocq.receipt.md` or
`core.receipt.md`, so editing a covering hand proof invalidates only `cluster.receipt.md`.

### 4. `Text.v` and Optional `#[cfg(feature = "explore")]` Explorer (`src/bin/check/`)

For every cluster spec (`cluster` declared in `core.txt`, or `State`/`Message` present in a
cluster `Spec.v`):

- **`<dir>/states/Text.v`:** emitted by `rust_gen --files=<dir>` containing:
  - `#[local] Instance sizes' : Constants := <instance>.`
  - `Node'` (when `Node` contains `Set` fields, replacing each subset with `UltraCluster.Written.Bits`
    `st' mask` and `Z -> Set` with `Z -> Bits`), list constructors `C<i>'`/`N<i>'`, `State'`,
    `Change'`, `Kept_<v>'`/`Now_<v>'`, `read'`, `inside_<Type>'`, and `inside'` (using
    `UltraCluster.Written.bits_within` / `d_bits` / `written_by`). Refuse clusters containing a
    subset inside a non-`Node` record, a `Message`, or a `list`.
  - `state_same'` (short-circuit `Node_eqb` + `UltraCluster.Compare.alike`), `after'`, `truths'`
    (in `proof.txt` order), and `compare'` (substituting `Proof.Exec.stillX` for `fun _ => true`
    when `still computed`).
  - `Theorem agree_means`, `Theorem inside_ok`, and `Theorem agree_inside` (zero axioms).
- **Module layout under `out/<crate>/src/bin/check/`:** Rust supports multi-file binaries
  natively at `src/bin/check/main.rs` (keeping every file under ~400 lines with zero `Cargo.toml`
  `[[bin]]` path changes—`CoreGate` and `ClusterGate` manifest audits require **exactly one** of
  `src/bin/check.rs` or `src/bin/check/main.rs`, refusing if both or neither exist). Submodules:
  - `main.rs`: dispatches default core case emission (`<dir>`) and `#[cfg(feature = "explore")]`
    `<dir> states [<n>]` / `<dir> read [<n>]` (default `n = 5,000`).
  - `explore.rs` (`#[cfg(feature = "explore")]`): implements `ultrastate_sweep::Model` over the
    core crate's checked `init_node`/`step`, evaluates properties (in `proof.txt` order for those
    decided by `Exec.v`), runs single-threaded full BFS with `ExpansionObserver` (deterministic
    byte-identical output) or `CoveringSearch` + `CoveringReport::verify` (using generated
    `Covering` impl naming `Next_covers` and each `<Property>_covered`), and handles `states`/`read`.
  - `states_emit.rs` (`#[cfg(feature = "explore")]`): emits `Start.v`, `States_<k>.v` (shared
    `n<j>'`, `m<j>'`, `w<j>'`, `e<j>'`, `h<j>'`, 50 cases per `c<j>'`, `computed_once`),
    `states.txt` (including `search`, counts, `conditions Next_covers`, `covered <P> <P>_covered`,
    and `violated <P>`), and `sweep.txt` (report without elapsed wall-time).
  - `states_read.rs` (`#[cfg(feature = "explore")]`): parses `Start.v` and every `States_<k>.v`
    back using checked core constructors and enforces all 6 invariants from `rocq/README.md`:
    (1) `init'` equals cluster initial state;
    (2) exact bijection between file states and kept states (no duplicates, none missing, exact
        per-file counts);
    (3) truth values match cluster evaluation;
    (4) written successors match `next` (no duplicates, none missing);
    (5) every successor is kept, or covered by a kept state under `control`/`covers`;
    (6) lemma counts in every file match `states.txt`.
- **Standalone manifest (`--manifest=standalone`):**
  - `[features]` defines `explore = ["dep:ultrastate_sweep"]` (never in `default`).
  - Optional `ultrastate_sweep` dependency uses:
    - `{ workspace = true, optional = true }` in workspace mode;
    - `{ path = "<dir>", optional = true }` when `--sweep-path <dir>` is passed (for local/vendored
      external repos);
    - `{ git = "https://github.com/ultragraphdb/ultrastate.git", rev = "<40-hex>", optional = true }`
      in `--manifest=standalone` without `--sweep-path` (reading the pinned rev from
      `--sweep-rev <40-hex>` or the repo's `conformance/pins` / git `HEAD`).
  - Update `CoreGate` and `ClusterGate` manifest audits
    (`crates/ultrastate_receipts/src/types/core_gate/manifest/`) to allow optional
    `ultrastate_sweep` strictly behind `[features] explore` using:
    1. `workspace = true`;
    2. `path = "..."` **only** when canonically resolving to `<library_parent>/crates/ultrastate_sweep`
       (UltraState's own `ultrastate_sweep` crate beside `--library`, refusing arbitrary local paths);
    3. `git = "https://github.com/ultragraphdb/ultrastate.git"` paired with a 40-hex `rev`
       (refusing `branch`, `tag`, `package`, `registry`, or any third-party `git` URL).

### 5. `ClusterGate` in `ultrastate_receipts`

Add `crates/ultrastate_receipts/src/types/cluster_gate/` with three subcommands under `gate`:

- **`gate --covering <folder> --files <dir>`:**
  - Accepts either a specification folder (`rocq/core.txt`, `rocq/out/{Spec,Exec}.v`,
    `rocq/cluster/hand/`, `<dir>/covering/`) or a fixture folder holding `fixture.txt`.
  - Runs Rocq to print `State`, `Init`, and `Exec.StateXOK`, writes `Covers` and `StateOK` itself,
    and compiles gate-owned probes before loading generated modules:
    - `Covers` (`reflexivity` tying `Proof.Covers.{Covers, StateOK}` to gate definitions);
    - `Covers_refl`, `Covers_trans` (`Order.v`);
    - `Next_covers` (`Next.v`);
    - `Still` (`Still.v` + `Next.v`, proving `StateXOK sx -> StateOK (den sx)` and decided network
      via `Message_eqb_ok` inside the gate; refuses `still invariant` or missing `still` while
      still running other claims);
    - `<Property>_covered` (`Covered_<Property>.v`).
  - Checks `Print Assumptions` against `rocq-axioms.txt`. Writes no receipt.
- **`gate --states <folder> --files <dir> [--explorer PROG | --cargo PROG]`:**
  - Writes no receipt. Unless reading pre-written fixture `states/` (`fixture.txt`), runs
    `--explorer PROG` or builds a staged copy of `out/<crate>/` under `<build>/explorer_src/`
    (rewriting any validated relative `ultrastate_sweep` `path` to its canonical path when staged)
    via `--cargo PROG` (default `cargo`) with `run --release --features explore --target-dir
    <build>/cargo-target --manifest-path <staged>/Cargo.toml -- <ws_states_dir> states`, where
    `<ws_states_dir>` holds a copy of `<files>/states/Text.v` under `<build>/cluster/<label>/states/`.
    Neither `out/<crate>/` (including `Cargo.lock`) nor `--files <dir>` is ever modified.
  - Checks directory hygiene (`Text.v`, `Start.v`, exact `States_1..N.v`, no stray `.v`),
    summed state/successor counts against `states.txt` and `sweep.txt`, and zero `violated` lines.
  - Compiles gate-owned probes verifying `Text.v` (`sizes'`, `compare'` with `stillX` when
    `still computed`, `agree_means`, `inside_ok`, `agree_inside`), `Start.v` (`init_agrees`), and
    every `States_<k>.v` (`states_agree` with counts parsed from file text), checking
    `Print Assumptions` against `rocq-axioms.txt`.
- **`gate --cluster <folder> --files <dir> [--cargo PROG]`:**
  - Forbids `--explorer` (only `gate --states` accepts `--explorer` because `gate --cluster` seals
    `rocq/cluster.receipt.md` and must compile and run the committed `out/<crate>/` itself,
    matching `CoreGate`'s `--rustc` trust model).
  1. Skips all work when `rocq/cluster.receipt.md` is `Status::Current`.
  2. Refuses to run while sibling `rocq/core.receipt.md` is not `Status::Current`.
  3. Runs `--covering` if `core.txt` declares `search covering`.
  4. Runs `--states` using the staged copy under `<build>/explorer_src/` and `<ws_states_dir>`
     (strictly leaving `out/<crate>/` and `--files <dir>` read-only).
  5. Cross-checks that `states.txt`'s `search` matches `core.txt`, that `conditions Next_covers`
     and every `covered <Property> <Property>_covered` line were proved in step 3.
  6. Re-snapshots every input (and re-checks sibling `core.receipt.md` currency); only if
     unchanged writes `rocq/cluster.receipt.md`.
- All three commands accept `--root DIR`, `--library DIR` (deriving sibling `step/` and `cluster/`
  beside `lib/`, with explicit check that `cluster/` exists), `--build DIR`, `--rocq PROG`,
  `--jobs`, `--memory-mb`, and `--seconds`.

### 6. `ClusterReceipt` and Checkout Integration

Add `crates/ultrastate_receipts/src/types/cluster_receipt/`:
- Sealed fields: `Search` (`full` or `covering`), `Crate`, `Instance`, `StatesKept`,
  `StateFiles`, `Successors`, `Sweep` report (without wall-time), `Conditions` lemma, and
  per-property status for every property in `proof.txt`: `explored` (decided by `<Property>X`
  under `search full`), `covered by <Lemma>` (declared `covered` and proved under
  `search covering`), `not covered` (decided by `<Property>X` in `Exec.v` but not declared
  `covered` under `search covering`, e.g. `HeardOfFull` in `counter`), or `not explored` (absent
  from `Exec.v`, i.e. `<Property>X` omitted).
- Sealed SHA-256 inputs: `rocq-version`, `rocq/core.txt`, `rocq/proof.txt`, `Spec.v`/`out/Spec.v`,
  `Exec.v`/`out/Exec.v`, every `.v` under `rocq/cluster/hand/`, every `.v` under `rocq/lib/`,
  `rocq/step/`, and `rocq/cluster/`, `core_sha256` of `out/<crate>/` (plus `<crate>/build.rs` and
  `build = ...` absence check), `rocq-axioms.txt`, and `conformance/refused/cluster.txt`, plus
  trailing `Content: <sha256>`.
- Currency also requires sibling `rocq/core.receipt.md` to be `Status::Current`.
- Existing-receipt discovery only (`Checkout::cluster_receipts()`); registered in
  `Checkout::list_problems` `known`; checked by `ultrastate_receipts check`; listed by
  `Targets::Clusters` (`stale --targets clusters`, `"target": "check-rocq-proofs"`).

### 7. Pure-Rust Self-Test & `conformance/refused/cluster.txt`

Create `conformance/refused/cluster.txt` (3-column tab-separated, sorted alphabetically) and
pre-generated fixtures under `conformance/fixtures/cluster/` with **no Python scripts**:
- Covering cases: clean bases (`paxos_single`, `paxos_multi`, `still-computed`) plus planted
  errors (`history-reads-network`, `property-asks-message`, `next-covers-without-still`,
  `covers-without-history`, `still-says-less`, `still-from-invariant`, `missing-still-line`,
  `admitted-covering-lemma`, `unlisted-covering-axiom`).
- State-comparison cases: clean base (`states-paxos_single`, compact subset of kept states with
  checked `Text.v` and `sweep.txt`) plus planted errors generated once in Rust (by a test helper or
  committed minimal overlays, never `scripts/plant-states.py`): `missing-states-file`,
  `extra-states-file`, `states-txt-count-mismatch`, `sweep-count-mismatch`, `violated-property`,
  `state-outside-domain`, `state-not-still`, `wrong-property-truth`, `extra-successor`,
  `missing-successor`, `wrong-lemma-count`, `admitted-states-lemma`, `unlisted-states-axiom`,
  `text-missing-property`, and `unseen-state-read-back` (accepted by Rocq, refused by `read`).
- Cluster orchestration cases: `stale-core-receipt`, `unproved-covered-claim`.

`ultrastate_receipts gate --covering --self-test`, `gate --states --self-test`, and
`gate --cluster --self-test` enforce 1:1 agreement across `conformance/refused/cluster.txt`,
fixture folders, and the compiled `CLUSTER_CASES` table, stripping `rocq.receipt.md`,
`core.receipt.md`, and `cluster.receipt.md` inside temp copies. In particular,
`gate --cluster --self-test` verifies `unseen-state-read-back` against the committed
`conformance/fixtures/rocq/counter/out/counter_core` (staged and built once into
`<build>/cargo-target`), asserting that Rocq accepts the tampered `States_1.v` while `counter_core`'s
`read` subcommand rejects it (zero Python, zero `rust_gen`). Reference receipts for `counter`
(`rocq.receipt.md`, `core.receipt.md`, `cluster.receipt.md`) live on
`conformance/fixtures/rocq/counter/`; `examples/paxos/paxos_single` is validated end-to-end in temp
copies without touching its legacy `examples/paxos/paxos_single/out/` crate until Phase 5.

### 8. External-Repo Portability (Zero Python Scripts)

An external repository (e.g. Longshore) needs only:
```sh
cargo install --git https://github.com/ultragraphdb/ultrastate.git --rev <REV> \
  ultrastate_rocq ultrastate_rust ultrastate_receipts

rust_gen --manifest=standalone --files=target/rocq/core --root . --library <UL>/rocq/lib spec/rocq
ultrastate_receipts gate --core    --root . --library <UL>/rocq/lib --files target/rocq/core spec
ultrastate_receipts gate --cluster --root . --library <UL>/rocq/lib --files target/rocq/core spec
ultrastate_receipts check          --root . --library <UL>/rocq/lib
```
`scripts/rocq-gate.sh` in this repo stays strictly a thin convenience wrapper (updated to invoke
`--cluster` and `stale --targets clusters` and run the cluster self-test); no external repo needs
to copy it or any Python script.

---

## Epistemic Classification

| Claim | Status | Mechanism |
|---|---|---|
| `Covers` order, `Step_NodeEq`, `Take_covers`, `Next_covers`, `Still`, `<Property>_covered` | **Proved** (Rocq kernel) | Gate-owned probes over `Spec.v`/`Exec.v` with `Print Assumptions` checked against `rocq-axioms.txt` |
| Every kept state in `Start.v`/`States_<k>.v` satisfies `StateXOK`, `stillX`, property truths, and exact `nextX` successors | **Proved** (Rocq kernel) | Gate-owned `Text`, `Start`, `States_<k>` probes using `UltraCluster.Compare.computed_once` and `Written.d_bits` |
| `Set` event args in `Cases_<Arm>_<i>.v` match `SubsetOf` | **Proved** (Rocq kernel) | Intensional `UltraState.Finite.mem [...]` + `subset_of_ext` in `rocq/step/Cover.v` + per-shard `Forall` `SubsetOf`, without functional extensionality |
| `src/lib.rs` is `#![no_std]`, `#![forbid(unsafe_code)]`, zero-alloc, zero-dep, and read-isolated | **By construction + checked** | `rust_gen` emission, `rustc` zero-feature build, `CoreGate` manifest audit, `ultrastate_reads` |
| `Start.v`/`States_<k>.v` match the exact kept set of the exploration (no unseen or omitted state) | **Checked within bounds** | `src/bin/check` `read` subcommand checking all 6 invariants on the checked core |
| Covering search reaches no violating state within configured `instance` bounds | **Checked within bounds** | `ultrastate_sweep` `CoveringSearch` + `CoveringReport::verify` (safety only; not liveness/fairness) |
| Receipt currency across `rocq`, `core`, `cluster` | **Checked offline** | SHA-256 chain + `build.rs` absence + sibling currency + `conformance/refused/cluster.txt` |
| Rocq kernel, `rustc`, `ultrastate_sweep`, `ultrastate_reads`, `src/bin/check` (`explore` + `read`) | **Trusted (TCB)** | External tools / audited harnesses (Note: `src/bin/check` AST audit lands in Phase 3) |

---

## Critical Thinking Evaluation (Paul & Elder)

| Element / Standard | Question / Assessment | Where Met |
|---|---|---|
| **Purpose** | Does this close both cluster soundness and external-repo usability without script sprawl? | Combines `rust_gen` cluster/covering emission + `ClusterGate` + `cluster.receipt.md` + `StartPolling` fix in pure Rust binaries |
| **Question at Issue** | What separates Rocq-proved state properties from what only the explorer read-back can check? | Explicit 6-invariant `read` section + `unseen-state-read-back` planted fixture (`Design §4, §7`) |
| **Information** | Grounded in actual `rocq/cluster/*.v`, `Finite.v`, `ultrastate_sweep` APIs, and `CoreGate` manifest audit? | Yes: verified `Written.Bits`, `Compare.computed_once`, `CoveringSearch`, `ExpansionObserver`, `SubsetOf := ... mem k`, and `manifest/mod.rs` |
| **Inference / Interpretation** | Does `mem [...]` alone close `Cover_<Arm>` without functional extensionality? | No—`c` is abstract; `subset_of_ext` in `rocq/step/Cover.v` + per-shard `Forall` `SubsetOf` closes `ev_a0 = a0` with zero axioms without touching `rocq/lib/` |
| **Concepts** | Clear distinction between `core.receipt.md` (single-step `Step`) and `cluster.receipt.md` (cluster `Next`/covering/kept states)? | Separate receipts, refusal lists (`rust.txt` vs `cluster.txt`), and hand folders (`core/hand/` vs `cluster/hand/`) |
| **Assumptions** | Hidden assumptions about external repos, arbitrary local paths, `--explorer`, or Cargo mutating `out/<crate>/`? | Eliminated: pinned UltraState `git`+`rev` or `<library_parent>/crates/ultrastate_sweep` only; `--explorer` forbidden on `--cluster`; staged `<build>/explorer_src/` + `<ws_states_dir>` keep source and `--files` immutable |
| **Implications** | Risk of `src/bin/check.rs` exceeding 400 lines, leaking `std`/`ultrastate_sweep` into `src/lib.rs`, or colliding with legacy `examples/paxos/paxos_single/out/`? | Multi-file `src/bin/check/{main,explore,states_emit,states_read}.rs` (XOR `check.rs`); `src/lib.rs` stays `#![no_std]` and zero-dep; reference 3-receipt chain committed on `counter` while `paxos_single` runs in temp copies |
| **Point of View** | Considers both adversarial tampered generator/proof inputs and legitimate external-repo CI? | Gate restates every claim independently; `cargo install` binaries take `--root`/`--library`/`--cargo` (`--explorer` on receiptless `--states` only) |
| **Clarity & Precision** | Exact filenames, directives, probe claims, and CLI flags specified? | Tables in §§1–6 pin every directive, lemma file, probe name, receipt field, and CLI flag |
| **Accuracy** | Are non-guarantees (no liveness, `read` still trusted until Phase 3 AST audit) stated honestly? | Yes: Epistemic table explicitly places `src/bin/check` (`explore` + `read`) in TCB until Phase 3 |
| **Depth & Breadth** | Covers `still proved`, `still computed`, `still invariant`, `exists` over history set, multi-shard `Cases_<Arm>_<i>.v`, and standalone deps? | Covered across §§1–5 and §7 fixtures (`paxos_single`, `paxos_multi`, `vsr`, `counter`) |
| **Logic & Fairness** | No circularity in `Still` or `Covers` definitions? | `Still` is restated without `Covers.Still`; `Next_covers` consumes `Covers.Still`; `Covers` is pinned by `reflexivity` to gate definitions |

---

## Risks & Mitigations

| Risk | Mitigation |
|---|---|
| `vm_compute` memory/time on `paxos_single` (~68,500 kept covering states) | Per-file `n<j>'`/`m<j>'`/`w<j>'`/`e<j>'`/`h<j>'` sharing, 50-case `c<j>'` groups, `computed_once`, parallel capped `rocq compile` jobs (`Caps`), and compact fixture subset (`states-paxos_single`) for fast CI self-test |
| `src/bin/check/main.rs` layout change affecting `CoreGate` manifest audit | Require **exactly one** of `src/bin/check.rs` (single-machine crates like `lease_core`) or `src/bin/check/main.rs` (multi-file cluster crates), refusing both or neither |
| Cargo creating `Cargo.lock` or writing into `--files <dir>` during `--states`/`--cluster` | Stage `out/<crate>/` under `<build>/explorer_src/` and copy `Text.v` into `<build>/cluster/<label>/states/` so both source trees and `--files` stay strictly read-only |
| Offline/air-gapped external repo unable to fetch `ultrastate_sweep` via `git` | Support `--sweep-path <dir>` override in `rust_gen` alongside default pinned `git` + 40-hex `rev` |
| Large fixture footprint in git for `conformance/fixtures/cluster/` | Share clean bases (`paxos_single`, `paxos_multi`, `still-computed`, `states-paxos_single`) via minimal single-file overlays matching the `conformance/fixtures/core/` pattern |
| Mutation testing runtime on new `cluster_gate` shell/process tests | Scope `.cargo/mutants.toml` to decision-heavy pure-Rust modules (`cluster_receipt/*.rs`, `cluster_gate/{manifest,plan,reads,self_test}/*.rs`, `ultrastate_rust` covering/text/sharding modules) |
