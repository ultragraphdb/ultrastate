## 1. The crate

- [ ] 1.1 `crates/ultrastate_receipts`: library and binary, the workspace's layout (errors, types, utils), `sha2` only
- [ ] 1.2 The record format: named lines, the sealing line, edited or not; tests on one committed record of each kind
- [ ] 1.3 Hashes: of a file, of a generated crate's core (header stripped, path order); fixtures with the Python's hashes
- [ ] 1.4 The module scanner ported from `tla_text.py` with its tests: `EXTENDS` and `INSTANCE` outside comments,
  standard modules left out
- [ ] 1.5 Finding specifications by `config.path` below `--root`, the receipt list, the refused lists and the pins

## 2. The comparison

- [ ] 2.1 `check`: every receipt of the list and every proof record, status and differences, the same exit conditions
  as `check-receipts.py`
- [ ] 2.2 `stale --targets stale|all|proofs` and `adopt FOLDER`
- [ ] 2.3 Agreement on the whole repository: the binary's report and the Python's, record by record, including
  planted changes (an edited record, a changed core, a changed configuration, a changed comment)

## 3. Writing records

- [ ] 3.1 `write`: hash the named files and seal the record, written whole or not at all
- [ ] 3.2 Every committed record reproduced byte for byte from its inputs

## 4. The switch

- [ ] 4.1 `check-receipts.py` calls the binary; `make check-receipts` and the nightly workflow keep their names and
  output; CI builds the binary first
- [ ] 4.2 `proof-gate.py` and `example-receipt.py` write their records through the binary
- [ ] 4.3 Remove `receipts.py`, `proof_records.py`, `crate_receipts.py`; their tests move to Rust tests
- [ ] 4.4 Coordinate with `generate-for-another-repository`: its `--root` task for the receipt and proof scripts is
  served here

## 5. Rocq proof records

- [ ] 5.0 Prerequisite: the shared Rocq library is extracted from `experiments/rocq/` and has its place in the repository
- [ ] 5.1 The Rocq record: one line per lemma file, one per shared library file, the Rocq version, the refused proofs
  list, sealed
- [ ] 5.2 `rocq-known FILE` and `rocq-record FILE`, dropping lines of lemma files that no longer exist
- [ ] 5.3 Tests: an unchanged lemma known, a changed tactic makes every lemma new, a changed, added or removed library
  file makes every lemma new, another Rocq version, a stricter proofs list, nothing recorded for a failed or capped
  compile

## 6. Another repository

- [ ] 6.1 A test that installs nothing but runs the binary with `--root` on a scratch repository with one specification
  and one receipt, outside UltraState's tree
- [ ] 6.2 `docs/`: installing the binary from a pinned commit and using it in another repository

## 7. Finish

- [ ] 7.1 Coverage of the new crate near 100%; `scripts/mutants.sh` on the hashing and the comparison
- [ ] 7.2 `make format && make fix && make build`; `make test` left to CI
