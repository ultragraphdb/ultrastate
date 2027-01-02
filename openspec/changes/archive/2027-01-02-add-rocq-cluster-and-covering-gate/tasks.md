All code changes follow `AGENTS.md` (files under ~400 lines, Apache-2.0 headers, static dispatch,
private fields on public types, no `prelude`, mirrored `tests/`). All new generation, fixture
building, read-back checking, and self-testing logic lives in installable Rust binaries—add **no**
Python scripts (`scripts/plant-states.py`) and **no** new shell orchestrators
(`scripts/rocq-cluster.sh`).

## 0. Prerequisites

- [x] 0.1 Confirm `add-rocq-core-gate-and-receipt` (PR #5) is merged on `main`, and verify pinned
  `rocq` matching `rocq-version` is installed for local Rocq integration tests.

## 1. Unblock `paxos_single` (`StartPolling`) and parse cluster `core.txt` directives

- [x] 1.1 Add zero-axiom intensional `subset_of_ext` to `rocq/step/Cover.v` (leaving `rocq/lib/`
  and existing `rocq.receipt.md` records untouched). Update
  `crates/ultrastate_rust/src/types/check_emit/` and `lemmas_emit/` to encode `Set`-typed
  (`Z -> bool`) event arguments intensionally via `UltraState.Finite.mem [...]` in canonical
  `subsets (zr lo hi)` order with per-shard `Forall` `SubsetOf` proofs (closing `Cover_<Arm>` via
  `subset_of_ext`, refusing `Set`-typed event arguments lacking `SubsetOf` in
  `EventOK`/`LocalEventOK`/`MessageOK`), and shard arms exceeding `CHUNK_SIZE` (`4,096` cases) into
  `Cases_<Arm>_<digits>.v` files (with per-shard `Definition n<j> : Node := ...` /
  `o<j> : NodeOut := ...` sharing and local `vm_compute` count/check lemmas) imported by an
  umbrella `Cases_<Arm>.v`.
- [x] 1.2 Update `CoreGate` (`crates/ultrastate_receipts/src/types/core_gate/`) to accept shard
  files matching `^Cases_<Arm>_[1-9][0-9]*\.v$` compiled in parallel via `rocq dep`, handle
  `UltraState.Finite.mem [...]` + per-shard `Forall` `SubsetOf` (`subset_of_ext`) in
  `probe_cover`, require **exactly one** of `src/bin/check.rs` or `src/bin/check/main.rs` (refusing
  both or neither), restrict optional `ultrastate_sweep` `path` to canonically resolve to
  `<library_parent>/crates/ultrastate_sweep`, and allow pinned
  `git = "https://github.com/ultragraphdb/ultrastate.git"` + 40-hex `rev` behind `[features]
  explore` (refusing `branch`, `tag`, `package`, `registry`, arbitrary local paths, or third-party
  `git` URLs).
- [x] 1.3 Extend `CoreList` (`crates/ultrastate_rust`) and `CoreConfig` (`crates/ultrastate_receipts`)
  to parse and validate `cluster`, `set`, `search full | covering`, `covered <Property>`, and
  `still proved | still computed | still invariant <Name>` (keeping `restart` reserved for the
  node/program change). Enforce refusal rules for `still invariant`, missing `still`, single-machine
  covering, clusters without histories, and `covered` properties lacking `<Property>_explored`.
- [x] 1.4 Add mirrored pure-Rust unit tests in `ultrastate_rust` and `ultrastate_receipts` covering
  intensional `mem [...]` emission, unconstrained `Set` event-arg refusal, `Cases_<Arm>_<digits>.v`
  sharding, shard allowlist enforcement, `check.rs` XOR `check/main.rs` refusal, `git`+`rev` and
  `<library_parent>/crates/ultrastate_sweep` manifest rules, `core.txt` directive parsing/refusals,
  and a `has_rocq`-guarded test verifying all 14/14 `paxos_single` `Cases_*` and `Cover_*` lemmas
  compile under the 4,096 MB cap. Re-seal `conformance/fixtures/rocq/lease/rocq/core.receipt.md`
  (`88,590` cases, `18` lemmas).

## 2. `UltraCluster` covering lemmas, `Text.v`, and `#[cfg(feature = "explore")]` explorer in `rust_gen`

- [x] 2.1 Extend `RocqReader` (`crates/ultrastate_rust`) to read `Spec.v` + `Exec.v` declarations
  needed for clusters (`State`, `StateX`, `Init`, `Take`, `Next`, `StateXOK`, `<Property>`,
  `<Property>_explored`, and `stillX` when `still computed`).
- [x] 2.2 Implement `<dir>/covering/` emission (`files.txt`, `Names.v`, `Covers.v`, `Order.v`,
  `NodeEq_<Arm>.v`, `NodeEq.v`, `Take.v`, `Next.v`, `Still.v`, `Covered_<Property>.v`) using
  `rocq/cluster/{Equal.v,Covering.v}`, preserving `rocq/cluster/hand/<File>.v` overrides under
  generated contracts and supporting `exists` over set-typed histories via `hand/`.
- [x] 2.3 Implement `<dir>/states/Text.v` emission (`sizes'`, `Node'` with
  `UltraCluster.Written.Bits`, `C<i>'`/`N<i>'`, `State'`, `Change'`, `read'`, `inside_<Type>'`,
  `inside'`, `state_same'`, `after'`, `truths'`, `compare'`, `agree_means`, `inside_ok`,
  `agree_inside`), refusing subsets inside non-`Node` records, `Message`, or `list`.
- [x] 2.4 Refactor cluster check-binary emission to multi-file `out/<crate>/src/bin/check/{main,explore,states_emit,states_read}.rs`
  (leaving single-machine crates at `src/bin/check.rs` and keeping `src/lib.rs` `#![no_std]`,
  `#![forbid(unsafe_code)]`, zero-dependency, and unscanned in `src/bin/`). Wire
  `#[cfg(feature = "explore")]` to `ultrastate_sweep` (`ExpansionObserver` single-threaded full BFS
  and `CoveringSearch` + `CoveringReport::verify` with generated `Covering` impl), implement
  `states [<n>]` and `read [<n>]` enforcing all 6 read-back invariants through checked core
  constructors, and add `--sweep-path <dir>` / `--sweep-rev <40-hex>` to `rust_gen` for
  `--manifest=standalone` external-repo crates.
- [x] 2.5 Add mirrored pure-Rust unit tests (plus `has_rocq`-guarded tests on `counter`,
  `paxos_single`, `paxos_multi`, and `vsr` `still computed`) covering covering lemma generation,
  hand-proof preservation, `Text.v` emission/refusals, standalone manifest flags, `explore`
  state emission, and all 6 read-back invariants (including rejecting an unseen state).

## 3. `ClusterReceipt`, `Checkout` integration, and `ClusterGate`

- [x] 3.1 Add `crates/ultrastate_receipts/src/types/cluster_receipt/` reading, writing, sealing,
  and comparing `rocq/cluster.receipt.md` (recording `Search`, `Crate`, `Instance`, `StatesKept`,
  `StateFiles`, `Successors`, `Sweep` without wall-time, `Conditions`, per-property statuses,
  `rocq-version`, `core.txt`, `proof.txt`, `Spec.v`, `Exec.v`, `rocq/cluster/hand/`, `rocq/lib/`,
  `rocq/step/`, `rocq/cluster/`, `core_sha256`, `<crate>/build.rs` absence, `rocq-axioms.txt`,
  `conformance/refused/cluster.txt`, trailing `Content:` hash, and sibling `rocq/core.receipt.md`
  currency). Discover existing `rocq/cluster.receipt.md` files only.
- [x] 3.2 Extend `Checkout::cluster_receipts`, `Checkout::list_problems` (`known`),
  `Checkout::report`, and `Targets::Clusters` (`stale --targets clusters` with `PROVE_ROCQ` /
  `"check-rocq-proofs"`).
- [x] 3.3 Implement `crates/ultrastate_receipts/src/types/cluster_gate/` (`covering`, `states`,
  `cluster`, `probe`, `runner`, `self_test`) with zero dependency on `ultrastate_rust`:
  - `gate --covering <folder> --files <dir>` (gate-owned `Covers`, `Covers_refl`, `Covers_trans`,
    `Next_covers`, `Still` with `StateXOK -> StateOK (den sx)` and `Message_eqb_ok`,
    `<Property>_covered`, `rocq/cluster/hand/` contract enforcement, `Print Assumptions`);
  - `gate --states <folder> --files <dir> [--explorer PROG | --cargo PROG]` (directory hygiene,
    count sums, zero `violated`, staging `out/<crate>/` under `<build>/explorer_src/` and copying
    `Text.v` into `<build>/cluster/<label>/states/` so `out/<crate>/` and `--files` stay read-only,
    `cargo run --release --features explore --target-dir <build>/cargo-target` under `Caps`,
    gate-owned `Text`/`Start`/`States_<k>` probes, `Print Assumptions`);
  - `gate --cluster <folder> --files <dir> [--cargo PROG]` (forbidding `--explorer`, current skip,
    sibling `core.receipt.md` currency, covering + states orchestration using staged copy under
    `<build>`, `states.txt` `conditions`/`covered` cross-check, re-snapshot before sealing
    `cluster.receipt.md`).
  - Derive sibling `step/` and `cluster/` beside `--library` across all three commands (refusing
    missing `cluster/`), and enforce the same `check.rs` XOR `check/main.rs` and
    `ultrastate_sweep` `path` (`<library_parent>/crates/ultrastate_sweep`) / `git`+`rev` manifest
    rules.
- [x] 3.4 Extend `crates/ultrastate_receipts/src/types/command/command_gate.rs` with `--covering`,
  `--states`, `--cluster`, `--explorer` (`--states` only; refused on `--cluster`), `--cargo`, and
  `--self-test` grammar and refusals, and update `RocqGate::self_test::on_fixture` and
  `CoreGate::self_test` to strip `rocq/cluster.receipt.md`.
- [x] 3.5 Add mirrored pure-Rust unit tests (using fake `rocq`/`cargo`/`explorer` harness, no
  `rocq` required in CI) covering `ClusterReceipt`, `Targets::Clusters`, CLI grammar (including
  refusing `--explorer` on `--cluster`), source/`--files` immutability, covering/states/cluster
  probe generation, preconditions, and `states.txt` cross-check refusals.

## 4. `conformance/refused/cluster.txt` and pure-Rust self-test fixtures

- [x] 4.1 Create `conformance/refused/cluster.txt` (3-column tab-separated, sorted alphabetically)
  listing every planted covering, state-comparison, read-back, and cluster gate error.
- [x] 4.2 Commit compact pre-generated clean bases (`paxos_single`, `paxos_multi`,
  `still-computed` with `rocq_gen`-generated `Exec.v` holding `stillX`/`stillX_ok`, and
  `states-paxos_single`) and minimal overlay planted-error fixtures under
  `conformance/fixtures/cluster/` generated strictly via Rust (no `scripts/plant-states.py`):
  covering errors (`history-reads-network`, `property-asks-message`, `next-covers-without-still`,
  `covers-without-history`, `still-says-less`, `still-from-invariant`, `missing-still-line`,
  `admitted-covering-lemma`, `unlisted-covering-axiom`), state-comparison errors
  (`missing-states-file`, `extra-states-file`, `states-txt-count-mismatch`,
  `sweep-count-mismatch`, `violated-property`, `state-outside-domain`, `state-not-still`,
  `wrong-property-truth`, `extra-successor`, `missing-successor`, `wrong-lemma-count`,
  `admitted-states-lemma`, `unlisted-states-axiom`, `text-missing-property`,
  `unseen-state-read-back`), and cluster errors (`stale-core-receipt`, `unproved-covered-claim`).
- [x] 4.3 Implement `CLUSTER_CASES` and `ClusterGate::self_test` for `--covering --self-test`,
  `--states --self-test`, and `--cluster --self-test`, enforcing 1:1 agreement with
  `conformance/refused/cluster.txt` and `conformance/fixtures/cluster/`, stripping all three
  receipt files in temp copies, and verifying `unseen-state-read-back` against committed
  `conformance/fixtures/rocq/counter/out/counter_core` (staged and built once into
  `<build>/cargo-target`; Rocq accepts, `read` refuses; zero Python, zero `rust_gen`).

## 5. Reference receipts, CI wiring, external-repo check, docs, and verification

- [x] 5.1 Generate and commit standalone `conformance/fixtures/rocq/counter/out/counter_core/`
  and seal the reference 3-receipt chain (`rocq.receipt.md`, `core.receipt.md`, and
  `cluster.receipt.md`) on `conformance/fixtures/rocq/counter/` (no legacy `gen` crate; covers
  both `FullIsFull` `covered` and `HeardOfFull` `not covered`; verify `RocqGate::self_test` still
  passes with receipt stripping). Validate `examples/paxos/paxos_single`
  (`mkConstants 3 1 1 false`, all 14/14 `Cases_*` and `Cover_*` including `StartPolling`, plus
  covering and states) end-to-end in temporary copies without modifying
  `examples/paxos/paxos_single/out/`, and validate covering lemmas on `paxos_multi` and `vsr`
  (`still computed`).
- [x] 5.2 Run an end-to-end external-repo smoke test using only installed/built `rust_gen` and
  `ultrastate_receipts` binaries with `--root`, `--library`, and `--manifest=standalone`
  (`--sweep-path`) in a temp directory outside the workspace (zero Python or shell scripts copied).
- [x] 5.3 Update thin wrapper `scripts/rocq-gate.sh` (and `scripts/tests/rocq_gate_tests.py`),
  `.github/workflows/rocq-proofs.yml` (`paths:` adding `rocq/cluster/**`,
  `conformance/fixtures/cluster/**`, `conformance/refused/cluster.txt`, and handling
  `*/rocq/cluster.receipt.md` in `inputs.everything` and artifacts),
  `docs/ultrastate_receipts.md`, `rocq/README.md`, and `ARCHITECTURE_TRANSITION_ROCQ.md` (keeping
  `C7`/`C8`/`C12` status accurate until Phase 3/node work finishes).
- [x] 5.4 Run `python3 scripts/license-headers.py --check`, `make format`, `make fix`,
  `make check-receipts`, `cargo test -p ultrastate_rust`, `cargo test -p ultrastate_receipts`,
  `python3 -m unittest discover -s scripts/tests -p 'rocq_gate_tests.py' -v`, and real
  `gate --self-test`, `gate --core --self-test`, `gate --covering --self-test`,
  `gate --states --self-test`, and `gate --cluster --self-test`.
- [x] 5.5 Update `.cargo/mutants.toml` for the new pure-Rust decision-heavy modules in
  `cluster_receipt`, `cluster_gate`, and `ultrastate_rust` (sharding, covering, `Text.v`,
  `states_read`), run targeted `scripts/mutants.sh` checks, and kill survivors or document verified
  equivalents.
