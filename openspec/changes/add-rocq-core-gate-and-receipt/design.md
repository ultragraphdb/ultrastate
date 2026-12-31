## Context

Prerequisites: `complete-rocq-exec-and-hand-gate` and `add-ultrastate-rust-core-gen` are implemented and merged.
`ultrastate_receipts` already provides `RocqGate`, `RocqTool`, `Runner`, `Caps`, `BuildFolder`, `Checkout`, and
`core_sha256`. `crates/ultrastate_rust` generates `<folder>/out/<crate>` (with its single-crate check binary) and
`<dir>/lemmas/`.

This change establishes fact **B** of `docs/PROOF_TRANSFER.md` for Rocq-generated cores without trusting `rust_gen`,
and seals it in `rocq/core.receipt.md` beside `rocq/rocq.receipt.md`.

## Goals / Non-Goals

**Goals:**

- Verify generated Rust cores independently via `Cargo.toml` manifest audit, `ultrastate_reads` (library modules
  only, excluding `src/bin/`), `src/bin/check.rs` case emission (`Lib.v`, `Init.v`, `Cases_<Arm>.v`), gate-owned Rocq
  probe statements (Rocq as oracle), and `Print Assumptions` under `Caps`.
- Decouple `CoreGate` from `rust_gen` via `--files DIR` (and optional `--rustc`), without gating on `rust_gen --check`.
- Seal all core inputs in `rocq/core.receipt.md` and skip unchanged cores completely.
- Refuse to verify a core while `rocq/rocq.receipt.md` is stale or when `core.txt` declares a second `instance` line.
- Extend `ultrastate_receipts check` and `stale --targets cores`.
- Establish `conformance/refused/rust.txt` and 11 planted-error fixtures under `conformance/fixtures/core/`.
- Commit `conformance/fixtures/rocq/lease/rocq/core.receipt.md` and validate `timers`, `counter`, and
  `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`).

**Non-Goals:**

- Covering search verification, `states/`, `cluster.receipt.md`, or `conformance/refused/cluster.txt` (Stage 3).
- Restart / node crate verification (`--program`, `program.receipt.md`) (Stage 4).
- Multi-instance size comparison (`scripts/rocq_sizes.py`) (Stage 5).

## Decisions

### D1. Module layout (`AGENTS.md`)

Inside `crates/ultrastate_receipts` (files < ~400 lines, private fields on public types, static dispatch, Apache-2.0
headers, mirrored `tests/`):

- `src/types/core_receipt/` (`mod.rs`, `compare.rs`): parses, writes, seals, and compares `rocq/core.receipt.md`.
- `src/types/core_gate/` (`mod.rs`, `manifest.rs`, `plan.rs`, `probe.rs`, `reads.rs`, `self_test.rs`): runs `CoreGate`
  via `Runner`, `Caps`, and `RocqTool`, audits `Cargo.toml`, re-checks Rust reads strictly on `src/lib.rs` and its
  reachable library modules (never `src/bin/`) via `ultrastate_reads::CoreSource` (adding `ultrastate_reads` as an
  internal dependency of `ultrastate_receipts`), compiles `UltraState` + `UltraStep` + lemmas from `--files DIR` + gate
  probes, compiles/runs `src/bin/check.rs` via `--rustc` (or `rustc` on `PATH`), and executes the
  `conformance/refused/rust.txt` self-test.
- `src/types/command/command_gate.rs`: adds `--core`, `--files`, and optional `--rustc`.
- `src/types/checkout/checkout_targets.rs` and `checkout/`: adds `Targets::Cores` (`cores`) and includes
  `rocq/core.receipt.md` in `Checkout::check`.
- `scripts/rocq-gate.sh`: forwards `--core` / `--files` / `--rustc`; in default mode (`scripts/rocq-gate.sh <folder>`),
  proves the spec first, runs `rust_gen --files` into `target/rocq/<folder>/core/` when `rocq/core.txt` exists, and
  invokes `ultrastate_receipts gate --core <folder> --files <dir>`.

### D2. Pipeline ordering, preconditions, and decoupling from `rust_gen`

