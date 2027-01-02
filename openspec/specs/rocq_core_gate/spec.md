# rocq_core_gate Specification

## Purpose
TBD - created by archiving change add-rocq-core-gate-and-receipt. Update Purpose after archive.
## Requirements
### Requirement: Gate-owned core equivalence verification
`ultrastate_receipts gate --core <folder> --files <dir> [--rustc PATH]` SHALL skip all work when `rocq/core.receipt.md`
is current, require `--files` unless `--self-test`, accept one folder when `--files` is given, refuse `--only` and
`--cases`, refuse to run while `rocq/rocq.receipt.md` is not current, and refuse any `core.txt` containing a second
`instance` line. `scripts/rocq-gate.sh` SHALL build `-p ultrastate_rust`, honor `ULTRASTATE_RUST_GEN`, query
`stale --targets rocq` first and then `stale --targets cores` and `stale --targets clusters` in no-args mode (proving
specs first and deduplicating folders already handled), run the Rocq, core, and cluster self-tests under
`--self-test`, and run `rust_gen --files` into `target/rocq/<folder>/core/` before invoking `gate --core <folder>
--files <dir>`. `CoreGate` SHALL NOT invoke `rust_gen` directly or gate on `rust_gen --check` (lagging crates keep
their guarantee).

It SHALL audit `out/<crate>/Cargo.toml` and crate root to forbid all non-optional `[dependencies]`, all
`[dev-dependencies]`, `[build-dependencies]`, `[target.*.*dependencies]`, `<crate>/build.rs` or `build = ...`,
`[lib] proc-macro = true`, and non-standard `[lib]`/`[[bin]]` paths (requiring default `src/lib.rs` and **exactly one**
of `src/bin/check.rs` or `src/bin/check/main.rs`, refusing if both or neither exist), allowing at most an optional
`ultrastate_sweep` dependency gated strictly behind `[features] explore` (never enabled by `CoreGate`'s zero-feature
build; accepting `workspace = true`, `path` canonically resolving to `<library_parent>/crates/ultrastate_sweep`, or
`git = "https://github.com/ultragraphdb/ultrastate.git"` paired with a 40-hex `rev`, and refusing `branch`, `tag`,
`package`, `registry`, arbitrary local paths, third-party `git` URLs, or any other optional dependency). Otherwise it SHALL
compile the committed crate into the build folder in two `rustc` steps (reading `edition` from `Cargo.toml`, honoring
`--rustc`, enabling `-C overflow-checks=on` so `-O` does not disable overflow panics, and writing nothing under
`out/<crate>/`):
1. `rustc --edition <ed> --crate-type lib --crate-name <crate> -O -C overflow-checks=on <out_crate>/src/lib.rs -o <build>/lib<crate>.rlib`
2. `rustc --edition <ed> --crate-type bin --extern <crate>=<build>/lib<crate>.rlib -O -C overflow-checks=on <check_entry> -o <build>/check`

It SHALL run `<build>/check` under `Caps` to emit `Lib.v` (covering all 31 library functions including negative
floored `Z.div`/`Z.modulo` and zero divisors; **909** checks for `lease`, `916` with `Set` helpers), `Init.v`, and
per-arm `Cases_<Arm>.v` (plus optional sharded `Cases_<Arm>_<digits>.v` files matching
`^Cases_<Arm>_[1-9][0-9]*\.v$`, compiled in parallel via `rocq dep`, encoding `Set`-typed event arguments with
`UltraState.Finite.mem [...]` and per-shard `Forall` `SubsetOf` proofs closed via `subset_of_ext` in
`rocq/step/Cover.v`) into the build folder; verify via `ultrastate_reads::CoreSource::parse` strictly on
`src/lib.rs` and its reachable library modules (never `src/bin/`), requiring `#![forbid(unsafe_code)]` on `src/lib.rs`
in `core_gate/reads.rs` and mapping Rust `snake_case`/`PascalCase` identifiers 1:1 to Rocq `camelCase` names in
`core_gate/reads.rs` (refusing collisions), that every Rust `step` arm reads only fields in `Step_reads_<Arm>`; print
`Spec.v` declarations via pinned `rocq` (without depending on `ultrastate_rust`); compile `UltraState`, `UltraStep`,
and the lemma files from `--files <dir>` (applying `rocq/core/hand/<File>.v` overrides under the generated statement
from `--files <dir>/lemmas/<File>.v` as the contract); and compile gate-owned probes at `core.txt`'s exact
`<instance>` proving `@Proof.Spec.Assumptions (<instance>)`, `Step_closed`, `Names.node_eqb`/`Names.node_out_eqb`
soundness, `Step_reads_<Arm>` parameterized by the actual Rust read set from `ultrastate_reads`, `Cases.Init.init_ok`,
`Cases.Lib.lib_ok` (plus `Lib.lib_case_count > 0`), and per-arm `Cover_<Arm>` + `cases_check_<Arm>` (`cover1` when no
unread part has >= 2 values such as `lease`'s `Acquire`, `cover2` when at least one unread part has >= 2 values such as
`Tick`/`Release`), with every probe and overridden lemma closed or resting only on axioms listed in `rocq-axioms.txt`.

