## Why

`rust_gen` (`add-ultrastate-rust-core-gen`) proves nothing on its own: an error in `rust_gen`, an edit in the emitted
crate, or an admitted lemma in `rocq/core/hand/` would silently break the link between the proved Rocq specification
(`Spec.v`) and the Rust core (`out/<crate>`).

To complete Stage 2 of `ARCHITECTURE.md` and `rocq/README.md`, `ultrastate_receipts` and `scripts/rocq-gate.sh` need a
`--core` gate that checks `UltraStep` lemmas and exhaustive cases through gate-owned probe statements (without
trusting generated core logic or lemma scripts), seals the outcome in `rocq/core.receipt.md`, pins planted core errors in
`conformance/refused/rust.txt`, and exposes `stale --targets cores` so unchanged cores never re-run Rocq.

## What Changes

- **`CoreGate` (`ultrastate_receipts gate --core <folder> --files <dir> [--rustc PATH]` and `gate --core --self-test`):**
  - Skips with zero Rocq or compiler invocations when `rocq/core.receipt.md` is current.
  - Refuses to run while `rocq/rocq.receipt.md` is not current. `command_gate.rs` accepts either
    `gate --core --self-test` or `gate --core <folder> --files <dir> [--rustc PATH]` (requiring `--files` unless
    `--self-test`, accepting one folder when `--files` is given, and refusing `--only` and `--cases`).
  - Updates `scripts/rocq-gate.sh` to build `-p ultrastate_rust`, support `ULTRASTATE_RUST_GEN`, query
    `stale --targets rocq` first and then `stale --targets cores` in no-args mode (proving specs first and
    deduplicating folders appearing in both, since proving a spec with `rocq/core.txt` already runs `--core`), run
    both `gate --self-test` and `gate --core --self-test` under `--self-test`, and under `--core <folder>` (or after
    proving a spec with `rocq/core.txt`) run `rust_gen --files` into `target/rocq/<folder>/core/` before invoking
    `ultrastate_receipts gate --core <folder> --files <dir>` (mirroring `gate --cases DIR` so `ultrastate_receipts`
    never invokes `rust_gen` directly and standalone `--root` checkouts stay decoupled). Does **not** gate on
    `rust_gen --check` (lagging crates keep their guarantee per `docs/PROOF_TRANSFER.md`).
  - Rejects any `core.txt` containing a second `instance` line.
  - Audits `out/<crate>/Cargo.toml`: forbids all non-optional `[dependencies]`, all `[dev-dependencies]`,
    `[build-dependencies]`, `[target.*.*dependencies]`, `<crate>/build.rs` or `build = ...`, `[lib] proc-macro = true`,
    and non-standard `[lib]`/`[[bin]]` paths (requiring default `src/lib.rs` and `src/bin/check.rs`), allowing at
    most an optional `ultrastate_sweep` dependency gated strictly behind `[features] explore` for Stage 3 (never
    enabled by `CoreGate`'s zero-feature build; any other optional dependency is refused).
  - Compiles the committed crate with a two-step `rustc` invocation into the build directory (reading `edition` from
    `Cargo.toml`, honoring `--rustc`, enabling `-C overflow-checks=on` so `-O` does not disable overflow panics, and
    writing nothing under `out/<crate>/`): first `--crate-type lib` into `<build>/lib<crate>.rlib`, then
    `--crate-type bin --extern <crate>=<build>/lib<crate>.rlib` on `src/bin/check.rs` into `<build>/check`. Runs
    `<build>/check` under `Caps` to emit chunked Rocq `.v` case files (`Lib.v` covering all 31 library functions
    including negative floored `Z.div`/`Z.modulo` and zero divisors, with **909** `Lib.v` checks, `916` including
    `Set` helpers; `Init.v`; and per-arm **`Cases_<Arm>.v`**, distinct from `lemmas/Cover_<Arm>.v`, with <=
    `4,096`-case chunks, concatenated `cases_<Arm>`, and per-chunk `vm_compute` check lemmas) into the build folder.
  - Runs `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its reachable library modules (never
    `src/bin/`), enforces `#![forbid(unsafe_code)]` on `src/lib.rs` inside `core_gate/reads.rs` (delegating rejection
    of all `unsafe` forms to `rustc`), and maps Rust `snake_case` / `PascalCase` identifiers 1:1 to Rocq `camelCase`
    names in `core_gate/reads.rs` (refusing collisions) to verify Rust `step` arm reads match the gate's own
    `Step_reads_<Arm>` statements.
  - Compiles `UltraState` (`rocq/lib`), `UltraStep` (`rocq/step`), the lemma files from `--files <dir>` (applying
    `rocq/core/hand/<File>.v` overrides under the generated statement from `--files <dir>/lemmas/<File>.v` as the
    contract), and gate-owned probe files without adding `ultrastate_rust` to `ultrastate_receipts`. The gate prints
    `Spec.v` declarations via pinned `rocq` (reusing the `printed_state.rs` pattern) and proves at `core.txt`'s exact
    `<instance>`: `@Proof.Spec.Assumptions (<instance>)`, `Step_closed`, `Names.node_eqb`/`Names.node_out_eqb`
    soundness, `Step_reads_<Arm>` parameterized by the actual Rust read set from `ultrastate_reads`,
    `Cases.Init.init_ok`, `Cases.Lib.lib_ok` (plus `Lib.lib_case_count > 0`), and per-arm `Cover_<Arm>` +
    `cases_check_<Arm>` (`cover1` when no unread part has >= 2 values, such as `lease`'s `Acquire`, and `cover2` when
    at least one unread part has >= 2 values, such as `Tick`/`Release`). **Rocq** serves as the oracle rejecting any
    mismatch in `Lib.v`, `Init.v`, or `Cases_<Arm>.v` or any omitted second filling. Checks `Print Assumptions` across
    every probe and overridden lemma against `rocq-axioms.txt`.
  - Runs under `Caps` with no leaked processes and no build artifacts written inside source directories, supporting
    `--root DIR` and `--library`.