`CoreGate` accepts `--files DIR` (and optional `--rustc`), mirroring `gate --cases DIR` so `ultrastate_receipts` never
invokes `rust_gen` directly and standalone `--root` checkouts remain decoupled. `CoreGate` deliberately does **not**
gate on `rust_gen --check`: per `docs/PROOF_TRANSFER.md`, a lagging crate keeps its guarantee, and planted errors test
Rocq and `ultrastate_reads` against the committed crate rather than text diffs against `rust_gen`.

`CoreGate::run` executes in strict order:

1. Check `conformance/refused/rust.txt` matches the embedded list with which the gate was built.
2. Compare `rocq/core.receipt.md` with the checkout; if current, return immediately without running `rustc` or `rocq`.
3. Check `rocq/rocq.receipt.md` is current; if missing, edited, or stale, refuse to verify the core (do not run).
4. Parse `rocq/core.txt`; refuse a second `instance` line.
5. Audit `out/<crate>/Cargo.toml`: require zero `[dependencies]`, no `build` script (`build.rs` or `build = ...`), and
   the standard `src/lib.rs` library root.
6. Read lemma files from `--files DIR` (never writing compiled files or lemma artifacts into source directories).
7. Compile and run the committed crate's `src/bin/check.rs` under `Caps` to emit chunked Rocq `.v` case files (`Lib.v`
   covering all 31 library functions including negative floored `Z.div`/`Z.modulo` and zero divisors, `1,177` reference
   count; `Init.v`; and per-arm **`Cases_<Arm>.v`**, distinct from `lemmas/Cover_<Arm>.v`, with <= `4,096`-case chunks,
   concatenated `cases_<Arm>`, and per-chunk `vm_compute` check lemmas) into the build folder.
8. Run `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its reachable library modules (never
   `src/bin/`) and require every arm's read set to be contained in the gate's `Step_reads_<Arm>` statement.
9. Compile `UltraState`, `UltraStep`, `lemmas/` (substituting any `rocq/core/hand/<File>.v`), and gate-owned probe
   files under `Caps` with no leaked processes. **Rocq** (`vm_compute` + `cover1` when no unread part has >= 2 values
   such as `lease`'s `Acquire`, `cover2` when at least one unread part has >= 2 values such as `Tick`/`Release`) checks
   `Lib.v`, `Init.v`, and `Cases_<Arm>` chunked probes as the oracle.
10. Verify `Print Assumptions` for every probe is closed or rests only on `rocq-axioms.txt`.
11. Write and seal `rocq/core.receipt.md` unless any sealed file changed during the run.

### D3. Gate-owned probes (zero trust in `lemmas/` or `hand/`)

Each gate-owned probe states `Step_reads_<Arm>`, `Step_closed`, `Domain_read`, `Step_index`, `key_in`, `Cover_<Arm>`
(over `Cases_<Arm>.cases_<Arm>` using `cover1` when no unread part has >= 2 values and `cover2` otherwise), `Init.v`,
and `Lib.v` (all 31 library functions including floored-division sign quadrants and zero divisors; `1,177` reference
count) using `Proof.Spec.*` names before loading the lemma or `hand/` file that proves it. A weaker statement in
`rocq/core/hand/<File>.v`, a tampered Rust arm, a library edge mismatch, an omitted second filling (`cover2`), an
omitted `Cases_<Arm>` case, or an admitted/axiomatized proof fails Rocq's probe or `Print Assumptions` check.

### D4. `rocq/core.receipt.md` format, `check`, and `stale --targets cores`

`rocq/core.receipt.md` uses the exact `- <kind> \`<name>\`: \`<value>\`` + trailing `Content: <sha256>` format of
`ultrastate_receipts`, recording:

- case count and lemma count;
- SHA-256 of `rocq/core.txt` and `Spec.v` (or `out/Spec.v`);
- SHA-256 of every file in `rocq/lib/` and `rocq/step/`;
- core crate hash computed by `core_sha256` (covering `Cargo.toml`, `src/`, and `tests/`);
- SHA-256 of every file in `rocq/core/hand/`;
- SHA-256 of `rocq-axioms.txt` and `conformance/refused/rust.txt`;
- `rocq-version`.

