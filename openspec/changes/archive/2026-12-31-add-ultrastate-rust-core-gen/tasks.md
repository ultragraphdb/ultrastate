All code changes follow `AGENTS.md` (files under ~400 lines, Apache-2.0 headers, static dispatch,
private fields on public types, no `prelude`, mirrored `tests/`).

## 0. Prerequisite

- [x] 0.1 Confirm `complete-rocq-exec-and-hand-gate` is implemented and merged on `main`.

## 1. Crate scaffolding, `core.txt`, and Rocq-printed frontend

- [x] 1.1 Create `crates/ultrastate_rust` (`Cargo.toml` workspace member, `[lints] workspace = true`,
  `#![forbid(unsafe_code)]`, zero `tla-tools-*` deps) with `src/errors/rust_gen_error.rs` and
  `src/types/core_list.rs` (skipping Stage 3/4 cluster lines).
- [x] 1.2 Implement `src/types/rocq_reader/` invoking pinned `rocq` (`rocq-version`) with `Set Printing All.`,
  `Set Printing Fully Qualified.`, `Set Printing Depth 100000.`, `Set Printing Width 10000.`, `ROCQPATH`/`COQPATH`
  scrubbed, and `-Q <lib> UltraState` to print `Spec.v` (or `out/Spec.v`) and only definitions transitively reachable
  from the core root set (ignoring `State`, `Init`, `Take`, `Next`, and properties), parsing binary
  `Z0`/`Zpos`/`Zneg`/`xI`/`xO`/`xH`, `@` applications, and non-dependent `match ... return`, handling section `Let` and
  type ascriptions `(t : T)`, refusing dependent `match ... as` and `...` truncation, and proving
  `@Assumptions <instance>` (`Prop`) at `instance` sizes.
- [x] 1.3 Add mirrored unit tests for `core_list` and `rocq_reader` (including section `Let`, type
  ascriptions, binary `Z`, `@` apps, `match ... return` vs `match ... as`, truncation, `State` exclusion, and false
  `Assumptions`).

## 2. Shape, domains, and refusal diagnostics

- [x] 2.1 Implement `src/types/shape/` validating all required `Spec.v` definitions (including `of_message` whenever
  `LocalEventOK` + `MessageOK` replace `EventOK`, mapping arrival domains through `of_message`) and refusing extra
  `Step` parameters (including section `Variable`) and extra `NodeOut` fields.
- [x] 2.2 Implement `src/types/domains/` unfolding helper predicates, parsing all 10 domain conjunct forms (including
  `forall x, f x = true -> Member n x` and offset shifting `(x - lo)` for `lo != 0` function/set domains), inferring
  narrowest signed `Int` (refusing > `i32`), `Set` width `hi - lo + 1` (refusing > 64), 1-parameter `InitNode (p : Z)`
  domain from the field initialized to `p`, and max `out` length through helpers (`max` across branches, sum across
  `++`, `max(0, hi - lo + 1)` across `map f (zr lo hi)` / `members n`; `Option<T>` when <= 1), and enforcing all 11
  unsupported-construct refusals with exact diagnostics naming the offending definition.
- [x] 2.3 Add mirrored unit tests covering all 10 domain conjunct forms (including `lo != 0` and `Member n x` set
  bounds), `of_message` arrival mapping, `InitNode` domain inference, `out`-length inference, and all 11 refusal cases.

## 3. Rust core emitter, check binary, CLI, and read-set check

- [x] 3.1 Implement `src/types/rust_emit/` emitting `<folder>/out/<crate>/src/lib.rs` (and reachable library modules;
  `#![no_std]`, `#![forbid(unsafe_code)]`, zero `[dependencies]`, obeying `CoreSourceGuard` by construction: no inline
  `mod foo {}`, no `use core::`/`std::`/`alloc::`, no manual `impl PartialEq`/`Default`, single guardless `match e` in
  `step`; `try_new`, getters, enums, wrapper structs, narrowest signed `Int` with `i64` intermediate arithmetic,
  `[T; n]`, `Set`, bounded `list` maintaining canonical `FILL` in unused slots `items[len..N]`, `Option<T>` `out`,
  `let mut r = s; r.<f> = ...` / `at_mut` (`PLACE`) node updates, iterator-chain lambda lowering, and all 31 named Rocq
  functions with floored `Z.div`/`Z.modulo` across all four sign quadrants, `b == 0 -> (0, a)`, and `i64::MIN / -1`
  guard) plus `--manifest=standalone` (explicit `edition`, `rust-version`, `version`, `license`, `publish = false`,
  `[workspace]`, explicit `[lints]`, zero `[dependencies]`).
