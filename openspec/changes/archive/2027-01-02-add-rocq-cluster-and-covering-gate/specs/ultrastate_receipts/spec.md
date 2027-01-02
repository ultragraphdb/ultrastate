## MODIFIED Requirements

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

## ADDED Requirements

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
