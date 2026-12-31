## ADDED Requirements

### Requirement: Rocq core receipts
A Rocq core receipt (`rocq/core.receipt.md`) SHALL record the case count, lemma count, `rocq-version`, and SHA-256 of
`rocq/core.txt`, `Spec.v` (or `out/Spec.v`), every file of `rocq/lib/` and `rocq/step/`, the core crate via
`core_sha256`, every file of `rocq/core/hand/`, `rocq-axioms.txt`, and `conformance/refused/rust.txt`, sealed with a
trailing `Content: <sha256>` line. It SHALL be reported stale if any sealed input changes, if `rocq-version` differs,
or while its sibling `rocq/rocq.receipt.md` is not current. No line SHALL record a failure or a capped run.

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

#### Scenario: Sibling proof record stale
- **WHEN** `rocq/rocq.receipt.md` becomes stale
- **THEN** `check` reports `rocq/core.receipt.md` stale as well

## MODIFIED Requirements

### Requirement: The comparison with a checkout
`check` SHALL compare every receipt in `conformance/receipts.tsv`, every proof record, and every `rocq/core.receipt.md`
below the root with the checkout, and report each as current, edited, stale or missing, with what differs and the make
target that writes it again. It SHALL fail on the conditions `make check-receipts` fails on today: an edited record, a
stale or missing receipt that the list marks `fails`, a stale proof or core record, or a list that leaves out or
mislabels a receipt. It SHALL run no check, build nothing and read no git history.

`stale` SHALL print one line of JSON for a workflow's matrix, with the choices `stale`, `all`, `proofs`, `rocq`, and
`cores`.

#### Scenario: One core changed
- **WHEN** the code of Raft's committed core changes and `check` runs
- **THEN** it fails, names Raft's receipt and its core, and reports every other receipt as current

#### Scenario: A record edited by hand
- **WHEN** someone changes a count in a committed record and `check` runs
- **THEN** it fails and reports the record as edited

#### Scenario: Nothing to rerun
- **WHEN** every record is current and `stale --targets stale` runs
- **THEN** it prints an empty list and exits 0

#### Scenario: Listing stale core receipts
- **WHEN** a `rocq/core.receipt.md` is stale or edited and `stale --targets cores` runs
- **THEN** it prints one JSON line listing that core receipt
