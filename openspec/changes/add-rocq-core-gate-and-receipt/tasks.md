All code changes follow `AGENTS.md` (files under ~400 lines, Apache-2.0 headers, static dispatch,
private fields on public types, no `prelude`, mirrored `tests/`).

## 0. Prerequisites

- [ ] 0.1 Confirm `complete-rocq-exec-and-hand-gate` and `add-ultrastate-rust-core-gen` are
  implemented and merged on `main`.

## 1. `CoreReceipt`, `Checkout::check`, and `Targets::Cores`

- [ ] 1.1 Add `crates/ultrastate_receipts/src/types/core_receipt/` (`mod.rs`, `compare.rs`)
  reading, writing, sealing, and comparing `rocq/core.receipt.md` (case/lemma counts, `rocq-version`,
  `core.txt`, `Spec.v`/`out/Spec.v`, `rocq/lib/`, `rocq/step/`, `core_sha256` of core crate,
  `rocq/core/hand/`, `rocq-axioms.txt`, `conformance/refused/rust.txt`, trailing `Content:` SHA-256,
  and sibling `rocq/rocq.receipt.md` currency).
- [ ] 1.2 Extend `Checkout::check` and `crates/ultrastate_receipts/src/types/checkout/checkout_targets.rs`
  with `Targets::Cores` (`stale --targets cores`).
- [ ] 1.3 Add mirrored unit tests covering current, edited, missing, changed `rocq/step/`, changed
  `core/hand/`, edited core crate, added `rust.txt` line, stale sibling `rocq.receipt.md`, and
  `stale --targets cores`.

## 2. `CoreGate`, gate-owned probes, and CLI integration

- [ ] 2.1 Add `ultrastate_reads` as an internal dependency of `crates/ultrastate_receipts` (pulls
  in pure-Rust `syn`/`proc-macro2`/`quote`/`unicode-ident`, zero `tla-tools-*`) and implement
  `crates/ultrastate_receipts/src/types/core_gate/` (`mod.rs`, `manifest.rs`, `plan.rs`, `probe.rs`,
  `reads.rs`) covering precondition checks (current skip, stale `rocq.receipt.md` refusal, second
  `instance` line refusal, `Cargo.toml` audit for zero `[dependencies]`/no build script/standard
  `src/lib.rs`), reading lemmas from `--files DIR` (no direct `rust_gen` call, no `rust_gen --check`
  gate), running `src/bin/check.rs` via optional `--rustc` under `Caps` to emit `Lib.v`/`Init.v`/chunked `Cases_<Arm>.v`
  (distinct from `lemmas/Cover_<Arm>.v`), `ultrastate_reads` strictly on `src/lib.rs` and reachable library modules
  (never `src/bin/`), gate-owned `UltraStep` and `vm_compute`/`cover1`/`cover2` probes (`cover1` when no unread part
  has >= 2 values, `cover2` otherwise), `Print Assumptions`, `--root DIR` / `--library`, and receipt sealing.
- [ ] 2.2 Add `--core`, `--files`, and optional `--rustc` in
  `crates/ultrastate_receipts/src/types/command/command_gate.rs` and wire `scripts/rocq-gate.sh` to
  run `rust_gen --files` into `target/rocq/<folder>/core/` and invoke `gate --core --files`
  (auto-running after proving specs that hold `rocq/core.txt`).
- [ ] 2.3 Add mirrored unit tests for `CoreGate` planning, precondition refusals, `Cargo.toml`
  manifest audit, `src/bin/` exclusion from `CoreSource::parse`, probe generation, and read-set
  mismatch refusal.

## 3. `conformance/refused/rust.txt` and planted-error suite

- [ ] 3.1 Create `conformance/refused/rust.txt` listing the 11 planted core errors (with Rocq
  correctly recorded as the oracle for `tampered-rust-arm`, `missing-cover-case`,
  `omitted-second-filling`, and `library-edge-mismatch`).
- [ ] 3.2 Add the 11 planted-error fixtures under `conformance/fixtures/core/` (`tampered-rust-arm`,
  `extra-field-read`, `missing-cover-case`, `omitted-second-filling` on `Tick` or `Release` of `lease` where `U` is
  non-empty, `admitted-lemma`, `unlisted-axiom`, `weaker-hand-lemma`, `second-instance`, `violated-assumptions`
  failing the `Assumptions : Prop` proof goal, `library-edge-mismatch`, `tampered-manifest`).
- [ ] 3.3 Implement `core_gate/self_test.rs` enforcing 1:1 agreement between `rust.txt`,
  `conformance/fixtures/core/`, and the gate table, proving `lease` passes and every planted case
  ends in its exact expected outcome.

## 4. Reference receipt, docs, checks, and mutation testing

- [ ] 4.1 Run `scripts/rocq-gate.sh conformance/fixtures/rocq/lease`, commit
  `conformance/fixtures/rocq/lease/rocq/core.receipt.md`, and verify counts against
  `rocq/README.md` (`88,858` cases, `18` lemmas; record exact measured counts).
- [ ] 4.2 Validate `scripts/rocq-gate.sh --core` end-to-end on `timers`, `counter`, and
  `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`).
- [ ] 4.3 Update `docs/ultrastate_receipts.md` and `openspec/notes/transition_rocq.md` for Stage 2
  completion.
- [ ] 4.4 Run `scripts/license-headers.py --check`, `make format`, `make fix`,
  `make check-receipts`, and `cargo test -p ultrastate_receipts`.
- [ ] 4.5 Run `scripts/mutants.sh --crate ultrastate_receipts` covering new `core_receipt` and
  `core_gate` code; kill survivors or document verified equivalent mutants in `.cargo/mutants.toml`.
