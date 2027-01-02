# ultrastate_receipts Specification

## Purpose
`ultrastate_receipts` reads, writes and compares the receipts and proof records that decide what UltraState checks
again, as a library and a binary that another repository can install from a pinned commit.
## Requirements
### Requirement: One implementation of the record format
`ultrastate_receipts` SHALL read and write the format of every receipt and record: a line
`- <kind> \`<name>\`: \`<value>\`` for each thing the record depends on, and a last line `Content: <sha256>` holding
the SHA-256 of every byte above it. It SHALL compute the SHA-256 of a file over its bytes, and the SHA-256 of a
generated crate's core as `scripts/receipts.py` does today: one line `<sha256>  <path>` for `Cargo.toml` and each file
below `src/` and `tests/`, in path order, each hash over the code below the file's header. It SHALL name the modules of
a specification that a model reaches as the `EXTENDS` and `INSTANCE` lines outside comments, minus the standard modules.

#### Scenario: A record written by the Python
- **WHEN** the crate reads any receipt or record committed before this change
- **THEN** it finds the same named things and the same own hash as `scripts/receipts.py`

#### Scenario: A core hashed
- **WHEN** the crate hashes the committed core of `paxos_single`
- **THEN** the hash equals the one its committed receipt names

### Requirement: Records stay as they are
Moving the logic to Rust SHALL leave every committed receipt and record byte for byte unchanged and current. `write`
SHALL reproduce each committed record exactly from the same inputs.

#### Scenario: The switch
- **WHEN** `make check-receipts` runs after the Python modules are removed
- **THEN** it reports the same status and the same differences for every record as before the change

#### Scenario: A record rewritten
- **WHEN** `write` seals the record of an example from the files the committed record names
- **THEN** the output equals the committed file

### Requirement: The comparison with a checkout
`check` SHALL compare every receipt in `conformance/receipts.tsv`, every proof record, every `rocq/core.receipt.md`,
and every `rocq/cluster.receipt.md` below the root with the checkout, and report each as current, edited, stale or
missing, with what differs and the make target that writes it again (`PROVE_ROCQ`, `"check-rocq-proofs"`, for
`rocq/core.receipt.md` and `rocq/cluster.receipt.md`). `Checkout::list_problems` SHALL include both
`self.core_receipts()` and `self.cluster_receipts()` in `known` so neither is flagged as missing from
`conformance/receipts.tsv`. It SHALL fail on the conditions `make check-receipts` fails on today: an edited record, a
stale or missing receipt that the list marks `fails`, a stale proof, core, or cluster record, or a list that leaves out
or mislabels a receipt. It SHALL run no check, build nothing and read no git history.

`stale` SHALL print one line of JSON for a workflow's matrix, with the choices `stale`, `all`, `proofs`, `rocq`,
`cores`, and `clusters`. `Targets::Cores` and `Targets::Clusters` SHALL report `"check-rocq-proofs"` as their
`"target"` string.

#### Scenario: One core changed
- **WHEN** the code of Raft's committed core changes and `check` runs
- **THEN** it fails, names Raft's receipt and its core, and reports every other receipt as current

#### Scenario: A record edited by hand
- **WHEN** someone changes a count in a committed record and `check` runs
- **THEN** it fails and reports the record as edited

#### Scenario: Nothing to rerun
- **WHEN** every record is current and `stale --targets stale` runs
- **THEN** it prints an empty list and exits 0

#### Scenario: Listing stale core and cluster receipts
- **WHEN** a `rocq/core.receipt.md` or `rocq/cluster.receipt.md` is stale or edited and `stale --targets cores` or `stale --targets clusters` runs
- **THEN** it prints one JSON line listing that receipt with `"target": "check-rocq-proofs"`

### Requirement: A binary for another repository
The crate SHALL build a binary, `ultrastate_receipts`, that installs with `cargo install` from a pinned commit of this
repository. Every command SHALL take `--root`, find specifications by `config.path` below it, and read the receipt list
and the lists of refused errors from that root. It SHALL read the pinned commits of tla-rs and tlapm from the root's
`conformance/pins` where that file exists, else from the places UltraState holds them, and print them with `pins`. A pin
the root does not have SHALL be reported, not fail the comparison.

#### Scenario: Run from another checkout
- **WHEN** the binary runs with `--root` set to a repository that holds one specification with a receipt
- **THEN** it compares that receipt with that repository's files and none of UltraState's

