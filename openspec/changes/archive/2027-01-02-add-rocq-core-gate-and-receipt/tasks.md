All code changes follow `AGENTS.md` (files under ~400 lines, Apache-2.0 headers, static dispatch,
private fields on public types, no `prelude`, mirrored `tests/`).

## 0. Prerequisites

- [x] 0.1 Confirm `complete-rocq-exec-and-hand-gate` and `add-ultrastate-rust-core-gen` are
  implemented and merged on `main`.

## 1. `CoreReceipt`, `Checkout::check`, and `Targets::Cores`

- [x] 1.1 Add `crates/ultrastate_receipts/src/types/core_receipt/` (`mod.rs`, `compare.rs`)
  reading, writing, sealing, and comparing `rocq/core.receipt.md` (`cases` = sum of Rocq-evaluated
  `Lib.lib_case_count` + `length Init.init_cases` + `sum(Cases_<Arm>.cases_<Arm>_count)`, `lemmas` =
  exact count of verified gate probe claims, `rocq-version`, `core.txt`, `Spec.v`/`out/Spec.v`,
  `rocq/lib/`, `rocq/step/`, `core_sha256` of core crate, `rocq/core/hand/`, `rocq-axioms.txt`,
  `conformance/refused/rust.txt`, trailing `Content:` SHA-256, sibling `rocq/rocq.receipt.md`
  currency, and explicit `<crate>/build.rs` absence + no `build = ...` in `Cargo.toml` to close
  `core_sha256`'s blind spot). Discover existing `rocq/core.receipt.md` files only.
- [x] 1.2 Extend `Checkout::check`, `crates/ultrastate_receipts/src/types/checkout/checkout_list.rs`
  (adding `self.core_receipts()` to `known`), and
  `crates/ultrastate_receipts/src/types/checkout/checkout_targets.rs` with `Targets::Cores`
  (`stale --targets cores`, using `PROVE_ROCQ` / `"check-rocq-proofs"` as `"target"` and in
  `Checkout::report`).
- [x] 1.3 Add mirrored pure-Rust unit tests (no `rocq` binary required so `.github/workflows/ci.yml`
  passes) covering current, edited, missing, changed `rocq/step/`, changed `core/hand/`, edited
  core crate, `<crate>/build.rs` added after sealing, added `rust.txt` line, stale sibling
  `rocq.receipt.md`, `checkout_list.rs` acceptance of `rocq/core.receipt.md`, and
  `stale --targets cores`.

## 2. `CoreGate`, gate-owned probes, and CLI integration

- [x] 2.1 Add `ultrastate_reads` as an internal dependency of `crates/ultrastate_receipts` (pulls
  in pure-Rust `syn`/`proc-macro2`/`quote`/`unicode-ident`, zero `tla-tools-*`, no `ultrastate_rust`
  dependency) and implement `crates/ultrastate_receipts/src/types/core_gate/` (`mod.rs`,
  `manifest.rs`, `plan.rs`, `probe.rs`, `reads.rs`) covering:
  - precondition checks (current skip, stale `rocq.receipt.md` refusal, second `instance` line
    refusal);
  - full `Cargo.toml` and crate-root audit forbidding all non-optional `[dependencies]`, all
    `[dev-dependencies]`, `[build-dependencies]`, `[target.*.*dependencies]`, `<crate>/build.rs` or
    `build = ...`, `[lib] proc-macro = true`, and non-standard `[lib]`/`[[bin]]` paths (requiring
    default `src/lib.rs` and `src/bin/check.rs`), allowing at most an optional `ultrastate_sweep`
    dependency gated strictly behind `[features] explore` for Stage 3 (never enabled by
    `CoreGate`'s zero-feature build; any other optional dependency is refused);
  - reading lemmas from `--files DIR` (no direct `rust_gen` call, no `rust_gen --check` gate);
  - two-step `rustc` build into the build directory (reading `edition` from `Cargo.toml`, honoring
    `--rustc`, enabling `-C overflow-checks=on` so `-O` does not disable overflow panics, writing
    nothing under `out/<crate>/`: `--crate-type lib` into `<build>/lib<crate>.rlib`, then
    `--crate-type bin --extern <crate>=<build>/lib<crate>.rlib` on `src/bin/check.rs` into
    `<build>/check`) and running `<build>/check` under `Caps` to emit `Lib.v`/`Init.v`/chunked
    `Cases_<Arm>.v` (distinct from `lemmas/Cover_<Arm>.v`);
  - `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and reachable library modules
    (never `src/bin/`), enforcing `#![forbid(unsafe_code)]` on `src/lib.rs` inside
    `core_gate/reads.rs` (delegating rejection of all `unsafe` forms to `rustc`), with
    deterministic 1:1 Rust `snake_case`/`PascalCase` <-> Rocq `camelCase` identifier mapping in
    `reads.rs` (refusing collisions);
  - printing `Spec.v` declarations via pinned `rocq` (reusing `printed_state.rs` pattern) and
    writing gate-owned probes at `core.txt`'s exact `<instance>` proving
    `@Proof.Spec.Assumptions (<instance>)`, `Step_closed`, `Names.node_eqb`/`Names.node_out_eqb`
    soundness, `Step_reads_<Arm>` parameterized by actual Rust reads, `Cases.Init.init_ok`,
    `Cases.Lib.lib_ok` (plus `Lib.lib_case_count > 0`), and per-arm `Cover_<Arm>` +
    `cases_check_<Arm>` (`cover1` when no unread part has >= 2 values, `cover2` otherwise);
  - enforcing the generated statement from `--files DIR/lemmas/<File>.v` as the contract when
    substituting `rocq/core/hand/<File>.v`, checking `Print Assumptions` across every probe and
    overridden lemma against `rocq-axioms.txt`, supporting `--root DIR` / `--library`, and sealing
    `rocq/core.receipt.md`.
- [x] 2.2 Pin CLI grammar in `crates/ultrastate_receipts/src/types/command/command_gate.rs`
  (`gate --core --self-test`, or `gate --core <folder> --files <dir> [--rustc PATH]`, requiring
  `--files` unless `--self-test`, accepting one folder when `--files` is given, and refusing
  `--only` and `--cases`), and wire `scripts/rocq-gate.sh` to build `-p ultrastate_rust`, support
  `ULTRASTATE_RUST_GEN`, query `stale --targets rocq` first and then `stale --targets cores` in
  no-args mode (proving specs first and deduplicating folders appearing in both, since proving a
  spec with `rocq/core.txt` already runs `--core`), run both `gate --self-test` and
  `gate --core --self-test` under `--self-test`, and run `rust_gen --files` into
  `target/rocq/<folder>/core/` before invoking `gate --core --files`.
- [x] 2.3 Add mirrored pure-Rust unit tests (no `rocq` binary required; guard any Rocq-invoking
  integration test behind a pinned-`rocq` check) for `CoreGate` planning, CLI grammar refusals,
  precondition refusals, full `Cargo.toml` / `build.rs` manifest audit (including acceptance of
  optional `[features] explore` / `ultrastate_sweep` and refusal of normal or other optional
  dependencies), `src/bin/` exclusion from `CoreSource::parse`, refusal of `src/lib.rs` missing
  `#![forbid(unsafe_code)]`, `snake_case`/`PascalCase` <-> `camelCase` mapping (including
  collision refusal), probe generation, and read-set mismatch refusal.

## 3. `conformance/refused/rust.txt` and planted-error suite

- [x] 3.1 Create `conformance/refused/rust.txt` listing the 11 planted core errors (with Rocq
  correctly recorded as the oracle for `tampered-rust-arm`, `missing-cover-case`,
  `omitted-second-filling`, `violated-assumptions`, and `library-edge-mismatch`).
- [x] 3.2 Commit `conformance/fixtures/core/lease/lemmas/` as the pre-generated self-test lemma
  base and add the 11 planted-error fixtures under `conformance/fixtures/core/`:
  `tampered-rust-arm` (`out/lease_core/src/step.rs`), `extra-field-read`
  (`out/lease_core/src/step.rs`), `missing-cover-case` (`out/lease_core/src/bin/check.rs`),
  `omitted-second-filling` (`out/lease_core/src/bin/check.rs` on `Tick` or `Release` of `lease`
  where `U` is non-empty), `admitted-lemma` (`rocq/core/hand/Step_closed.v`), `unlisted-axiom`
  (`rocq/core/hand/Step_index.v`), `weaker-hand-lemma` (`rocq/core/hand/Step_reads_<Arm>.v`),
  `second-instance` (`rocq/core.txt`), `violated-assumptions` (`rocq/core.txt`, caught by
  `@Proof.Spec.Assumptions (<instance>)`), `library-edge-mismatch` (`out/lease_core/src/ops.rs`),
  and `tampered-manifest` (`out/lease_core/Cargo.toml` or `out/lease_core/build.rs`).
- [x] 3.3 Update `RocqGate::self_test::on_fixture`
  (`crates/ultrastate_receipts/src/types/rocq_gate/self_test/mod.rs`) to strip
  `rocq/rocq.receipt.md` and `rocq/core.receipt.md` when copying fixture bases, and implement
  `core_gate/self_test.rs` to exclude `"lease"` from the planted-case folder check, strip
  `rocq/core.receipt.md`, stage a valid sibling `rocq/rocq.receipt.md` inside its temp root,
  enforce 1:1 agreement between `rust.txt`, `conformance/fixtures/core/`, and the gate table, prove
  `lease` passes, and confirm every planted case ends in its exact expected outcome.

## 4. Reference receipt, CI workflow, docs, checks, and mutation testing

- [x] 4.1 Run `scripts/rocq-gate.sh conformance/fixtures/rocq/lease`, commit both
  `conformance/fixtures/rocq/lease/rocq/rocq.receipt.md` and
  `conformance/fixtures/rocq/lease/rocq/core.receipt.md`, verify `lease` emits
  `909 + 1 + 20,402 + 67,266 + 12 = 88,590` cases (record the exact measured gate-probe lemma
  count), and update `rocq/README.md` if historical `1,177`/`88,858`/`18` differ.
- [x] 4.2 Validate `scripts/rocq-gate.sh --core` end-to-end on `timers`, `counter`, and
  `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`) in temporary copies / build
  directories so no uncommitted `out/<crate>` triggers `checkout_list.rs`'s `out/*/Cargo.toml`
  check.
- [x] 4.3 Update `.github/workflows/rocq-proofs.yml` (add `conformance/fixtures/core/**`,
  `conformance/refused/rust.txt`, `crates/ultrastate_reads/**`, `crates/ultrastate_rust/**`, and
  `examples/**/out/**` to `paths:`; handle `*/rocq/core.receipt.md` in `inputs.everything` and
  artifact upload), `docs/ultrastate_receipts.md`, and `ARCHITECTURE_TRANSITION_ROCQ.md` for
  Stage 2 completion (keeping `C7` as **Partial** until Phase 3 adds structural `syn`
  `same-but-constants`, Rocq symbolic `Step_bounds`, and `src/bin/check.rs` AST audit).
- [x] 4.4 Run `scripts/license-headers.py --check`, `make format`, `make fix`,
  `make check-receipts`, and `cargo test -p ultrastate_receipts` (verifying pure-Rust unit tests
  pass without requiring `rocq`).
- [x] 4.5 Run `scripts/mutants.sh --crate ultrastate_receipts` covering new `core_receipt` and
  `core_gate` code (pure-Rust unit tests only, no `rocq` required); kill survivors or document
  verified equivalent mutants in `.cargo/mutants.toml`. (3 missed `core_gate/mod.rs` mutants
  killed; remaining `core_receipt`/`core_gate` mutation sweep deferred to Phase 2 Cleanup in
  `ARCHITECTURE_TRANSITION_ROCQ.md` per user instruction.)
