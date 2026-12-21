## ADDED Requirements

### Requirement: Rocq proof records
A Rocq proof record SHALL name by SHA-256 the modules and configurations of the TLA+ specification, the translation, its
executable form, the cases, the theorem, each proved lemma, every file of the shared library, the listed axioms and
`conformance/refused/rocq.txt`, and SHALL name the versions of Rocq and `tla-rs`. It SHALL be sealed like every record.
`check` and `stale` SHALL compare it with the checkout without running Rocq. No line SHALL record a failure or a run
stopped by a cap.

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