#### Scenario: A repository without a tlapm pin
- **WHEN** the root pins no tlapm and holds no TLAPS proof
- **THEN** `check` reports no proof records and does not fail for the missing pin

#### Scenario: A root that states its pins
- **WHEN** the root holds `conformance/pins` with both commits, and a proof record that names them
- **THEN** `check` compares the record with them and reports it current

### Requirement: Covering exploration records and dedicated refusal list
Covering runs SHALL record their planted negative tests in a dedicated list, `conformance/refused/covering.txt`,
separate from `conformance/refused/checks.txt`. Adding lines to `conformance/refused/covering.txt` SHALL NOT invalidate
existing committed full-exploration receipts.

`ultrastate_receipts` SHALL support `"covered"` exploration records that name the specification inputs, configuration,
`kept`, `visited`, `expanded`, `controls`, `depth`, `preserved`, `not_covered`, `threads`, `symmetry`, certificate
verification status, and the SHA-256 of `conformance/refused/covering.txt`. A `"covered"` record SHALL NOT label
`kept` or `visited` as full reachable `"states"`, and SHALL state that covering does not verify liveness/fairness,
`edges` against `tla-rs`, or shortest counterexamples.

#### Scenario: Existing full receipts remain current
- **WHEN** `conformance/refused/covering.txt` is added or extended while `conformance/refused/checks.txt` is unchanged
- **THEN** `make check-receipts` reports all committed full-exploration receipts as still current

#### Scenario: Covered record differs from a full receipt
- **WHEN** a `"covered"` record is written and checked by `ultrastate_receipts`
- **THEN** it reports `kept`/`visited`/`expanded`/`controls`, names `conformance/refused/covering.txt`, and is stale
  if `covering.txt` or a named specification input changes

#### Scenario: Edited covered record is refused
- **WHEN** a `"covered"` record is edited by hand
- **THEN** `ultrastate_receipts` flags it as edited, matching the sealing rules of existing records

### Requirement: Rocq proof records
A Rocq proof record SHALL name, for the comparison, each proved lemma, the theorem, and (for a `source rocq` folder
with `rocq/Exec.v`) the `executable` claim after the theorem, every file it rests on by SHA-256 (including `Exec.v`),
and SHALL name every file of the shared library by SHA-256, the versions of Rocq and `tla-rs`, the listed axioms and
`conformance/refused/rocq.txt`. It SHALL be sealed like every record. `check` and `stale` SHALL compare it with the checkout
without running Rocq or `tla-rs`. No line SHALL record a failure or a run stopped by a cap.

#### Scenario: A current record
- **WHEN** nothing the record names changed
- **THEN** `check` reports it current

#### Scenario: The shared library changed
- **WHEN** a file of the shared library changes, is added or is removed
- **THEN** `check` reports the record stale and names the file

#### Scenario: No library to compare with
- **WHEN** `check --root` runs on another repository without `--library`
- **THEN** it reports the Rocq record stale and gives this reason

#### Scenario: The list of refused errors is stricter
- **WHEN** `conformance/refused/rocq.txt` gains a line
- **THEN** every Rocq record is stale, and no TLAPS record is

#### Scenario: Hand-written Exec.v changed or newly added
- **WHEN** `rocq/Exec.v` changes or is newly added in a `source rocq` folder whose record lacks or seals an older `executable` claim
- **THEN** `check` reports the record stale and names `Exec.v` (or the missing `executable` claim)