- [x] 3.2 Implement `src/types/check_emit/` placing the check binary at `<folder>/out/<crate>/src/bin/check.rs`
  (built-in `std` only, zero external `[dependencies]`) evaluating Rust helpers (all 31 functions, all 4 floored-div
  sign quadrants, zero divisors, `i64` edges, `Set` edges, out-of-range `choose`/`elt`/`look`; `1,177` reference
  count), `init_node`, and `step` (`cover1` when no unread part has >= 2 values, `cover2` otherwise) and writing
  chunked Rocq `.v` case files (`Lib.v`, `Init.v`, and per-arm `Cases_<Arm>.v` with <= 4,096-case chunks and per-chunk
  `vm_compute` lemmas) within an explicit per-arm case-count budget (default `250,000`) for Rocq to check as the
  oracle.
- [x] 3.3 Implement `src/types/reads_check.rs` mapping Rust snake_case field/variant names back 1:1 to Rocq camelCase
  names (refusing collisions and Rust keywords) and calling `ultrastate_reads::CoreSource::parse` strictly on
  `src/lib.rs` and its reachable library modules (never `src/bin/`, leaving `ultrastate_reads` untouched), plus
  `src/bin/rust_gen.rs` supporting `<folder>/rocq`, `--check`, `--files=<dir>`, `--manifest=standalone`, and optional
  `--root <dir>` / `--library <dir>`.
- [x] 3.4 Add mirrored unit tests for Rust emission, all 31 named Rocq functions and edge semantics (all 4 floored-div
  sign quadrants, `a / 0 = 0`, `a mod 0 = a`, `i64::MIN / -1`, `choose`, out-of-range `elt`/`look`), canonical `FILL`
  equality on bounded `list`, `cover1` vs `cover2`, chunking and case-budget refusal, `--check` drift detection,
  `src/bin/` exclusion from `CoreSource::parse`, name-collision/keyword refusal, and extra-read refusal.

## 4. `UltraStep` lemma emitter

- [x] 4.1 Implement `src/types/lemmas_emit/` writing `Names.v` (`Same` instances, `keys_<Arm>`, `matches_<Arm>`,
  `differ_<Arm>`, `check_<Arm>`), `Step_reads_<Arm>.v` (with `LocalEventOK`/`MessageOK` + `of_message`),
  `Step_closed.v`, `Domain_read.v`, `Step_index.v`, and `Cover_<Arm>.v` (over `Cases_<Arm>.cases_<Arm>`) targeting
  `rocq/step/{Step.v, Cover.v}`, preserving `rocq/core/hand/<File>.v` files untouched.
- [x] 4.2 Add mirrored unit tests verifying emitted lemma files and hand-proof preservation.

## 5. Reference targets, checks, and mutation testing

- [x] 5.1 Commit `conformance/fixtures/rocq/lease/rocq/core.txt` (`crate lease_core`,
  `instance mkConstants 2 10 3 100`) and standalone generated `conformance/fixtures/rocq/lease/out/lease_core`
  (`--manifest=standalone`, not added to root workspace `Cargo.toml`; `Int = i8`, `out = Option<Grant>`), and verify
  `rust_gen --check` and `cargo check --manifest-path ...` pass.
- [x] 5.2 Validate generation, compilation, and check-binary `.v` emission against `timers`, `counter`, and
  `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`) in temp output dirs or tests, plus dedicated tests
  covering `is_table`/`tabulate`/`look`, `len`/`elt`/`nilb`, multi-element `out` (`len > 1`), and `Z -> Z -> bool`
  (`[Set; n]`).
- [x] 5.3 Verify `scripts/license-headers.py --check`, `make format`, `make fix`, and
  `cargo test -p ultrastate_rust -p ultrastate_reads`.
- [ ] 5.4 Run `scripts/mutants.sh --crate ultrastate_rust`; kill survivors or record verified
  equivalent mutants in `.cargo/mutants.toml`. (wired in `scripts/mutants.sh` and `.cargo/mutants.toml`; Batch A
  `core_list` + `shape` completed and survivors killed; remaining batches deferred to continue at the end per user
  request)