#### Scenario: lease core passes and writes core.receipt.md
- **WHEN** `scripts/rocq-gate.sh conformance/fixtures/rocq/lease` runs with a current `rocq.receipt.md`
- **THEN** the script generates lemma files into the build folder, invokes `gate --core --files`, verifies the manifest, library reads, all lemmas, and Rocq-checked case files (`Lib.v`, `Init.v`, `Cases_<Arm>.v` and shards), writes `rocq/core.receipt.md`, and exits 0

#### Scenario: Sharded Cases files and Set event args verified
- **WHEN** `CoreGate` verifies `examples/paxos/paxos_single` (`mkConstants 3 1 1 false`)
- **THEN** `CoreGate` accepts `Cases_StartPolling_<digits>.v` shards, compiles them in parallel within the default 4,096 MB memory cap, proves all 14/14 `Cases_*` and `Cover_*` probes including `StartPolling`, and seals `core.receipt.md`

#### Scenario: Pinned UltraState git rev allowed on optional ultrastate_sweep
- **WHEN** `out/<crate>/Cargo.toml` declares optional `ultrastate_sweep` with `git = "https://github.com/ultragraphdb/ultrastate.git"` and a 40-hex `rev` (or `path` resolving canonically to `<library_parent>/crates/ultrastate_sweep`) behind `[features] explore`
- **THEN** `CoreGate`'s manifest audit accepts it, while any `branch`, `tag`, arbitrary local `path`, or non-UltraState `git` URL is refused

#### Scenario: Both check.rs and check/main.rs present refused
- **WHEN** `out/<crate>/` contains both `src/bin/check.rs` and `src/bin/check/main.rs` (or neither)
- **THEN** `CoreGate`'s manifest audit refuses the crate and writes no receipt

#### Scenario: Current core.receipt.md skips execution
- **WHEN** `ultrastate_receipts gate --core <folder> --files <dir>` runs and `rocq/core.receipt.md` is current
- **THEN** no `rustc` or `rocq` process starts and the gate exits 0

#### Scenario: Stale proof record blocks core verification
- **WHEN** `rocq/rocq.receipt.md` is missing, edited, or stale
- **THEN** `CoreGate` refuses to verify the core and exits non-zero without running `src/bin/check.rs`

#### Scenario: Second instance line refused
- **WHEN** `rocq/core.txt` declares two `instance` lines
- **THEN** `CoreGate` refuses to compare the core and exits non-zero

#### Scenario: Tampered Rust arm or library edge mismatch
- **WHEN** a Rust `step` arm returns a wrong value or a helper returns the wrong result for `a / 0`, `a mod 0`, or negative floored `Z.div`/`Z.modulo`
- **THEN** `src/bin/check.rs` writes the wrong output into `Cases_<Arm>.v` or `Lib.v`, **Rocq** rejects the probe via `vm_compute`, and `CoreGate` writes no receipt

#### Scenario: Omitted second filling in Cases_<Arm>.v
- **WHEN** `Cases_<Arm>.v` on a non-empty-`U` arm (`Tick` or `Release` in `lease`) omits the second filling for a key
- **THEN** **Rocq** rejects the `Cover` probe (`cover2`) and `CoreGate` writes no receipt

#### Scenario: Extra field read in Rust arm
- **WHEN** a Rust `step` arm reads a field omitted by `Step_reads_<Arm>` even if evaluated pairs agree
- **THEN** `ultrastate_reads` verification fails and `CoreGate` writes no receipt

