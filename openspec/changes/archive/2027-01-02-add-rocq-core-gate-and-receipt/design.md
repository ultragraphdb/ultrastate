## Context

Prerequisites: `complete-rocq-exec-and-hand-gate` and `add-ultrastate-rust-core-gen` are implemented and merged.
`ultrastate_receipts` already provides `RocqGate`, `RocqTool`, `Runner`, `Caps`, `BuildFolder`, `Checkout`, and
`core_sha256`. `crates/ultrastate_rust` generates `<folder>/out/<crate>` (with its single-crate check binary) and
`<dir>/lemmas/`.

This change establishes fact **B** of `docs/PROOF_TRANSFER.md` for Rocq-generated cores without trusting generated
core logic or lemma scripts, and seals it in `rocq/core.receipt.md` beside `rocq/rocq.receipt.md`.

## Goals / Non-Goals

**Goals:**

- Verify generated Rust cores independently via `Cargo.toml` manifest audit, `ultrastate_reads` (library modules
  only, excluding `src/bin/`), `src/bin/check.rs` case emission (`Lib.v`, `Init.v`, `Cases_<Arm>.v`), gate-owned Rocq
  probe statements (Rocq as oracle), and `Print Assumptions` under `Caps`.
- Decouple `CoreGate` from `rust_gen` via `--files DIR` (and optional `--rustc`), without gating on `rust_gen --check`.
- Seal all core inputs in `rocq/core.receipt.md` and skip unchanged cores completely.
- Refuse to verify a core while `rocq/rocq.receipt.md` is stale or when `core.txt` declares a second `instance` line.
- Extend `ultrastate_receipts check` and `stale --targets cores`.
- Establish `conformance/refused/rust.txt`, commit `conformance/fixtures/core/lease/lemmas/`, and add 11 planted-error
  fixtures under `conformance/fixtures/core/`.
- Commit both `conformance/fixtures/rocq/lease/rocq/rocq.receipt.md` and
  `conformance/fixtures/rocq/lease/rocq/core.receipt.md`, and validate `timers`, `counter`, and
  `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`) in isolated temporary copies / build directories.

**Non-Goals:**

- Covering search verification, `states/`, `cluster.receipt.md`, or `conformance/refused/cluster.txt` (Stage 3).
- Restart / node crate verification (`--program`, `program.receipt.md`) (Stage 4; reserve a dedicated
  `conformance/refused/program.txt` so `conformance/refused/rust.txt` stays strictly 1:1 with
  `conformance/fixtures/core/`).
- Phase 3 / Stage 5 upgrades: structural `syn` `same-but-constants` across shipped sizes, Rocq symbolic
  `Step_bounds` no-overflow lemmas, `syn` audit of `src/bin/check.rs`, widening `rust_gen`/`ultrastate_reads` for
  `i64`/`u64`, `&mut`, `Set` > 64, and pure decision-function cores (`pure f(x)`).

## Decisions

### D1. Module layout (`AGENTS.md`)

Inside `crates/ultrastate_receipts` (files < ~400 lines, private fields on public types, static dispatch, Apache-2.0
headers, mirrored `tests/`):

- `src/types/core_receipt/` (`mod.rs`, `compare.rs`): parses, writes, seals, and compares `rocq/core.receipt.md`.
- `src/types/core_gate/` (`mod.rs`, `manifest.rs`, `plan.rs`, `probe.rs`, `reads.rs`, `self_test.rs`): runs `CoreGate`
  via `Runner`, `Caps`, and `RocqTool`; audits `Cargo.toml` and `<crate>/build.rs`; re-checks Rust reads strictly on
  `src/lib.rs` and its reachable library modules (never `src/bin/`) via `ultrastate_reads::CoreSource` (adding
  `ultrastate_reads` as an internal dependency of `ultrastate_receipts`) with deterministic 1:1 Rust
  `snake_case`/`PascalCase` <-> Rocq `camelCase` mapping in `reads.rs`; compiles `UltraState` + `UltraStep` + lemmas
  from `--files DIR` + gate-owned probes; compiles/runs `src/bin/check.rs` via a two-step `rustc` build (honoring
  `--rustc` or `rustc` on `PATH`); and executes the `conformance/refused/rust.txt` self-test.