- **`CoreReceipt` (`rocq/core.receipt.md`), `Checkout::check`, and `Targets::Cores`:**
  - Writes `rocq/core.receipt.md` recording case count, lemma count, and SHA-256 of `core.txt`, `Spec.v`/`out/Spec.v`,
    every file of `rocq/lib` and `rocq/step`, core crate via `core_sha256`, every file of `rocq/core/hand/`,
    `rocq-axioms.txt`, `conformance/refused/rust.txt`, `rocq-version`, and trailing `Content:` SHA-256.
  - Extends `ultrastate_receipts check` to validate `rocq/core.receipt.md` without running Rocq or building crates,
    marking it stale if any sealed input changes, if `<crate>/build.rs` exists or `Cargo.toml` defines `build = ...`,
    or while `rocq/rocq.receipt.md` is not current.
  - Registers `core_receipts()` in `Checkout::list_problems`, discovers existing `rocq/core.receipt.md` files only,
    and extends `ultrastate_receipts stale --targets` with `cores` (using `PROVE_ROCQ` / `"check-rocq-proofs"` as its
    `"target"` string) alongside `stale`, `all`, `proofs`, and `rocq`.
- **Refused-error list and planted-error fixtures:**
  - Create `conformance/refused/rust.txt`, commit the pre-generated self-test lemma base at
    `conformance/fixtures/core/lease/lemmas/`, and add 11 planted-error fixtures under `conformance/fixtures/core/`
    covering: tampered Rust arm (`src/step.rs`, refused by Rocq), extra field read (`src/step.rs`, refused by
    `ultrastate_reads`), missing `Cases_<Arm>` case (`src/bin/check.rs`, refused by Rocq `Cover` probe), omitted
    second filling on a non-empty-`U` arm (`src/bin/check.rs` for `Tick` or `Release` in `lease`, refused by Rocq
    `cover2`), admitted `UltraStep` lemma (`rocq/core/hand/Step_closed.v`, open), unlisted axiom
    (`rocq/core/hand/Step_index.v`, open), weaker `hand/` lemma (`rocq/core/hand/Step_reads_<Arm>.v`, refused by
    probe), second `instance` line (`rocq/core.txt`, cannot run), violated `Assumptions` (`rocq/core.txt`, caught by
    `@Proof.Spec.Assumptions (<instance>)` in Rocq), library edge mismatch (`src/ops.rs`, refused by Rocq `vm_compute`
    on `Lib.v`), and `tampered-manifest` (`Cargo.toml` or `build.rs`, refused by the manifest audit).
  - Add `gate --core --self-test` (called alongside `gate --self-test` by `scripts/rocq-gate.sh --self-test`) to prove
    `lease` passes against a staged current `rocq.receipt.md` and every listed case in `conformance/refused/rust.txt`
    ends in its expected outcome, refusing any mismatch between list, fixtures, and gate. Update
    `RocqGate::self_test::on_fixture` to strip `rocq/rocq.receipt.md` and `rocq/core.receipt.md` when copying fixture
    bases.
