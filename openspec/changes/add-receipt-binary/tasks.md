## 1. The crate

- [x] 1.1 `crates/ultrastate_receipts`: library and binary, the workspace's layout (errors, types, utils), `sha2` only
- [x] 1.2 The record format: named lines, the sealing line, edited or not; tests on one committed record of each kind
- [x] 1.3 Hashes: of a file, of a generated crate's core (header stripped, path order); fixtures with the Python's hashes
- [x] 1.4 The module scanner ported from `tla_text.py` with its tests: `EXTENDS` and `INSTANCE` outside comments,
  standard modules left out
- [x] 1.5 Finding specifications by `config.path` below `--root`, the receipt list, the refused lists and the pins

## 2. The comparison

- [x] 2.1 `check`: every receipt of the list and every proof record, status and differences, the same exit conditions
  as `check-receipts.py`
- [x] 2.2 `stale --targets stale|all|proofs` and `adopt FOLDER`
- [x] 2.3 Agreement on the whole repository: the binary's report and the Python's, record by record, including
  planted changes (an edited record, a changed core, a changed configuration, a changed comment)

## 3. Writing records

- [x] 3.1 `write`: hash the named files and seal the record, written whole or not at all
- [x] 3.2 Every committed record reproduced byte for byte from its inputs

## 4. The switch

- [x] 4.1 `check-receipts.py` calls the binary; `make check-receipts` and the nightly workflow keep their names and
  output; CI builds the binary first
- [x] 4.2 `proof-gate.py` and `example-receipt.py` write their records through the binary
- [ ] 4.3 Remove `receipts.py`, `proof_records.py`, `crate_receipts.py`; their tests move to Rust tests
  (`proof_records.py` and `crate_receipts.py` are removed; `receipts.py` stays while `check-generated.py`,
  `conformance-gate.py`, `scheduled_models.py`, `exploration_record.py` and `example-explore.py` import it)
- [x] 4.4 Coordinate with `generate-for-another-repository`: its `--root` task for the receipt and proof scripts is
  served here

## 5. Rocq proof records

Moved to `add-rocq-proof-gate` (its group 1), with the gate that uses them.

## 6. Another repository

- [x] 6.1 A test that installs nothing but runs the binary with `--root` on a scratch repository with one specification
  and one receipt, outside UltraState's tree
- [x] 6.2 `docs/`: installing the binary from a pinned commit and using it in another repository

## 7. Finish

- [x] 7.1 Coverage of the new crate near 100%; `scripts/mutants.sh` on the hashing and the comparison
  (measured: 98.9% of lines by `cargo llvm-cov`, the rest I/O errors of `read_dir` and `create_dir_all` and the
  generic `Command::run`'s other instantiations. Mutated: the hashes, the record, the module scanner and reach, the
  pins, each kind of record's comparison, the list and the report, 596 mutants. A first run, one job, reached 566 and
  left 7 survivors, each now caught by a test or, `Candidate::scheduled -> true`, listed as equivalent in
  `.cargo/mutants.toml`. The full run after them tested 593 of the 596, with `adopt`'s condition dropped: 561 caught,
  32 unviable, none missed or timed out; its other two mutants are caught with the condition back, applied by hand.
  Not mutated: the command line, the binary, `spec_paths`, the JSON quoting, the errors)
- [ ] 7.2 `make format && make fix && make build`; `make test` left to CI