- `src/types/command/command_gate.rs`: pins CLI grammar to `gate --core --self-test` or
  `gate --core <folder> --files <dir> [--rustc PATH]` (requiring `--files` unless `--self-test`, accepting one folder
  when `--files` is given, and refusing `--only` and `--cases`).
- `src/types/checkout/checkout_targets.rs`, `src/types/checkout/checkout_list.rs`, and `checkout/`: adds
  `Targets::Cores` (`cores`, reporting `PROVE_ROCQ` / `"check-rocq-proofs"` as `"target"`), includes
  `self.core_receipts()` in `known` inside `checkout_list.rs`, discovers existing `rocq/core.receipt.md` files only,
  and validates them in `Checkout::check`.
- `src/types/rocq_gate/self_test/mod.rs`: strips `rocq/rocq.receipt.md` and `rocq/core.receipt.md` inside
  `on_fixture` when copying fixture bases.
- `scripts/rocq-gate.sh`: builds `-p ultrastate_rust` and supports `ULTRASTATE_RUST_GEN`; in no-args mode queries
  `stale --targets rocq` first and then `stale --targets cores`, proving specs first and deduplicating folders
  appearing in both (since proving a spec with `rocq/core.txt` already runs `--core`); under `--self-test` runs both
  `gate --self-test` and `gate --core --self-test`; under `--core <folder>` (or after proving a spec that holds
  `rocq/core.txt`) runs `rust_gen --files` into `target/rocq/<folder>/core/` and invokes
  `ultrastate_receipts gate --core <folder> --files <dir>`.