`Checkout::check` compares `rocq/core.receipt.md` without invoking Rocq or Cargo, and reports it stale if any sealed
input changed or if its sibling `rocq/rocq.receipt.md` is not current. `Targets::Cores` outputs JSON matrix entries
matching the existing `stale`/`all`/`proofs`/`rocq` schema.

### D5. `conformance/refused/rust.txt` and 11 planted-error fixtures

Create `conformance/refused/rust.txt` (tab-separated, same schema as `rocq.txt`) and 11 planted-error folders under
`conformance/fixtures/core/` layered over `lease`:

1. `tampered-rust-arm`: Rust arm returns a wrong value -> **Rocq** refuses `Cases_<Arm>.v` (`vm_compute` mismatch).
2. `extra-field-read`: Rust arm reads an unread field in a rare state (passes evaluated pairs if reads were ignored) ->
   `ultrastate_reads` refused.
3. `missing-cover-case`: `Cases_<Arm>.v` drops a case -> **Rocq** refuses `Cover` probe (`cover1`/`cover2`).
4. `omitted-second-filling`: `Cases_<Arm>.v` on a non-empty-`U` arm (`Tick` or `Release` in `lease`, never `Acquire`
   whose `U = ∅`) omits the second filling (leaves a field un-reset) -> **Rocq** refuses `Cover` probe (`cover2`).
5. `admitted-lemma`: `Step_closed` in `core/hand/` ends in `Admitted` -> open.
6. `unlisted-axiom`: `Step_index` in `core/hand/` uses an unlisted axiom -> open.
7. `weaker-hand-lemma`: `core/hand/Step_reads_<Arm>.v` proves a weaker statement -> probe refused.
8. `second-instance`: `core.txt` declares a second `instance` line -> cannot run.
9. `violated-assumptions`: `instance` sizes violate `Assumptions : Prop` -> **Rocq** refuses (proof goal fails, not
   `vm_compute` returning `false`).
10. `library-edge-mismatch`: helper returns wrong value on `a / 0`, `a mod 0`, or negative floored `Z.div`/`Z.modulo` ->
    **Rocq** refuses `Lib.v` (`vm_compute` mismatch).
11. `tampered-manifest`: `Cargo.toml` adds a dependency, a `build.rs` / `build = ...`, or an alternate `[lib] path` ->
    manifest audit cannot run / refused.

`--self-test` verifies `lease` passes and all 11 cases match `conformance/refused/rust.txt` 1:1 (list, folders, and
gate table).

### D6. Reference validation targets

Commit `conformance/fixtures/rocq/lease/rocq/core.receipt.md` (expected `88,858` cases and `18` lemmas per
`rocq/README.md`) and validate `scripts/rocq-gate.sh --core` end-to-end on `timers`, `counter`, and
`examples/paxos/paxos_single` (`mkConstants 3 1 1 false`).

## What is shown, and how

| Statement | How |
|---|---|
| `Cargo.toml` has zero `[dependencies]`, no build script, and standard `src/lib.rs` root | Checked directly by `CoreGate`'s manifest audit (and planted `tampered-manifest` test) |
| `Step` is closed, preserves domains, indexes safely, and reads only `Step_reads_<Arm>` | Proved in Rocq (`UltraStep`) via gate-owned probes checked against `rocq-axioms.txt` |
| Every arm of committed Rust `step` reads only fields in `Step_reads_<Arm>` | Re-checked on `src/lib.rs` and its reachable library modules (excluding `src/bin/`) by `ultrastate_reads::CoreSource` |
| Generated library helpers agree with Rocq on regular and edge cases (`1,177` reference count) | `src/bin/check.rs` writes `Lib.v` (including all 4 floored-div sign quadrants and zero divisors); **Rocq** verifies every case via `vm_compute` |
| Committed Rust `step` agrees with `Step` on every `InitNode` and arm case (`cover1` when no unread part has >= 2 values, `cover2` otherwise) | `src/bin/check.rs` writes `Init.v` and chunked `Cases_<Arm>.v`; **Rocq** verifies them via `vm_compute` + `cover1`/`cover2` |
| Planted core errors cannot slip past the gate | Verified by `--self-test` against all 11 cases in `conformance/refused/rust.txt` |
| Unchanged cores skip re-verification safely | Sealed by `rocq/core.receipt.md` covering all inputs (including `src/bin/check.rs` via `core_sha256`), `rocq/step`, `core/hand`, and `rust.txt` |
| `rustc`, `ultrastate_reads`, Rocq kernel, and `src/bin/check.rs` codegen | Trusted (matches `docs/PROOF_TRANSFER.md`; `rust_gen` itself is NOT trusted) |

