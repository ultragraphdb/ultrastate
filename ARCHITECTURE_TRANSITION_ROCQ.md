# Transition to the Rocq-Centered Architecture

This note tracks UltraState's migration to the target reference architecture in
[`ARCHITECTURE.md`](ARCHITECTURE.md). It records the architectural decision, measures `main`
at commit `b5141df` (after archiving
[`2026-12-31-complete-rocq-exec-and-hand-gate`](openspec/changes/archive/2026-12-31-complete-rocq-exec-and-hand-gate/proposal.md)
in PR #3 at `230e4fb` and
[`2026-12-31-add-ultrastate-rust-core-gen`](openspec/changes/archive/2026-12-31-add-ultrastate-rust-core-gen/proposal.md)
at `7850668`, merged upstream in PR #4 at `e028713`)
against criteria `C1`–`C12`, inventories active temporary bridges, and sets out the remaining
phases and retirement criteria.

## Architectural Decision: Converging on Rocq

UltraState compares two ways to support both distributed protocols and sequential algorithms in one
toolkit:

- **Option A (chosen):** Dual authoring front ends (TLA+ and native Rocq) converge on Rocq as the
  common formal IR and proof gate, feeding one Rust backend (`rust_gen`) and shared verification
  tooling (`ultrastate_sweep`, `ultrastate_sim`, `ultrastate_receipts`).
- **Option B (rejected):** Two permanent parallel tracks—TLA+ → Rust and Rocq → Rust—sharing only
  downstream exploration and testing.

Option A wins for four reasons:

1. **Cross-layer proofs.** Systems such as UltraGraphDB and Longshore combine consensus protocols
   with local storage tables, WAL recovery, and state machines. One Rocq universe lets theorems
   span both layers under one kernel; separate TLA+/TLAPS and Rocq tracks cannot import each
   other's theorems.
2. **One Rust backend.** Features needed by Longshore and UltraGraphDB (64-bit unsigned storage,
   in-place steps, sets >64 members, decision functions, covering impls, restart harnesses, and
   standalone crates) live in `rust_gen` instead of diverging across two generators and two
   check-crate formats.
3. **Front-end fit.** TLA+ and `tla-rs` handle relational `Next`, refinement mappings, liveness,
   and short traces. Native Rocq (`source rocq`) expresses algorithms, algebraic types, and pure
   decision functions directly without sentinel values or artificial state machines.
4. **Smaller TCB.** Rocq replaces TLAPS's multi-prover stack with one kernel and
   `Print Assumptions`, and turns specification-side read-set isolation (`UltraStep`), covering
   soundness (`UltraCluster`), and restart preservation into kernel-checked proofs instead of
   trusted TLA+ analyzers (`ultrastate_tla`), leaving only the small Rust-side AST checker
   (`ultrastate_reads`) and audited check harnesses in the core-gate TCB.

**Trade-offs accepted (where Option B is stronger):** Option B avoids three real costs that
Option A takes on: (1) no `rocq_gen` R1–R24 translation-rule ceiling on complex TLA+ constructs;
(2) direct `TLA+ ↔ Rust` checking without a bounded `TLA+ ↔ Rocq` `--cases` seam; and (3) zero
rewrite cost for the three full TLAPS safety proofs (`paxos_single`, `paxos_multi`, and `vsr`) that
already exist today. Option A accepts these costs to gain cross-layer Rocq proofs, one Rust
backend, and kernel-checked spec-side isolation, covering, and restart theorems.

### Known Risks and Mitigations

| Risk | Mitigation |
|---|---|
| `rocq_gen` becomes a bottleneck on production-scale TLA+ (epochs, checkpoints, dynamic membership) | Keep `ultrastate_codegen` (`gen`) active until `rust_gen` matches `paxos_single`, `paxos_multi`, and `vsr`; route all new Rust codegen features to `rust_gen` alone |
| Bounded `TLA+ ↔ Rocq` seam (`--cases`: ~40,000 `Step` pairs, ~2,000 states per config) vs. exhaustive `TLA+ ↔ Rust` comparison | Treat `Spec.v` as authoritative once stabilized, or emit a thin `α`/`tla-rs` check harness over `rust_gen`'s output without keeping a second Rust generator |
| Slower early iteration and no liveness/atomics in Rocq | Use `tla-rs` for early design and liveness, translation-only `proof.txt` (no `invariant`) for fast `Spec.v`/`Exec.v` checks, `ultrastate_sim` for I/O faults, and `loom` for atomics |

**Decision-review triggers:** revisit Option A's retirement timeline (rather than blocking new
components on legacy rewrites) if (a) rewriting full `paxos_multi` or production `vsr` safety
proofs in Rocq stalls past Phase 3, in which case `Spec.v` becomes authoritative for new protocols
while TLAPS stays scoped to legacy proofs, or (b) production VSR constructs persistently exceed
R1–R24 and require maintaining a second TLA+-to-Rust backend for shipped crates.