#### Scenario: Tampered Cargo.toml manifest
- **WHEN** `out/<crate>/Cargo.toml` adds any non-optional dependency (or any dev, build, `[target.*]`, or non-`ultrastate_sweep` optional dependency), sets `build = ...` or adds `out/<crate>/build.rs`, sets `[lib] proc-macro = true`, or changes `[lib]`/`[[bin]]` paths away from `src/lib.rs` / `src/bin/check.rs` / `src/bin/check/main.rs`
- **THEN** `CoreGate`'s manifest audit refuses the crate and writes no receipt

#### Scenario: Missing #![forbid(unsafe_code)] in src/lib.rs
- **WHEN** `out/<crate>/src/lib.rs` omits `#![forbid(unsafe_code)]`
- **THEN** `core_gate/reads.rs` refuses the crate and writes no receipt

#### Scenario: Violated Assumptions or tautological Names.v
- **WHEN** `core.txt` selects sizes violating `Assumptions : Prop` or `Names.node_eqb` / `Names.node_out_eqb` is not sound
- **THEN** Rocq rejects the gate-owned `@Proof.Spec.Assumptions (<instance>)` or `Names` soundness probe and `CoreGate` writes no receipt

#### Scenario: Admitted, axiomatized, or weakened hand lemma
- **WHEN** a file in `rocq/core/hand/` ends in `Admitted`, rests on an unlisted axiom, or proves a weaker statement
- **THEN** the gate rejects the claim (open or refused) and writes no receipt

### Requirement: Capped execution and build isolation for core checks
`CoreGate` SHALL run every `rocq` and `src/bin/check.rs` job under `Caps` (memory and time limits), leaving no child
process behind when capped or interrupted, writing no compiled or generated lemma files inside source directories, and
supporting `--root DIR`, `--library`, `--files`, and optional `--rustc`.

#### Scenario: Build artifacts stay outside sources
- **WHEN** `CoreGate` finishes verifying a core
- **THEN** neither `rocq/` nor `out/<crate>/` holds compiled Rocq artifacts or generated lemma files

#### Scenario: Running against another root
- **WHEN** `CoreGate` runs with `--root DIR`, `--library <path>`, and `--files <dir>`
- **THEN** it reads and writes `DIR`'s `core.receipt.md` without invoking `rust_gen`, and refuses a `DIR` whose `conformance/refused/rust.txt` differs from the gate's

### Requirement: Core gate self-test and refused-error list
`conformance/refused/rust.txt` SHALL list every planted core error that `CoreGate` must refuse.
`conformance/fixtures/core/lease/lemmas/` SHALL supply the pre-generated self-test lemma base so
`ultrastate_receipts gate --core --self-test` never invokes `rust_gen`. `CoreGate::self_test` SHALL stage a temporary
copy of `lease`, strip any committed `rocq/core.receipt.md` and `rocq/cluster.receipt.md`, install a valid sibling
`rocq/rocq.receipt.md` inside its temp root (never depending on or mutating committed receipts), exclude `lease` from
the 1:1 planted-case folder check, verify that `lease` passes, verify that all 11 planted-error fixtures under
`conformance/fixtures/core/` (`tampered-rust-arm`, `extra-field-read`, `missing-cover-case`, `omitted-second-filling`,
`admitted-lemma`, `unlisted-axiom`, `weaker-hand-lemma`, `second-instance`, `violated-assumptions`,
`library-edge-mismatch`, `tampered-manifest`) end in their exact listed outcomes, and fail on any mismatch between
`rust.txt`, the fixture folders, and the gate table. `RocqGate::self_test::on_fixture` SHALL strip
`rocq/rocq.receipt.md`, `rocq/core.receipt.md`, and `rocq/cluster.receipt.md` when copying fixture bases.

#### Scenario: All planted core errors end as listed
- **WHEN** the core self-test runs
- **THEN** `lease` passes and each of the 11 fixtures under `conformance/fixtures/core/` ends in the exact outcome listed in `conformance/refused/rust.txt`

#### Scenario: Preexisting cluster receipt stripped in fixture copies
- **WHEN** a fixture base holds `rocq/cluster.receipt.md`
- **THEN** both `RocqGate::self_test::on_fixture` and `CoreGate::self_test` strip it before running

#### Scenario: Missing or extra case in rust.txt
- **WHEN** `conformance/refused/rust.txt` disagrees with `conformance/fixtures/core/` or the gate's case table
- **THEN** the self-test fails and names the mismatched case

