# Proposal: Add Rocq Cluster/Covering Generation, Verification Gate, and `cluster.receipt.md`

## Why

Stage 2 of the Rocq transition (`ARCHITECTURE_TRANSITION_ROCQ.md`) has completed `Exec.v` /
`--only executable` (PR #3), Stage 2 `rust_gen` core generation (PR #4), and the `CoreGate` +
`rocq/core.receipt.md` pipeline (PR #5). Two gaps now block end-to-end cluster verification and
external-repository adoption:

1. **No Rocq-backed cluster/covering pipeline exists yet.** `rust_gen` skips `cluster`, `set`,
   `search`, `covered`, and `still` directives in `rocq/core.txt`, emits no `UltraCluster` lemmas
   or `Text.v`, and emits no `[features] explore` runner wired to `ultrastate_sweep`.
   `ultrastate_receipts` has no `--covering`, `--states`, or `--cluster` gate and no
   `rocq/cluster.receipt.md`. Meanwhile, two `StartPolling` gaps in `ultrastate_rust` (`Set`-typed
   event-argument extensionality and 96,000-case inline `Cases_StartPolling.v` exceeding the
   4,096 MB Rocq memory cap) prevent `examples/paxos/paxos_single` from sealing `core.receipt.md`.
2. **External repositories need pure-Rust, installable tools.** External repos (such as Longshore
   and UltraGraphDB) and CI should install and run `rocq_gen`, `rust_gen`, and
   `ultrastate_receipts` with `--root` and `--library`—without copying repo-local Python or shell
   scripts such as `scripts/plant-states.py` or `scripts/rocq-cluster.sh`.

Combining cluster/covering generation and the cluster/covering gate into one change delivers a
complete, kernel-checked cluster slice from `Spec.v` + `Exec.v` to `rocq/cluster.receipt.md`.

## What Changes

1. **Unblock `examples/paxos/paxos_single` (`StartPolling`) in `ultrastate_rust`, `rocq/step/Cover.v`, and `CoreGate`:**
   - Encode `Set`-typed (`Z -> bool`) event arguments intensionally via
     `UltraState.Finite.mem [...]` (matching `SubsetOf (zr lo hi) q := exists k, In k (subsets ...)
     /\ q = mem k` in `rocq/lib/Finite.v` without adding functional extensionality), add the
     zero-axiom intensional lemma `subset_of_ext` to `rocq/step/Cover.v` (leaving `rocq/lib/` and
     all existing `rocq.receipt.md` records current), prove per-shard `Forall` `SubsetOf` on
     `Cases_<Arm>_<digits>.v`, and refuse `Set`-typed event arguments lacking a `SubsetOf`
     constraint in `EventOK`/`LocalEventOK`/`MessageOK`.
   - Shard large `Cases_<Arm>.v` outputs (> `CHUNK_SIZE = 4,096`) into per-chunk
     `Cases_<Arm>_<digits>.v` files with per-shard subterm sharing (`Definition n<j> : Node := ...`)
     imported by an umbrella `Cases_<Arm>.v`, keeping every Rocq compilation unit well below the
     default 4,096 MB memory cap.
   - Allowlist `Cases_<Arm>_<digits>.v` shards in `CoreGate`, compiling them in parallel via
     `rocq dep`.

2. **Cluster & covering emission in `rust_gen` (`crates/ultrastate_rust`):**
   - Parse and validate `cluster`, `set`, `search full | covering`, `covered <Property>`, and
     `still proved | still computed | still invariant <Name>` in `rocq/core.txt`, keeping `restart`
     reserved. Refuse `still invariant`, single-machine covering declarations, clusters without a
     history variable, and `covered` properties lacking `<Property>_explored` in `Exec.v`.
   - Emit `UltraCluster` covering lemmas into `<dir>/covering/` (`files.txt`, `Covers.v`,
     `Order.v`, `NodeEq_<Arm>.v`, `NodeEq.v`, `Take.v`, `Next.v`, `Still.v`, and
     `Covered_<Property>.v`), using `rocq/cluster/{Equal.v,Covering.v}` and preserving hand proofs
     under `rocq/cluster/hand/<File>.v`.
   - Emit `<dir>/states/Text.v` defining `sizes'`, `Node'`/`State'`/`Change'`, `read'`,
     `inside'` (over `UltraCluster.Written.Bits` masks), `state_same'` (via `Node_eqb` and
     `UltraCluster.Compare.alike`), `compare'`, `agree_means`, `inside_ok`, and `agree_inside`.
   - Emit an optional `#[cfg(feature = "explore")]` cluster explorer under
     `out/<crate>/src/bin/check/` (keeping `src/lib.rs` `#![no_std]`, `#![forbid(unsafe_code)]`,
     zero-dependency, and unscanned in `src/bin/` by `ultrastate_reads`) wired to
     `ultrastate_sweep` (`ExpansionObserver` single-threaded full BFS or `CoveringSearch` +
     `CoveringReport::verify`) with `states [<n>]` and `read [<n>]` subcommands writing and
     reading back `Start.v`, `States_<k>.v`, `states.txt`, and `sweep.txt` against all 6
     completeness invariants.
   - Support `--sweep-path <dir>` and pinned UltraState `git` + 40-hex `rev` in
     `--manifest=standalone` so generated standalone crates build and explore cleanly in external
     repositories.

3. **Covering, states & cluster gates plus `ClusterReceipt` (`crates/ultrastate_receipts`):**
   - Add `ClusterReceipt` (`rocq/cluster.receipt.md`), `Checkout::cluster_receipts`,
     `Checkout::list_problems` exemption, and `Targets::Clusters` (`stale --targets clusters`,
     reporting `PROVE_ROCQ` / `"check-rocq-proofs"`).
   - Add `gate --covering`, `gate --states` (accepting `--explorer` or `--cargo`), and
     `gate --cluster` (forbidding `--explorer` and building the committed `out/<crate>/` from a
     staged copy under `--build` via `--cargo`), plus `--self-test`, `--root`, and `--library`
     deriving sibling `step/` and `cluster/`, with zero dependency on `ultrastate_rust` or direct
     `rust_gen` calls.
   - Update `CoreGate`'s manifest audit to require exactly one of `src/bin/check.rs` or
     `src/bin/check/main.rs`, restrict optional `ultrastate_sweep` `path` to
     `<library_parent>/crates/ultrastate_sweep`, accept a pinned UltraState `git` + 40-hex `rev`
     alongside `workspace = true`, and strip `rocq/cluster.receipt.md` in
     `RocqGate::self_test::on_fixture` and `CoreGate::self_test`.

4. **Pure-Rust self-test & refusal list (zero new Python scripts):**
   - Create `conformance/refused/cluster.txt` and pre-generated self-test fixtures under
     `conformance/fixtures/cluster/` covering covering, state-comparison, read-back (exercised
     against committed `conformance/fixtures/rocq/counter/out/counter_core`), and cluster gate
     errors.
   - Run all self-tests and fixture generation strictly inside Rust (`ultrastate_receipts gate
     --covering|--states|--cluster --self-test` and Rust tests)—explicitly **not** adding
     `scripts/plant-states.py` or `scripts/rocq-cluster.sh`.

5. **Reference receipts, thin CI wiring, and documentation:**
   - Commit standalone `conformance/fixtures/rocq/counter/out/counter_core/` and seal the
     reference 3-receipt chain (`rocq.receipt.md`, `core.receipt.md`, `cluster.receipt.md`) on
     `conformance/fixtures/rocq/counter/` (which has no legacy `gen` crate and exercises both
     `covered` and `not covered` properties).
   - Validate `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`, all 14/14 arms including
     `StartPolling`, covering, and states) end-to-end in temporary copies so
     `examples/paxos/paxos_single/out/` remains untouched until Phase 5 migration, and validate
     covering lemmas on `paxos_multi` and `vsr` (`still computed`).
   - Update the existing thin wrapper `scripts/rocq-gate.sh` and
     `.github/workflows/rocq-proofs.yml` to cover `clusters`, `conformance/fixtures/cluster/**`,
     `conformance/refused/cluster.txt`, and `*/rocq/cluster.receipt.md`.
   - Update `docs/ultrastate_receipts.md`, `rocq/README.md`, and `ARCHITECTURE_TRANSITION_ROCQ.md`
     (removing references to Python/shell helpers that are replaced by Rust binaries).

## Non-Goals

- Generating `<name>_node`, restart lemmas (`Restart_stored`, `Number_kept`, `Number_set`,
  `Restart_agrees`), `gate --program`, `program.receipt.md`, `conformance/refused/program.txt`, or
  `ultrastate_sim` node binding (separate follow-up change).
- Phase 3 widening (`i64`/unsigned, sets >64 members, `&mut` steps, `Option`/pair results, pure
  decision functions, structural `syn` `same-but-constants`, Rocq `Step_bounds`, `check.rs` AST
  audit, single-machine caller contracts).
- Phase 5 full unbounded Rocq consensus proofs and retiring `ultrastate_codegen`, legacy
  `ultrastate_tla` read/eligibility analyzers, or TLAPS.

## Impact

- **Specs:** modifies `rocq_rust_core`, `rocq_core_gate`, `ultrastate_receipts`; adds
  `rocq_cluster_gate`.
- **Crates & files:** `crates/ultrastate_rust`, `crates/ultrastate_receipts`,
  `conformance/refused/cluster.txt`, `conformance/fixtures/cluster/`, `examples/paxos/paxos_single`,
  `conformance/fixtures/rocq/counter`, `scripts/rocq-gate.sh` (thin wrapper only),
  `.github/workflows/rocq-proofs.yml`, `docs/ultrastate_receipts.md`, `rocq/README.md`,
  `ARCHITECTURE_TRANSITION_ROCQ.md`.
- **Invariants preserved:** zero new Python scripts; `ultrastate_receipts` never depends on
  `ultrastate_rust`; `src/lib.rs` of every generated core remains `#![no_std]`,
  `#![forbid(unsafe_code)]`, zero-allocation, and zero-dependency; `rust.txt` and existing
  full-exploration/TLAPS/Rocq receipts remain untouched unless their own inputs change.