## Current Implementation Measured Against Target (`b5141df` / PR #4 `e028713`)

### Compliance Scorecard (`C1`–`C12`)

| ID | Status | Current Implementation / Evidence on `main` | Remaining Gap |
|---|---|---|---|
| C1 | Done | `ultrastate_rocq` (`rocq_gen`) translates TLA+ to `Spec.v`; `source rocq` + `Witness.v` + hand-written `Exec.v` (`--only executable`, PR #3) proved on fixture `lease` by `ultrastate_receipts` | None |
| C2 | Partial | Cluster (`paxos_single`, `paxos_multi`, `vsr`, `counter`) and single machine (`timers`, `lease`) supported | Pure decision-function specification shape not yet designed or generated |
| C3 | Done | `Exec.v` proves `init_ok`, `next_sound`, `next_complete`, `<Property>_ok`, `Assumptions_ok`, `Next_same`, `<Property>_same`, `<Property>_explored`, `StateXOK` (tied by `reflexivity` to `TypeOK` conjuncts when `invariant` is present), and optional `stillX`/`stillX_ok` (PR #3) | None |
| C4 | Done | Rules R1–R24 (`Tables.v`, `Sequences.v`, partial-path `EXCEPT`); translation-only `proof.txt` (reading `TypeOK` directly without `invariant`); `--cases` verified on [`paxos_single`](examples/paxos/paxos_single/rocq/rocq.receipt.md) (117,046 cases + 8 lemmas), [`paxos_multi`](examples/paxos/paxos_multi/rocq/rocq.receipt.md) (118,288 cases), [`vsr`](examples/vsr/rocq/rocq.receipt.md) (78,783 cases) | Production VSR extensions (epochs, checkpoints, membership changes) will stress rules further |
| C5 | Done | Capped parallel Rocq gate in `ultrastate_receipts` + `scripts/rocq-gate.sh`, `Print Assumptions`, claim skipping, `--root`/`--library`, `--only executable`, `--core`, self-tests over `lease`/`counter`/`timers` and 25 planted errors in [`conformance/refused/rocq.txt`](conformance/refused/rocq.txt) plus 11 planted core errors in [`conformance/refused/rust.txt`](conformance/refused/rust.txt) | Extend gate modes to `--covering`, `--states`, `--cluster`, and `--program` |
| C6 | Partial | `crates/ultrastate_rust` (`rust_gen`, PR #4) reads Rocq-printed `Spec.v` + `core.txt` (`--check`, `--files`, `--lemmas-only`, `--manifest=standalone`, `--root`/`--library`) and emits `#![no_std]`, `#![forbid(unsafe_code)]`, zero-dependency Rust cores (`Int <= i32` with `i64` intermediates, `Set <= 64` offset-shifted, `[Set; n]`, bounded `list` with canonical `FILL`, `is_table`/`tabulate`/`look`, all 31 named Rocq functions, single-crate `src/bin/check.rs`); standalone [`lease_core`](conformance/fixtures/rocq/lease/out/lease_core/) committed (`Int = i8`, `Option<Grant>`); validated on `timers`, `counter`, `examples/paxos/paxos_single`, and synthetic feature specs | Unsigned/64-bit sizing, sets >64 members, in-place `&mut` steps, `Option`/pair results, `<name>_node` generation, `StartPolling` follow-ups (extensional `Cover`/`Step_reads` for `Set`-typed event args and compacting/splitting 96k-case `Cases_<Arm>.v` under 4,096 MB RAM), migrating `paxos_single`/`paxos_multi`/`vsr` off `gen`, and finishing deferred `ultrastate_rust` mutation testing (Task 5.4: Batch A `core_list` + `shape` completed; Batches B/C + full run pending) |
| C7 | Partial | `CoreGate` (`ultrastate_receipts gate --core` + `scripts/rocq-gate.sh --core`) audits `Cargo.toml` and crate root (forbidding non-optional/dev/build/`[target.*]` deps, `build.rs`, `proc-macro`, non-standard paths; allowing only optional `[features] explore` / `ultrastate_sweep`), builds `src/lib.rs` and `src/bin/check.rs` in two `rustc` steps (`-O -C overflow-checks=on`), verifies `ultrastate_reads` strictly on library modules (requiring `#![forbid(unsafe_code)]`), runs `<build>/check` to emit `Lib.v`/`Init.v`/`Cases_<Arm>.v` (`cover1`/`cover2`), compiles gate-owned `UltraStep` probes (enforcing generated statements under `rocq/core/hand/` overrides and checking `Print Assumptions`), seals `core.receipt.md`, and passes `gate --core --self-test` over `lease` and 11 planted errors in [`conformance/refused/rust.txt`](conformance/refused/rust.txt); end-to-end validated on `lease` (`88,590` cases, `18` lemmas — [`core.receipt.md`](conformance/fixtures/rocq/lease/rocq/core.receipt.md) committed), `timers` (`1,342` cases, `21` lemmas), `counter` (`1,044` cases, `18` lemmas), and `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`: `Assumptions`, `Names`, `Step_closed`, `Step_index`, `Domain_read`, `Init`, `Lib`, all 14 `Step_reads_*`, and 13/14 `Cases_*`/`Cover_*` proved; `StartPolling` follow-ups tracked below) | Phase 3 structural `syn` `same-but-constants`, Rocq symbolic `Step_bounds` (`lia` no-overflow), and `src/bin/check.rs` AST audit; `ultrastate_rust` `StartPolling` follow-ups (`Set`-typed event arg extensionality + splitting/compacting large `Cases_<Arm>.v`) |
| C8 | Partial / Staged | `ultrastate_sweep` implements full BFS, rank-ordered covering search, symmetry, certificates, and `*.covering.md`; [`rocq/cluster`](rocq/cluster) staged | Wire Rocq-proved `Next_covers`/`Still`/`<Property>_covered`, `Text.v`/`Start.v`/`States_<k>.v`, and `--covering`/`--states`/`--cluster` gates |
| C9 | Not Started | Restart preservation argued in prose in [`docs/PROOF_TRANSFER.md`](docs/PROOF_TRANSFER.md); contract designed in [`rocq/README.md`](rocq/README.md) | Generate `<name>_node`, emit `Restart_stored`/`Number_kept`/`Number_set`/`Restart_agrees`, and implement `--program` gate |
| C10 | Partial (Library Done; Node Integration Pending) | `ultrastate_sim` holds seeded chooser, RNG, digest, simulated disk (plus Gap 9 extensions), `PacketLink`, 11 shared `Fault` constants, `Sockets` + `PacketMarks` + 6 two-phase hooks ([`2026-12-30-relocate-network-simulator`](openspec/changes/archive/2026-12-30-relocate-network-simulator/proposal.md), merged in `b01470e`), and `Clock`, `Machine`, `Cluster`, `ScriptedPeer`, and opt-in `IoQueue` ([`2026-12-30-add-cluster-sim-and-io-queue`](openspec/changes/archive/2026-12-30-add-cluster-sim-and-io-queue/proposal.md)) | Bind generated `<name>_node` to `IoQueue` and `Cluster` and seal dynamic bounds in `program.receipt.md` (Phase 2 Step 4 / Phase 4 Step 3) |
| C11 | Not Started | Fixture `timers` covers a single machine in `Spec.v`, without a caller contract or side-by-side runner | Define single-machine caller contract and side-by-side core/caller exploration harness |
| C12 | Partial | `rocq.receipt.md` and `core.receipt.md` implemented (`check`, `stale --targets rocq\|cores` with `PROVE_ROCQ`, offline SHA-256 chain, `build.rs` absence check, sibling `rocq.receipt.md` currency, plus optional `executable` claim from PR #3); legacy `*.receipt.md`, `*.covering.md`, `proof.receipt.md` still active | Implement `cluster.receipt.md` and `program.receipt.md`; retire legacy generator (`ultrastate_codegen`), `ultrastate_tla` read/eligibility analyzers, and TLAPS (`ultrastate_reads` stays permanently in `CoreGate`) |

### Active Temporary Bridges and Workarounds on `main`

These components remain in production only until Phases 2–5 replace them:

- **`crates/ultrastate_codegen` (`gen`):** active TLA+-to-Rust bridge generating `paxos_single`,
  `paxos_multi`, and `vsr` crates and `_check` crates. Frozen for new backend features; receives
  maintenance only.
- **TLAPS proofs and `scripts/proof-gate.py` (`proof.receipt.md`):** active unbounded safety proofs
  for `paxos_single`, `paxos_multi`, and `vsr` until full Rocq proofs replace them.
- **`ultrastate_tla` static read and covering-eligibility analyzers:** trusted TLA+ static checks
  used by `gen` crates; replaced by kernel-checked `UltraStep` (`Step_reads_<Arm>`) and
  `UltraCluster` (`Next_covers`, `Still`, `<Property>_covered`) lemmas. (`ultrastate_tla`'s TLA+
  parser and AST stay permanently for `rocq_gen`, and `crates/ultrastate_reads` is retained
  permanently as `CoreGate`'s small Rust-side read-set and purity checker on `src/lib.rs`.)
- **Legacy refusal lists and receipt scripts:** `conformance/refused/{checks,covering,gate,proofs}.txt`,
  `conformance/receipts.tsv`, and `scripts/check-generated.py` remain active for `gen` crates and
  TLAPS proofs until Phase 5 retires them.
- **Prose restart proof in [`docs/PROOF_TRANSFER.md`](docs/PROOF_TRANSFER.md):** replaced by
  `--program` (`Restart_stored`, `Number_kept`, `Number_set`, `Restart_agrees`) and exhaustive
  single-node crash exploration in `ultrastate_sim`.

## Phased Transition Plan

**Execution order & dependencies:** Phase 1 and Phase 4 Simulator Core (Steps 1–2) are complete.
Next is Phase 2 Steps 3–4 (attaching Phase 4 Step 3 node integration once `<name>_node` lands),
followed by Phase 3 (structural `same-but-constants`, `Step_bounds`, `src/bin/check.rs` AST audit,
backend widening, and pure decision functions). Phase 5 depends on both Phase 2 Step 4 and Phase 3.

### Phase 1 — Rocq Front End & Proof Gate (Completed)

Archived in [`2026-12-30-add-rocq-proof-gate`](openspec/changes/archive/2026-12-30-add-rocq-proof-gate/proposal.md)
at commit `10ad8ab`:

- `ultrastate_rocq` (`rocq_gen`) with rules R1–R24, `Tables.v`, `Sequences.v`, partial-path
  `EXCEPT`, symbolic `Spec.v`/`Exec.v`, tactic generation, small-model invariant trial, `--cases`,
  and optional `invariant` for comparison-only `proof.txt`.
- `ultrastate_receipts` Rocq proof gate, `rocq.receipt.md`, `scripts/rocq-gate.sh`, CI workflow,
  `--root`/`--library`, and self-test with 21 planted errors in `conformance/refused/rocq.txt`.
- Shared library [`rocq/lib`](rocq/lib), fixtures `lease`, `counter`, and `timers`,
  comparisons for `paxos_single`, `paxos_multi`, and `vsr`, and 8 representative Synod lemmas.

### Phase 2 — Rocq-to-Rust Core, Cluster & Program Gates

Matches the design already documented in [`rocq/README.md`](rocq/README.md) and the staged
libraries [`rocq/step`](rocq/step) and [`rocq/cluster`](rocq/cluster):

1. **Step 1 (Completed — PR #3,
   [`2026-12-31-complete-rocq-exec-and-hand-gate`](openspec/changes/archive/2026-12-31-complete-rocq-exec-and-hand-gate/proposal.md),
   merged at `230e4fb`):** extended `Exec.v` with `Next_same`, `<Property>_same`,
   `<Property>_explored`, `StateXOK` (tied by `reflexivity` to `TypeOK` conjuncts when `invariant`
   is present), and optional `stillX`/`stillX_ok`; added the isolated `--only executable` gate for
   hand-written `Exec.v`, `conformance/fixtures/rocq/lease/rocq/Exec.v`, and 4 `hand-*` planted
   errors in `conformance/refused/rocq.txt` (25 total).
2. **Step 2 (Completed — PR #4,
   [`2026-12-31-add-ultrastate-rust-core-gen`](openspec/changes/archive/2026-12-31-add-ultrastate-rust-core-gen/proposal.md),
   archived at `7850668`, merged upstream at `e028713`):** implemented `crates/ultrastate_rust`
   (`rust_gen`) reading Rocq-printed `Spec.v` + `core.txt`, single-crate `src/bin/check.rs`,
   library-only `ultrastate_reads` verification, `--files` `UltraStep` lemma emitter (`Names.v`,
   `Step_reads_<Arm>.v`, `Step_closed.v`, `Domain_read.v`, `Step_index.v`, `Cover_<Arm>.v`,
   preserving `rocq/core/hand/*.v`), standalone `conformance/fixtures/rocq/lease/out/lease_core`,
   validation across `timers`, `counter`, `examples/paxos/paxos_single`, and synthetic feature
   specs, and CI-safe `has_rocq` guards. Deferred follow-up: complete remaining mutation testing
   batches B/C and the full 582-mutant run (`scripts/mutants.sh --full --crate ultrastate_rust`,
   Task 5.4; Batch A `core_list` + `shape` completed).
3. **Step 3 (Completed — [`add-rocq-core-gate-and-receipt`](openspec/changes/archive/2027-01-02-add-rocq-core-gate-and-receipt/proposal.md)):**
   implemented the `--core` gate in `ultrastate_receipts` and `scripts/rocq-gate.sh`, manifest audit,
   gate-owned `UltraStep` probes, `core.receipt.md` (`check`, `stale --targets cores`), 11 planted
   errors in `conformance/refused/rust.txt`, and `conformance/fixtures/rocq/lease/rocq/core.receipt.md`
   (`88,590` cases, `18` lemmas).
4. **Step 4 (Next):** add `UltraCluster` lemma generation, `Text.v`/`Start.v`/`States_<k>.v`,
   `<name>_node` and restart lemmas, `--covering`, `--states`, `--cluster`, and `--program` gates,
   `cluster.receipt.md`, `program.receipt.md`, `conformance/refused/cluster.txt`, and a dedicated
   `conformance/refused/program.txt` (keeping `conformance/refused/rust.txt` strictly 1:1 with
   `conformance/fixtures/core/`).
5. **Cleanup (Pending before Phase 3 widening / Phase 5 retirement):** complete deferred
   `ultrastate_rust` mutation testing (Batches B/C and full 582-mutant run via
   `scripts/mutants.sh --full --crate ultrastate_rust`, Task 5.4), complete the remaining
   `ultrastate_receipts` mutation sweep over the new `core_receipt`/`core_gate` globs
   (`scripts/mutants.sh --crate ultrastate_receipts`, Task 4.5 — 3 missed `core_gate/mod.rs`
   mutants killed; full sweep deferred), and close the two `ultrastate_rust` follow-up gaps
   surfaced by `examples/paxos/paxos_single`'s `StartPolling` arm (extensional `Cover`/`Step_reads`
   support for `Set`-typed `Z -> bool` event arguments, and compacting or splitting multi-chunk
   `Cases_<Arm>.v` files such as `StartPolling`'s 96,000 inline cases / ~50 MB to stay under the
   default 4,096 MB Rocq memory cap).

### Phase 3 — Tables, Pure Functions & Single-Machine Contracts

Addresses Longshore follow-ups 1 and 2 in
[`openspec/notes/2026-12-28-longshore-needs.md`](openspec/notes/2026-12-28-longshore-needs.md):

1. Upgrade `same-but-constants` to a `CoreGate` structural `syn` AST isomorphism check sealed in
   `core.receipt.md`, paired with Rocq symbolic `Step_bounds` (`lia` no-overflow proofs at shipped
   `Int` widths), boundary-value spot checks, and a `syn` AST audit of `src/bin/check.rs`.
2. Widen `rust_gen` (and `ultrastate_reads` for `&mut Node` in-place steps and pure decision
   functions) beyond its Stage 2 subset with unsigned/64-bit sizing, in-place `&mut` steps,
   multiplication, `min`/`max`, wrap-around power-of-two arithmetic, bit sets past 64 members, and
   `option`/pair result types.
3. Add pure decision-function specifications (direct functional theorems, no fabricated state
   machine).
4. Define the single-machine caller contract and side-by-side core/caller exploration harness.

### Phase 4 — Unified Multi-Machine Simulator

Addresses Longshore follow-up 3 and
[`openspec/notes/2026-12-17-simulated-disk-and-network.md`](openspec/notes/2026-12-17-simulated-disk-and-network.md). Phase 4 is
split into three decoupled pieces so simulator relocation advances without waiting on `rust_gen`,
and Longshore deduplication advances without waiting on greenfield multi-machine APIs:

1. **Relocate network simulator (completed and archived in
   [`2026-12-30-relocate-network-simulator`](openspec/changes/archive/2026-12-30-relocate-network-simulator/proposal.md),
   merged on `main` at `b01470e` via PR #1):**
   kept everything inside `crates/ultrastate_sim` (zero dependencies, `#![deny(unsafe_code)]`,
   `publish = false`, `rust-version = "1.89"`), moving `PacketLink`, 11 shared `Fault` constants,
   and plain-call `Sockets` (with `PacketMarks`, routes, `cut_reset`, TCP-safe `cut_silent`, and
   two-phase hooks for external zero-copy engines), plus the four `Disk` extensions (byte-granular
   short writes, mid-file short reads, `OpenFlags::direct` alignment enforcement, and
   `Disk::datasync` refusing directories). Verified with 291 unit + 4 sealed tests (default and
   Rust `1.89`), 1,172/1,172 mutants passing (`1,106 caught, 66 unviable`), and full Longshore
   scratch parity across all 19 `longshore_sim` targets. Unblocks Longshore's
   `move-network-simulator-to-ultrastate`.
2. **Multi-machine cluster sim and opt-in `IoQueue` (completed and archived in
   [`2026-12-30-add-cluster-sim-and-io-queue`](openspec/changes/archive/2026-12-30-add-cluster-sim-and-io-queue/proposal.md)):**
   added global-vs-local `Clock`, `Machine`, `Cluster` (over shared `Sockets`, with
   `digest_timed`/`digest_untimed` modes, peer-range asymmetric `cut_silent`/`cut_reset`, and Rule 6
   duplicate-process tracking), protocol-agnostic `ScriptedPeer`, and opt-in fixed-capacity
   `IoQueue` (with compacted payload arena, escaping in-flight network sends, full crash settlement
   for all disk mutations and syncs, and canonical slot-index-free `Digest`, plus
   `digest_with_op_ids`), alongside an end-to-end Rules 1–6 and 3-node quorum linearizability
   harness in `crates/ultrastate_sweep/tests/sim_harness` (`3,340` added / `29` deleted
   `ultrastate_sim/src` LOC, `2,862` added `ultrastate_sim/tests` LOC, and `sim_harness` tests).
   Verified with 361 unit + 7 sealed tests in `ultrastate_sim` (default and Rust `1.89`),
   4 `sim_harness` tests in `ultrastate_sweep`, zero external dependencies, and 560/560 diff mutants
   passing (`498 caught, 62 unviable`; 3 new equivalent exclusions verified via `comm`).
3. **Generated node integration (attached during Phase 2):** once `rust_gen` emits `<name>_node`,
   bind its static-dispatch I/O trait to `IoQueue` and `Cluster`, exhaustively explore one machine
   with arbitrary disk/network faults against the six durable-storage rules, run seeded cluster
   simulations with linearizability testing, and seal dynamic bounds in `program.receipt.md`.

### Phase 5 — Full Consensus Migration & Legacy Bridge Retirement

1. Complete full unbounded Rocq proofs for `paxos_single`, `paxos_multi`, and `vsr`—the largest
   single effort and risk milestone in this roadmap (only 8 Synod lemmas exist in Rocq today;
   `paxos_multi` and `vsr` are comparison-only). Track as three staged milestones, applying the
   decision-review trigger above if proof automation stalls:
   - Milestone 5a: `paxos_single` (all remaining lemmas and `Safety.v`).
   - Milestone 5b: `paxos_multi`.
   - Milestone 5c: `vsr` (including production VSR extensions described in
     [`openspec/notes/2026-12-16-production-vsr-recovery.md`](openspec/notes/2026-12-16-production-vsr-recovery.md)).
2. Regenerate all example crates via `rust_gen` (once Phase 2 Step 4 and Phase 3 land) with current
   `rocq`, `core`, `cluster`, and `program` receipts.
3. Remove `crates/ultrastate_codegen`, `ultrastate_tla`'s legacy read/eligibility analyzers
   (keeping its TLA+ parser/AST for `rocq_gen`), TLAPS proof modules, `scripts/proof-gate.py`,
   `conformance/refused/{checks,covering,gate,proofs}.txt`, `conformance/receipts.tsv`, and
   `scripts/check-generated.py` (keeping `crates/ultrastate_reads` permanently for `CoreGate`'s
   Rust-side read-set and purity check).

## Retirement Exit Criteria

Delete `ultrastate_codegen` (`gen`), `ultrastate_tla`'s legacy read/eligibility analyzers, TLAPS
proof modules, `scripts/proof-gate.py`, `conformance/refused/{checks,covering,gate,proofs}.txt`,
`conformance/receipts.tsv`, and `scripts/check-generated.py` only when all six hold:

1. `paxos_single`, `paxos_multi`, and `vsr` carry current `rocq.receipt.md` proving their safety
   theorems in Rocq (not comparison-only).
2. All three examples generate `<name>_core` and `<name>_node` through `rust_gen` and carry
   current `core.receipt.md`, `cluster.receipt.md`, and `program.receipt.md`.
3. `scripts/rocq-gate.sh --self-test` passes planted-error suites across `rocq.txt`, `rust.txt`,
   `cluster.txt`, and `program.txt`.
4. Deferred `ultrastate_rust` mutation testing (Phase 2 Cleanup) is completed with no unexplained
   survivors.
5. `make check-receipts`, `make fix`, `make build`, and `make test` pass with zero references to
   `gen`, `ultrastate_tla`'s legacy read/eligibility analyzers, `proof-gate.py`,
   `check-generated.py`, `receipts.tsv`, or `conformance/refused/{checks,covering,gate,proofs}.txt`.
6. No active external repository (such as Longshore or UltraGraphDB) still pins `gen` or TLAPS
   for a shipped crate.
