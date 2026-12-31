## Why

`rust_gen` (`add-ultrastate-rust-core-gen`) proves nothing on its own: an error in `rust_gen`, an edit in the emitted
crate, or an admitted lemma in `rocq/core/hand/` would silently break the link between the proved Rocq specification
(`Spec.v`) and the Rust core (`out/<crate>`).

To complete Stage 2 of `ARCHITECTURE.md` and `rocq/README.md`, `ultrastate_receipts` and `scripts/rocq-gate.sh` need a
`--core` gate that checks `UltraStep` lemmas and exhaustive cases through gate-owned probe statements (keeping
`rust_gen` outside the trusted computing base), seals the outcome in `rocq/core.receipt.md`, pins planted core errors in
`conformance/refused/rust.txt`, and exposes `stale --targets cores` so unchanged cores never re-run Rocq.

## What Changes

- **`CoreGate` (`ultrastate_receipts gate --core <folder> --files <dir>` and `scripts/rocq-gate.sh`):**
  - Skips with zero Rocq or compiler invocations when `rocq/core.receipt.md` is current.
  - Refuses to run while `rocq/rocq.receipt.md` is not current; default `scripts/rocq-gate.sh <folder>` proves the
    specification first, runs `rust_gen --files` into `target/rocq/<folder>/core/` when `rocq/core.txt` is present,
    and invokes `ultrastate_receipts gate --core <folder> --files <dir>` (mirroring `gate --cases DIR` so
    `ultrastate_receipts` never invokes `rust_gen` directly and standalone `--root` checkouts stay decoupled). Accepts
    an optional `--rustc` path. Does **not** gate on `rust_gen --check` (lagging crates keep their guarantee per
    `docs/PROOF_TRANSFER.md`).
  - Rejects any `core.txt` containing a second `instance` line.
  - Audits `out/<crate>/Cargo.toml`: requires zero `[dependencies]`, no `build` script (`build.rs` or `build = ...`),
    and the standard `src/lib.rs` library root.
  - Compiles and runs the committed crate's `src/bin/check.rs` under `Caps` to emit chunked Rocq `.v` case files
    (`Lib.v` covering all 31 library functions including negative floored `Z.div`/`Z.modulo` and zero divisors, with
    `1,177` as the reference count; `Init.v`; and per-arm **`Cases_<Arm>.v`**, distinct from `lemmas/Cover_<Arm>.v`,
    with <= `4,096`-case chunks, concatenated `cases_<Arm>`, and per-chunk `vm_compute` check lemmas) into the build
    folder.
  - Runs `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its reachable library modules (never
    `src/bin/`) to verify Rust `step` arm reads match the gate's own `Step_reads_<Arm>` statements.
  - Compiles `UltraState` (`rocq/lib`), `UltraStep` (`rocq/step`), the lemma files from `--files <dir>` (applying
    `rocq/core/hand/<File>.v` overrides under generated statements), and gate-owned probe files trusting no statement
    from `lemmas/` or `rocq/core/hand/`. **Rocq** (`vm_compute` + `cover1` when no unread part has >= 2 values, such
    as `lease`'s `Acquire`, and `cover2` when at least one unread part has >= 2 values, such as `Tick`/`Release`) serves
    as the oracle rejecting any mismatch in `Lib.v`, `Init.v`, or `Cases_<Arm>.v` or any omitted second filling.
    Checks `Print Assumptions` against `rocq-axioms.txt`.
  - Runs under `Caps` with no leaked processes and no build artifacts written inside source directories, supporting
    `--root DIR` and `--library`.
- **`CoreReceipt` (`rocq/core.receipt.md`), `Checkout::check`, and `Targets::Cores`:**
  - Writes `rocq/core.receipt.md` recording case count, lemma count, and SHA-256 of `core.txt`, `Spec.v`/`out/Spec.v`,
    every file of `rocq/lib` and `rocq/step`, core crate via `core_sha256`, every file of `rocq/core/hand/`,
    `rocq-axioms.txt`, `conformance/refused/rust.txt`, `rocq-version`, and trailing `Content:` SHA-256.
  - Extends `ultrastate_receipts check` to validate `rocq/core.receipt.md` without running Rocq or building crates,
    marking it stale if any sealed input changes or while `rocq/rocq.receipt.md` is not current.
  - Extends `ultrastate_receipts stale --targets` with `cores` alongside `stale`, `all`, `proofs`, and `rocq`.
- **Refused-error list and planted-error fixtures:**
  - Create `conformance/refused/rust.txt` and 11 planted-error fixtures under `conformance/fixtures/core/` covering:
    tampered Rust arm (refused by Rocq), extra field read (refused by `ultrastate_reads`), missing `Cases_<Arm>` case
    (refused by Rocq `Cover` probe), omitted second filling on a non-empty-`U` arm (`Tick` or `Release` in `lease`,
    refused by Rocq `cover2`), admitted `UltraStep` lemma (open), unlisted axiom (open), weaker `hand/` lemma (refused
    by probe), second `instance` line (cannot run), violated `Assumptions` (`Prop` proof failure in Rocq), library edge
    mismatch (refused by Rocq `vm_compute` on `Lib.v`), and `tampered-manifest` (adding a dependency, `build.rs`, or
    alternate `[lib] path` to `Cargo.toml`, refused by the manifest audit).
  - Extend `gate --self-test` (or `gate --core --self-test`) to prove `lease` passes and every listed case in
    `conformance/refused/rust.txt` ends in its expected outcome, refusing any mismatch between list, fixtures, and gate.
- **Reference receipt and docs:**
  - Commit verified `conformance/fixtures/rocq/lease/rocq/core.receipt.md` (`88,858` cases, `18` lemmas — or report exact
    measured counts if formatting differs).
  - Validate end-to-end on `timers`, `counter`, and `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`).
  - Update `docs/ultrastate_receipts.md` and `openspec/notes/transition_rocq.md`.

Not in this change:

- Covering search gate, `states/`, `cluster.receipt.md`, and `conformance/refused/cluster.txt` (Stage 3).
- `<name>_node`, `--program`, and `program.receipt.md` (Stage 4).
- Stage 5 widening (`i64`/`u64`, `&mut`, `Set` > 64, `scripts/rocq_sizes.py`).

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
  (`--core`, `--files`, optional `--rustc`), `checkout_targets.rs`, `checkout/`, and `scripts/rocq-gate.sh`.
- `conformance/refused/rust.txt`: new refusal list sealing core receipts.
- `conformance/fixtures/core/`: 11 planted-error fixtures.
- `conformance/fixtures/rocq/lease/rocq/core.receipt.md`: committed receipt for `lease_core`.
- `docs/ultrastate_receipts.md` and `openspec/notes/transition_rocq.md`.
