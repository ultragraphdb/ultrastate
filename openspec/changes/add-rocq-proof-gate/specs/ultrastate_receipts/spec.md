## ADDED Requirements

### Requirement: Rocq proof records
A Rocq proof record SHALL name, for the comparison, each proved lemma and the theorem, every file it rests on by SHA-256,
those of the shared library among them, and SHALL name the versions of Rocq and `tla-rs`, the listed axioms and
`conformance/refused/rocq.txt`. It SHALL be sealed like every record. `check` and `stale` SHALL compare it with the checkout
without running Rocq or `tla-rs`. No line SHALL record a failure or a run stopped by a cap.

#### Scenario: A current record
- **WHEN** nothing the record names changed
- **THEN** `check` reports it current

#### Scenario: The shared library changed
- **WHEN** a file of the shared library that a lemma rests on changes or is removed
- **THEN** `check` reports the record stale and names the file

#### Scenario: No library to compare with
- **WHEN** `check --root` runs on another repository without `--library`
- **THEN** it reports the Rocq record stale and gives this reason

#### Scenario: The list of refused errors is stricter
- **WHEN** `conformance/refused/rocq.txt` gains a line
- **THEN** every Rocq record is stale, and no TLAPS record is