- `.github/workflows/rocq-proofs.yml`: adds `"conformance/fixtures/core/**"`, `"conformance/refused/rust.txt"`,
  `"crates/ultrastate_reads/**"`, `"crates/ultrastate_rust/**"`, and `"examples/**/out/**"` to `on.push.paths`
  (`&paths`); updates `inputs.everything` ("Forget the records") to also record folders from and remove
  `*/rocq/core.receipt.md`; and updates "New records" artifact collection to also include `*/rocq/core.receipt.md`.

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
5. Audit `out/<crate>/Cargo.toml` and crate root (`core_gate/manifest.rs`): forbid all non-optional `[dependencies]`,
   all `[dev-dependencies]`, `[build-dependencies]`, `[target.*.*dependencies]` (dependencies, dev-dependencies, or
   build-dependencies under `[target.*]`), `<crate>/build.rs` or `build = ...`, `[lib] proc-macro = true`, and
   non-standard `[lib]`/`[[bin]]` paths (requiring default `src/lib.rs` and `src/bin/check.rs`), allowing at most an
   optional `ultrastate_sweep` dependency gated strictly behind `[features] explore` for Stage 3 (never enabled by
   `CoreGate`'s zero-feature `rustc` build; any other optional dependency is refused).
6. Read lemma files from `--files DIR` (never writing compiled files or lemma artifacts into source directories).
7. Compile the committed crate via a two-step `rustc` invocation into the build directory (reading `edition` from
   `Cargo.toml`, honoring `--rustc`, enabling `-C overflow-checks=on` so `-O` does not disable overflow panics, and
   writing nothing under `out/<crate>/`):
   - `rustc --edition <ed> --crate-type lib --crate-name <crate> -O -C overflow-checks=on <out_crate>/src/lib.rs -o <build>/lib<crate>.rlib`
   - `rustc --edition <ed> --crate-type bin --extern <crate>=<build>/lib<crate>.rlib -O -C overflow-checks=on <out_crate>/src/bin/check.rs -o <build>/check`
   Run `<build>/check` under `Caps` to emit chunked Rocq `.v` case files (`Lib.v` covering all 31 library functions
   including negative floored `Z.div`/`Z.modulo` and zero divisors, with **909** `Lib.v` checks, `916` including
   `Set` helpers; `Init.v`; and per-arm **`Cases_<Arm>.v`**, distinct from `lemmas/Cover_<Arm>.v`, with <=
   `4,096`-case chunks, concatenated `cases_<Arm>`, and per-chunk `vm_compute` check lemmas) into the build folder.
8. Run `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its reachable library modules (never
   `src/bin/`), require `#![forbid(unsafe_code)]` on `src/lib.rs` inside `core_gate/reads.rs` (delegating rejection of
   all `unsafe` forms—`unsafe fn`, `unsafe impl`, `unsafe {}`—to `rustc` without affecting legacy `gen` crates or
   existing `ultrastate_reads` tests), map Rust `snake_case` / `PascalCase` field and arm names 1:1 to Rocq `camelCase`
   names in `core_gate/reads.rs` (matching `ultrastate_rust`'s naming rules and refusing collisions), and require every
   arm's read set to match the gate's `Step_reads_<Arm>` parameter.
9. Compile `UltraState`, `UltraStep`, `lemmas/` (substituting any `rocq/core/hand/<File>.v` under the generated
   statement from `--files DIR/lemmas/<File>.v`), and gate-owned probe files under `Caps` with no leaked processes.
   **Rocq** (`vm_compute` + `cover1` when no unread part has >= 2 values such as `lease`'s `Acquire`, `cover2` when at
   least one unread part has >= 2 values such as `Tick`/`Release`) checks `Lib.v`, `Init.v`, and `Cases_<Arm>` chunked
   probes as the oracle.
10. Verify `Print Assumptions` for every probe and overridden lemma is closed or rests only on `rocq-axioms.txt`.
11. Write and seal `rocq/core.receipt.md` unless any sealed file changed during the run.

### D3. Gate-owned probes & `Names.v` / `hand/` trust boundary

`ultrastate_receipts` does not depend on `ultrastate_rust`. Instead, the gate parses `core.txt` (`crate`, `instance`),
prints `Spec.v` declarations via pinned `rocq` (reusing the `printed_state.rs` pattern: `Node` fields, `Event`
variants, `NodeOut` elem type, `EventOK` vs `LocalEventOK`/`MessageOK`/`of_message`), and reads actual Rust arm read
sets from `ultrastate_reads` (mapped 1:1 from Rust `snake_case`/`PascalCase` to Rocq `camelCase` by `reads.rs`).

The gate writes and compiles its own probe files at `core.txt`'s exact `<instance>` proving:

1. `@Proof.Spec.Assumptions (<instance>)` (pins `core.txt`'s sizes and directly catches `violated-assumptions`).
2. `Step_closed` at `<instance>`.
3. `Names.node_eqb` / `Names.node_out_eqb` soundness (`node_eqb a b = true ->` fieldwise equality on `NodeOK`/`NodeEq`,
   and `node_out_eqb` soundness on `NodeOut`), preventing a tautological `Names.v`.
4. `Step_reads_<Arm>` at `<instance>` parameterized directly by the **actual Rust read set** reported by
   `ultrastate_reads`.
5. `Cases.Init.init_ok`, `Cases.Lib.lib_ok` (plus non-empty `Lib.lib_case_count > 0`), and per-arm `Cover_<Arm>` +
   `cases_check_<Arm>` tying `Cases_<Arm>.cases_<Arm>` to `Proof.Spec.Step` at `<instance>` (`cover1` when no unread
   part has >= 2 values, `cover2` otherwise).

For `Domain_read`, `Step_index`, `key_in`, and any file overridden by `rocq/core/hand/<File>.v`, the gate takes the
generated statement from `--files DIR/lemmas/<File>.v` as the contract when substituting `rocq/core/hand/<File>.v`
(matching `rocq/README.md`: *"the statement stays the generated one"*), rejecting any weakened statement, and runs
`Print Assumptions` across every probe and overridden lemma against `rocq-axioms.txt`.

A weaker statement in `rocq/core/hand/<File>.v`, a tampered Rust arm, a library edge mismatch, an omitted second
filling (`cover2`), an omitted `Cases_<Arm>` case, a violated `Assumptions : Prop`, or an admitted/axiomatized proof
fails Rocq's probe or `Print Assumptions` check.

### D4. `rocq/core.receipt.md` format, `check`, and `stale --targets cores`

`rocq/core.receipt.md` uses the exact `- <kind> \`<name>\`: \`<value>\`` + trailing `Content: <sha256>` format of
`ultrastate_receipts`, recording:

- `cases`: sum of Rocq-evaluated `Lib.lib_case_count` + `length Init.init_cases` +
  `sum(Cases_<Arm>.cases_<Arm>_count)` (`909 + 1 + 20,402 + 67,266 + 12 = 88,590` for `lease`);
- `lemmas`: exact count of verified gate probe claims checked by `CoreGate` for that core (record the exact measured
  count for `lease` in Task 4.1);
- SHA-256 of `rocq/core.txt` and `Spec.v` (or `out/Spec.v`);
- SHA-256 of every file in `rocq/lib/` and `rocq/step/`;
- core crate hash computed by `core_sha256` (covering `Cargo.toml`, `src/`, and `tests/`);
- SHA-256 of every file in `rocq/core/hand/`;
- SHA-256 of `rocq-axioms.txt` and `conformance/refused/rust.txt`;
- `rocq-version`.

Because `core_sha256` (`crates/ultrastate_receipts/src/utils/hash.rs`) hashes only `Cargo.toml`, `src/`, and `tests/`,
`CoreReceipt::compare` also checks explicitly that `<crate>/build.rs` does not exist at the crate root and that
`Cargo.toml` defines no `build = ...`, reporting `rocq/core.receipt.md` stale immediately if a `build.rs` is dropped in
after sealing.

`CoreReceipt::of_record` discovers existing `rocq/core.receipt.md` files only (matching `RocqProof::of_record`, so
folders with `core.txt` but no `core.receipt.md` are skipped by `Checkout::check`). `Checkout::list_problems` includes
`self.core_receipts()` in `known` so `rocq/core.receipt.md` is never flagged as missing from `conformance/receipts.tsv`.
`Checkout::check` compares `rocq/core.receipt.md` without invoking Rocq or Cargo, and reports it stale if any sealed
input changed, if `<crate>/build.rs` exists or `Cargo.toml` defines `build = ...`, or if its sibling
`rocq/rocq.receipt.md` is not current. `Targets::Cores` outputs JSON matrix entries matching the existing
`stale`/`all`/`proofs`/`rocq` schema, using `PROVE_ROCQ` (`"check-rocq-proofs"`, which invokes
`scripts/rocq-gate.sh --self-test` in `Makefile`) as its `"target"` string and in `Checkout::report`.

### D5. `conformance/refused/rust.txt`, self-test lemma base, and 11 planted-error fixtures

Commit `conformance/fixtures/core/lease/lemmas/` as the pre-generated self-test lemma base (mirroring
`conformance/fixtures/rocq/{counter,timers}/cases/` and `RocqGate::self_test`'s `BASES` convention, so
`CoreGate::self_test` excludes `"lease"` from the 1:1 planted-case folder check and never invokes `rust_gen`).
`CoreGate::self_test` strips any committed `rocq/core.receipt.md` and stages a valid sibling `rocq/rocq.receipt.md`
inside its temp root (generated once per self-test run against the staged `lease` base) so every core self-test case
starts from a current proof record and never depends on or mutates committed receipts.

Create `conformance/refused/rust.txt` (tab-separated, same schema as `rocq.txt`) and 11 planted-error folders under
`conformance/fixtures/core/` layered over `lease`:

1. `tampered-rust-arm`: patches `out/lease_core/src/step.rs` so a Rust arm returns a wrong value -> **Rocq** refuses
   `Cases_<Arm>.v` (`vm_compute` mismatch).
2. `extra-field-read`: patches `out/lease_core/src/step.rs` so a Rust arm reads an unread field in a rare state
   (passes evaluated pairs if reads were ignored) -> `ultrastate_reads` refused.
3. `missing-cover-case`: patches `out/lease_core/src/bin/check.rs` so `Cases_<Arm>.v` drops a case -> **Rocq** refuses
   `Cover` probe (`cover1`/`cover2`).
4. `omitted-second-filling`: patches `out/lease_core/src/bin/check.rs` on a non-empty-`U` arm (`Tick` or `Release` in
   `lease`, never `Acquire` whose `U = ∅`) so `Cases_<Arm>.v` omits the second filling (leaves a field un-reset) ->
   **Rocq** refuses `Cover` probe (`cover2`).
5. `admitted-lemma`: adds `rocq/core/hand/Step_closed.v` ending in `Admitted` -> open.
6. `unlisted-axiom`: adds `rocq/core/hand/Step_index.v` using an unlisted axiom -> open.
7. `weaker-hand-lemma`: adds `rocq/core/hand/Step_reads_<Arm>.v` proving a weaker statement -> probe refused.
8. `second-instance`: patches `rocq/core.txt` to declare a second `instance` line -> cannot run. (This is consistent
   with `ARCHITECTURE.md` `C7`'s `same-but-constants`, which compares separate crate instances rather than placing two
   `instance` lines in one `core.txt`.)
9. `violated-assumptions`: patches `rocq/core.txt` with `instance` sizes violating `Assumptions : Prop` -> **Rocq**
   refuses `@Proof.Spec.Assumptions (<instance>)` (proof goal fails, not `vm_compute` returning `false`).
10. `library-edge-mismatch`: patches `out/lease_core/src/ops.rs` so a helper returns the wrong value on `a / 0`,
    `a mod 0`, or negative floored `Z.div`/`Z.modulo` -> **Rocq** refuses `Lib.v` (`vm_compute` mismatch).
11. `tampered-manifest`: patches `out/lease_core/Cargo.toml` (or adds `out/lease_core/build.rs`) to add a dependency,
    a `build.rs` / `build = ...`, or an alternate `[lib] path` -> manifest audit cannot run / refused.

`gate --core --self-test` verifies `lease` passes and all 11 cases match `conformance/refused/rust.txt` 1:1 (list,
folders excluding `lease`, and gate table).

### D6. Reference validation targets

Commit both `conformance/fixtures/rocq/lease/rocq/rocq.receipt.md` and
`conformance/fixtures/rocq/lease/rocq/core.receipt.md` so `Checkout::check` and `make check-receipts` stay green
(`909 + 1 + 20,402 + 67,266 + 12 = 88,590` cases for `lease`; record the exact measured gate-probe lemma count in
Task 4.1 and update `rocq/README.md` if historical `1,177`/`88,858`/`18` differ). Validate `scripts/rocq-gate.sh --core`
end-to-end on `timers`, `counter`, and `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`) in temporary copies /
build directories so no uncommitted `out/<crate>` triggers `checkout_list.rs`'s `out/*/Cargo.toml` check on
`examples/paxos/paxos_single`.

## What is shown, and how

| Statement | How |
|---|---|
| `Cargo.toml` has zero non-optional/dev/build/`[target.*]` dependencies (at most optional `explore`/`ultrastate_sweep`), no build script (`build.rs` or `build = ...`), no `proc-macro`, and standard `src/lib.rs` + `src/bin/check.rs` | Checked directly by `CoreGate`'s manifest audit; `CoreReceipt::compare` also rejects `<crate>/build.rs` and `build = ...` after sealing (closes `core_sha256` blind spot) |
| `Assumptions`, `Step_closed`, `Names.node_eqb`/`node_out_eqb` soundness, `Step_reads_<Arm>`, `Domain_read`, `Step_index`, `key_in` | Proved in Rocq (`UltraStep`) via gate-owned probes at `<instance>` (and generated lemma statements as the contract for `hand/` overrides), checked against `rocq-axioms.txt` |
| Every arm of committed Rust `step` reads only fields in `Step_reads_<Arm>`, and `src/lib.rs` carries `#![forbid(unsafe_code)]` | Re-checked on `src/lib.rs` and its reachable library modules (excluding `src/bin/`) by `ultrastate_reads::CoreSource` + `core_gate/reads.rs` (with 1:1 `snake_case`/`PascalCase` <-> `camelCase` mapping and `#![forbid(unsafe_code)]` check) |
| Generated library helpers agree with Rocq on regular and edge cases (**909** `Lib.v` checks; `916` with `Set`) | Two-step-compiled `src/bin/check.rs` writes `Lib.v` (including all 4 floored-div sign quadrants and zero divisors); **Rocq** verifies `Lib.lib_case_count > 0` and every case via `vm_compute` |
| Committed Rust `step` agrees with `Step` on every `InitNode` and arm case (`cover1` when no unread part has >= 2 values, `cover2` otherwise) | `src/bin/check.rs` writes `Init.v` and chunked `Cases_<Arm>.v`; **Rocq** verifies them via `vm_compute` + `cover1`/`cover2` |
| Planted core errors cannot slip past the gate | Verified by `gate --core --self-test` against all 11 cases in `conformance/refused/rust.txt` using `conformance/fixtures/core/lease/lemmas/` |
| Unchanged cores skip re-verification safely | Sealed by `rocq/core.receipt.md` covering all inputs (including `src/bin/check.rs` via `core_sha256`), `<crate>/build.rs` absence, `rocq/step`, `core/hand`, and `rust.txt` |
| `rustc`, `ultrastate_reads`, Rocq kernel, and the ~300-line `src/bin/check.rs` harness | Trusted: `rust_gen`'s core logic emitter (`lib.rs`, `types.rs`, `ops.rs`, `step.rs`) and lemma proof scripts are **outside** the TCB; what remains trusted is that committed `src/bin/check.rs` faithfully calls `crate::init_node`/`crate::step`/`crate::ops::*` and serializes values to Gallina (sealed by `core_sha256`) |

## Critical review

Evaluated against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Candid assessment / weakness surfaced | Resolution or accepted trade-off |
|---|---|---|
| Precision (zero trust in `hand/` or `Names.v`) | Checking only that `rocq` exits 0 on `lemmas/` would accept weakened statements, `Admitted` proofs, or a tautological `Names.node_eqb` | Gate writes its own probe files at `<instance>` for `Assumptions`, `Step_closed`, `Names` soundness, actual-read-set `Step_reads_<Arm>`, and `Cases`/`Cover`, and keeps generated lemma statements as the contract for `hand/` overrides |
| Accuracy (oracle, counts, & `rustc` invocation) | Misattributing Rocq's oracle role to `check.rs`, carrying stale `1,177`/`88,858` counts, or assuming a single `rustc` call works on multi-file crates misstates reality | `tampered-rust-arm`, `library-edge-mismatch`, and `omitted-second-filling` are rejected by **Rocq**; `lease` uses actual `909` `Lib.v` / `88,590` total counts; `check.rs` compiles in two explicit `rustc` steps (`--crate-type lib` then `--extern`) |
| Depth (two-filling, rare-state reads, `build.rs` blind spot, & identifier mapping) | Single-filling tests miss forgotten resets; pair evaluation misses rare extra reads; `core_sha256` skips `<crate>/build.rs`; `ultrastate_reads` returns Rust `snake_case` names | `omitted-second-filling`, `extra-field-read`, and `tampered-manifest` are planted errors; `CoreReceipt::compare` explicitly checks `<crate>/build.rs` and `build = ...`; `reads.rs` maps `snake_case`/`PascalCase` <-> `camelCase` 1:1 |
| Completeness (sealed receipt inputs, self-test base, & workflow) | Missing `lease/rocq/rocq.receipt.md`, missing `checkout_list.rs` registration, missing `core/lease/lemmas/`, or stale CI paths break `check-receipts` and standalone self-tests | Both `lease` receipts are committed (stripped in `self_test` base copies); `core_receipts()` joins `known`; `conformance/fixtures/core/lease/lemmas/` is committed; `.github/workflows/rocq-proofs.yml` tracks core paths and receipts |
| Logic (`--files DIR` decoupling & stale `rocq.receipt.md`) | Having `CoreGate` invoke `rust_gen` directly breaks standalone `--root` use; gating on `rust_gen --check` contradicts `PROOF_TRANSFER.md` ("a lagging crate keeps its guarantee") | `scripts/rocq-gate.sh` calls `rust_gen --files` and passes `--files DIR` to `gate --core`; `CoreGate` never runs `rust_gen --check` and refuses stale `rocq.receipt.md` |
| Fairness & TCB honesty | Calling `rust_gen` wholly outside the TCB obscures that `src/bin/check.rs` is emitted by `rust_gen` | `lib.rs`, `types.rs`, `ops.rs`, `step.rs` and lemma scripts are outside the TCB; the ~300-line committed `src/bin/check.rs` harness (sealed by `core_sha256`), `rustc`, `ultrastate_reads`, and the Rocq kernel remain honestly inside it |
| Intellectual humility (dependency & CI without `rocq`) | `ultrastate_receipts` currently depends only on `sha2`; `.github/workflows/ci.yml` runs `cargo test --workspace` and `scripts/mutants.sh` without `rocq` | Accepted `syn` transitive graph (`zero tla-tools-*`); all `core_receipt`/`manifest`/`plan`/`reads`/`probe` unit tests stay pure-Rust (no `rocq` required), and Rocq-invoking integration tests skip when pinned `rocq` is absent |

## Risks / Trade-offs

- **Transitive `syn` dependency in `ultrastate_receipts`:** `ultrastate_receipts` currently depends only on `sha2`;
  adding `ultrastate_reads` pulls `syn`, `proc-macro2`, `quote`, and `unicode-ident` into `ultrastate_receipts`'s build
  and `cargo install` graph (still zero `tla-tools-*`, pure Rust). Accepted to avoid duplicating AST read analysis.
- **Trusted `src/bin/check.rs` harness:** while core logic (`lib.rs`, `types.rs`, `ops.rs`, `step.rs`) and lemma proof
  scripts are outside the TCB, the gate trusts that the committed ~300-line `src/bin/check.rs` faithfully calls
  `crate::init_node`/`crate::step`/`crate::ops::*` and serializes values to Gallina. Mitigated by keeping `check.rs`
  small and sealing it via `core_sha256`.
- **Check-binary compile and `vm_compute` time on `paxos_single`:** compiling `src/bin/check.rs` and checking chunked
  `Cases_<Arm>.v` files takes time. -> Skip completely when `rocq/core.receipt.md` is current; validate at
  `mkConstants 3 1 1 false` in temporary directories and run under `Caps` with configurable `--jobs`, `--memory-mb`,
  and `--seconds`.
- **Exact `lease` lemma count:** `lease_core`'s `src/bin/check.rs` produces `909 + 1 + 20,402 + 67,266 + 12 = 88,590`
  cases (not `rocq/README.md`'s historical `88,858`). Record the exact measured gate-probe lemma count in
  `core.receipt.md` during Task 4.1 and update `rocq/README.md` if its historical `1,177`/`88,858`/`18` differ.