## Critical review

Evaluated against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Candid assessment / weakness surfaced | Resolution or accepted trade-off |
|---|---|---|
| Precision (zero trust in `hand/` or `lemmas/`) | Checking only that `rocq` exits 0 on `lemmas/` would accept weakened statements or `Admitted` proofs | Gate writes its own probe files with fully qualified `Proof.Spec.*` statements and checks `Print Assumptions` |
| Accuracy (oracle & planted-error attribution) | Describing `src/bin/check.rs` as failing on mismatches misattributes Rocq's role as oracle | `tampered-rust-arm`, `library-edge-mismatch`, and `omitted-second-filling` are explicitly verified as rejected by **Rocq** (`vm_compute` / `cover2`) |
| Depth (two-filling, rare-state reads, & `Cargo.toml`) | Single-filling tests miss forgotten resets; pair evaluation misses rare extra reads; `Cargo.toml` could add a dep or `build.rs` or swap `[lib] path` | `omitted-second-filling`, `extra-field-read`, and `tampered-manifest` are all explicit planted errors in `conformance/refused/rust.txt` |
| Completeness (sealed receipt inputs) | Omitting `rocq/step`, `rocq/core/hand/`, `src/bin/check.rs`, or `conformance/refused/rust.txt` would let stale receipts pass after a library or gate change | Every one of those paths is hashed into `rocq/core.receipt.md` (`core_sha256` covers `src/bin/check.rs`) and checked by `Checkout::check` |
| Logic (`--files DIR` decoupling & stale `rocq.receipt.md`) | Having `CoreGate` invoke `rust_gen` directly breaks standalone `--root` use; gating on `rust_gen --check` contradicts `PROOF_TRANSFER.md` ("a lagging crate keeps its guarantee") | `scripts/rocq-gate.sh` calls `rust_gen --files` and passes `--files DIR` to `gate --core`; `CoreGate` never runs `rust_gen --check` and refuses stale `rocq.receipt.md` |
| Fairness (`rust_gen` outside TCB) | A bug in `rust_gen` must not silently yield a green receipt | Gate proves all `UltraStep` lemmas and checks cases independently in Rocq; only `src/bin/check.rs` and `ultrastate_reads` remain trusted |
| Intellectual humility (dependency addition) | `ultrastate_receipts` currently depends only on `sha2`; adding `ultrastate_reads` pulls in `syn` (`proc-macro2`, `quote`, `unicode-ident`) | Accepted trade-off to avoid duplicating Rust AST read analysis inside `ultrastate_receipts`; zero `tla-tools-*`, pure Rust only |

## Risks / Trade-offs

- **Transitive `syn` dependency in `ultrastate_receipts`:** `ultrastate_receipts` currently depends only on `sha2`;
  adding `ultrastate_reads` pulls `syn`, `proc-macro2`, `quote`, and `unicode-ident` into `ultrastate_receipts`'s build
  and `cargo install` graph (still zero `tla-tools-*`, pure Rust). Accepted to avoid duplicating AST read analysis.
- **Check-binary compile and `vm_compute` time on `paxos_single`:** compiling `src/bin/check.rs` and checking chunked
  `Cases_<Arm>.v` files takes time. → Skip completely when `rocq/core.receipt.md` is current; validate at
  `mkConstants 3 1 1 false` and run under `Caps` with configurable `--jobs`, `--memory-mb`, and `--seconds`.
- **Exact `lease` counts:** if `rust_gen` emits slightly different case packing than `rocq/README.md`'s historical
  `88,858` / `18`, record the exact measured counts in `core.receipt.md` and update `rocq/README.md` if needed.