- **Reference receipt, CI workflow, and docs:**
  - Commit both verified `conformance/fixtures/rocq/lease/rocq/rocq.receipt.md` and
    `conformance/fixtures/rocq/lease/rocq/core.receipt.md` (`909 + 1 + 20,402 + 67,266 + 12 = 88,590` cases for
    `lease`; record the exact measured gate-probe lemma count in Task 4.1 and update `rocq/README.md` if historical
    `1,177`/`88,858`/`18` differ).
  - Validate end-to-end on `timers`, `counter`, and `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`) inside
    temporary copies / build directories so no uncommitted `out/<crate>` pollutes `checkout_list.rs`.
  - Update `.github/workflows/rocq-proofs.yml` (`paths:`, `inputs.everything` forgetting, and new-record artifact
    collection), `docs/ultrastate_receipts.md`, and `ARCHITECTURE_TRANSITION_ROCQ.md`.

Not in this change:

- Covering search gate, `states/`, `cluster.receipt.md`, and `conformance/refused/cluster.txt` (Stage 3).
- `<name>_node`, `--program`, and `program.receipt.md` (Stage 4; reserve a dedicated `conformance/refused/program.txt`
  so `conformance/refused/rust.txt` stays strictly 1:1 with `conformance/fixtures/core/`).
- Phase 3 / Stage 5 upgrades: structural `syn` `same-but-constants`, Rocq symbolic `Step_bounds` no-overflow lemmas,
  `syn` audit of `src/bin/check.rs`, widening `rust_gen`/`ultrastate_reads` for `i64`/`u64`, `&mut`, `Set` > 64, and
  pure decision-function cores (`pure f(x)`).

## Capabilities

### New Capabilities

- `rocq_core_gate`: gate-owned `UltraStep` and exhaustive-case verification of generated Rust cores under resource
  caps, with `conformance/refused/rust.txt` self-testing.

### Modified Capabilities

- `ultrastate_receipts`: adds `rocq/core.receipt.md`, extends `check` to validate core receipts without running Rocq,
  and adds `stale --targets cores`.

## Impact

- `crates/ultrastate_receipts`: adds `src/types/core_gate/` and `src/types/core_receipt/`, adds `ultrastate_reads`
  as an internal dependency (which brings `syn`, `proc-macro2`, `quote`, and `unicode-ident` into
  `ultrastate_receipts`'s dependency graph alongside `sha2`, with zero `tla-tools-*`), extends `command_gate.rs`
  (`--core`, `--files`, optional `--rustc`), `checkout_targets.rs`, `checkout/` (including `checkout_list.rs`),
  `rocq_gate/self_test/mod.rs` (stripping committed receipts from base copies), and `scripts/rocq-gate.sh`.
- `conformance/refused/rust.txt`: new refusal list sealing core receipts.
- `conformance/fixtures/core/`: pre-generated `lease/lemmas/` self-test base plus 11 planted-error fixtures.
- `conformance/fixtures/rocq/lease/rocq/rocq.receipt.md` and `conformance/fixtures/rocq/lease/rocq/core.receipt.md`:
  committed sibling proof record and core receipt for `lease_core`.
- `.github/workflows/rocq-proofs.yml`: adds core paths (`conformance/fixtures/core/**`,
  `conformance/refused/rust.txt`, `crates/ultrastate_reads/**`, `crates/ultrastate_rust/**`, `examples/**/out/**`) and
  `*/rocq/core.receipt.md` handling.
- `docs/ultrastate_receipts.md` and `ARCHITECTURE_TRANSITION_ROCQ.md` (plus `rocq/README.md` if historical counts
  differ).
