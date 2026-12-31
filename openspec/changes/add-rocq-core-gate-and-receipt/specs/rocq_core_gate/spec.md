## ADDED Requirements

### Requirement: Gate-owned core equivalence verification
`ultrastate_receipts gate --core <folder> --files <dir>` SHALL skip all work when `rocq/core.receipt.md` is current
(with optional `--rustc`, and invoked by `scripts/rocq-gate.sh <folder>` after `rust_gen --files` when `rocq/core.txt`
is present), refuse to run while `rocq/rocq.receipt.md` is not current, and refuse any `core.txt` containing a second
`instance` line. It SHALL NOT invoke `rust_gen` directly or gate on `rust_gen --check` (lagging crates keep their
guarantee). It SHALL audit `out/<crate>/Cargo.toml` to require zero `[dependencies]`, no build script (`build.rs` or
`build = ...`), and the standard `src/lib.rs` library root. Otherwise it SHALL compile and run the committed crate's
`src/bin/check.rs` under `Caps` to emit chunked `Lib.v` (covering all 31 library functions including negative floored
`Z.div`/`Z.modulo` and zero divisors; `1,177` reference count), `Init.v`, and per-arm `Cases_<Arm>.v` (distinct from
`lemmas/Cover_<Arm>.v`, with <= `4,096`-case chunks, concatenated `cases_<Arm>`, and per-chunk `vm_compute` check
lemmas) into the build folder; verify via `ultrastate_reads::CoreSource::parse` strictly on `src/lib.rs` and its
reachable library modules (never `src/bin/`) that every Rust `step` arm reads only fields in `Step_reads_<Arm>`; compile
`UltraState`, `UltraStep`, and the lemma files from `--files <dir>` (applying `rocq/core/hand/<File>.v` overrides);
and use Rocq (`vm_compute` + `cover1` when no unread part has >= 2 values such as `lease`'s `Acquire`, `cover2` when at
least one unread part has >= 2 values such as `Tick`/`Release`) inside gate-owned probe statements to verify `Lib.v`,
`Init.v`, `Step_reads_<Arm>`, `Step_closed`, `Domain_read`, `Step_index`, `key_in`, and `Cover_<Arm>` (over
`Cases_<Arm>.cases_<Arm>`), closed or resting only on axioms listed in `rocq-axioms.txt`.

#### Scenario: lease core passes and writes core.receipt.md
- **WHEN** `scripts/rocq-gate.sh conformance/fixtures/rocq/lease` runs with a current `rocq.receipt.md`
- **THEN** the script generates lemma files into the build folder, invokes `gate --core --files`, verifies the manifest, library reads, all lemmas, and Rocq-checked case files (`Lib.v`, `Init.v`, `Cases_<Arm>.v`), writes `rocq/core.receipt.md`, and exits 0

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
- **WHEN** `out/<crate>/Cargo.toml` adds a dependency, defines a `build.rs` / `build = ...`, or changes `[lib] path` away from `src/lib.rs`
- **THEN** `CoreGate`'s manifest audit refuses the crate and writes no receipt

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
`conformance/refused/rust.txt` SHALL list every planted core error that `CoreGate` must refuse. The core self-test
SHALL verify that `lease` passes and that all 11 planted-error fixtures under `conformance/fixtures/core/`
(`tampered-rust-arm`, `extra-field-read`, `missing-cover-case`, `omitted-second-filling`, `admitted-lemma`,
`unlisted-axiom`, `weaker-hand-lemma`, `second-instance`, `violated-assumptions`, `library-edge-mismatch`,
`tampered-manifest`) end in their exact listed outcomes, and SHALL fail on any mismatch between `rust.txt`, the
fixture folders, and the gate table.

#### Scenario: All planted core errors end as listed
- **WHEN** the core self-test runs
- **THEN** `lease` passes and each of the 11 fixtures under `conformance/fixtures/core/` ends in the exact outcome listed in `conformance/refused/rust.txt`

#### Scenario: Missing or extra case in rust.txt
- **WHEN** `conformance/refused/rust.txt` disagrees with `conformance/fixtures/core/` or the gate's case table
- **THEN** the self-test fails and names the mismatched case