### Requirement: Rocq core receipts
A Rocq core receipt (`rocq/core.receipt.md`) SHALL record `cases` (the sum of Rocq-evaluated `Lib.lib_case_count` +
`length Init.init_cases` + `sum(Cases_<Arm>.cases_<Arm>_count)`), `lemmas` (the exact count of verified gate probe
claims checked by `CoreGate`), `rocq-version`, and SHA-256 of `rocq/core.txt`, `Spec.v` (or `out/Spec.v`), every file
of `rocq/lib/` and `rocq/step/`, the core crate via `core_sha256`, every file of `rocq/core/hand/`, `rocq-axioms.txt`,
and `conformance/refused/rust.txt`, sealed with a trailing `Content: <sha256>` line. `CoreReceipt::of_record` SHALL
discover existing `rocq/core.receipt.md` files only (skipping folders that hold `core.txt` without a receipt). It SHALL
be reported stale if any sealed input changes, if `rocq-version` differs, if `<crate>/build.rs` exists at the crate root
or `Cargo.toml` defines `build = ...` (closing `core_sha256`'s blind spot), or while its sibling
`rocq/rocq.receipt.md` is not current. No line SHALL record a failure or a capped run.

#### Scenario: Current core receipt
- **WHEN** nothing named by `rocq/core.receipt.md` changed and `rocq/rocq.receipt.md` is current
- **THEN** `check` reports `rocq/core.receipt.md` current

#### Scenario: rocq/step or core/hand changed
- **WHEN** a file in `rocq/step/` or `rocq/core/hand/` changes, is added, or is removed
- **THEN** `check` reports `rocq/core.receipt.md` stale and names the changed file

#### Scenario: Generated core crate edited
- **WHEN** a file under `out/<crate>/src/` changes
- **THEN** `check` reports `rocq/core.receipt.md` stale and names the core crate

#### Scenario: Refused list rust.txt strengthened
- **WHEN** `conformance/refused/rust.txt` gains a line
- **THEN** every `rocq/core.receipt.md` is stale, while full-exploration and TLAPS receipts stay current

#### Scenario: Build script added after sealing
- **WHEN** `out/<crate>/build.rs` is added or `Cargo.toml` gains `build = ...` after sealing
- **THEN** `check` reports `rocq/core.receipt.md` stale and names `build.rs`

#### Scenario: Sibling proof record stale
- **WHEN** `rocq/rocq.receipt.md` becomes stale
- **THEN** `check` reports `rocq/core.receipt.md` stale as well

### Requirement: Rocq cluster receipts
A Rocq cluster receipt (`rocq/cluster.receipt.md`) SHALL record `Search` (`full` or `covering`), `Crate`, `Instance`,
`StatesKept`, `StateFiles`, `Successors`, the `Sweep` report without elapsed wall-time, `Conditions` lemma, and the
status of every property in `proof.txt` (`explored` when decided by `<Property>X` under `search full`, `covered by <Lemma>`
when declared `covered` and proved under `search covering`, `not covered` when decided by `<Property>X` in `Exec.v`
but not declared `covered` under `search covering`, or `not explored` only when `<Property>X` is absent from `Exec.v`),
plus `rocq-version` and SHA-256 of `rocq/core.txt`, `rocq/proof.txt`, `Spec.v`/`out/Spec.v`,
`Exec.v`/`out/Exec.v`, every `.v` under `rocq/cluster/hand/`, every `.v` under `rocq/lib/`, `rocq/step/`, and
`rocq/cluster/`, the core crate via `core_sha256`, `rocq-axioms.txt`, and `conformance/refused/cluster.txt`, sealed
with a trailing `Content: <sha256>` line. `ClusterReceipt::of_record` SHALL discover existing
`rocq/cluster.receipt.md` files only. It SHALL be reported stale if any sealed input changes, if `rocq-version`
differs, if `<crate>/build.rs` exists or `Cargo.toml` defines `build = ...`, or while its sibling
`rocq/core.receipt.md` is not current. No line SHALL record a failure or a capped run.

#### Scenario: Current cluster receipt
- **WHEN** nothing named by `rocq/cluster.receipt.md` changed and `rocq/core.receipt.md` is current
- **THEN** `check` reports `rocq/cluster.receipt.md` current

#### Scenario: rocq/cluster or cluster/hand changed
- **WHEN** a file in `rocq/cluster/` or `rocq/cluster/hand/` changes, is added, or is removed
- **THEN** `check` reports `rocq/cluster.receipt.md` stale while `rocq.receipt.md` and `core.receipt.md` stay current

#### Scenario: Refused list cluster.txt strengthened
- **WHEN** `conformance/refused/cluster.txt` gains a line
- **THEN** every `rocq/cluster.receipt.md` is stale, while `core.receipt.md`, `rocq.receipt.md`, full-exploration, and TLAPS receipts stay current

#### Scenario: Generated core crate edited or build.rs added
- **WHEN** a file under `out/<crate>/src/` changes or `out/<crate>/build.rs` is added
- **THEN** `check` reports both `rocq/core.receipt.md` and `rocq/cluster.receipt.md` stale

#### Scenario: Sibling core receipt stale
- **WHEN** `rocq/core.receipt.md` becomes stale
- **THEN** `check` reports `rocq/cluster.receipt.md` stale as well

