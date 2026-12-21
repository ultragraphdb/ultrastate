## Why

Receipts and proof records decide what UltraState checks again: a check or proof reruns only when a file it names has
changed. About 1,200 lines of Python under `scripts/` hash those files, write the records and compare them with the
checkout, and only UltraState's own checkout has them. Longshore is to prove its own code, and Rocq proofs are on the way,
which are compute bound: minutes to hours per specification. Both need the same content-addressed records, in a tool
another repository can install and pin, as it pins tla-rs.

## What Changes

- **A new crate, `ultrastate_receipts`,** with a library and a binary of the same name. It holds the record format
  (`- <kind> \`<name>\`: \`<value>\`` lines and a last line `Content: <sha256>` over the bytes above it), the SHA-256 of
  files and of a crate's core, and the comparison of a record with a checkout: current, edited, stale or missing, with
  what differs.
- **Commands of the binary:** `check` compares every receipt and record below `--root` and exits as
  `make check-receipts` does today; `stale` prints what to rerun as JSON for a workflow; `write` seals a record from the
  hashes of the files it names; `rocq-known` and `rocq-record` serve Rocq proofs (below).
- **The Python comparison moves to Rust:** `receipts.py`, `proof_records.py`, `crate_receipts.py` and the comparing part
  of `check-receipts.py` are replaced by calls to the binary. `make check-receipts` keeps its behaviour and output.
  `proof-gate.py` and `example-receipt.py` keep running tlapm, tla-rs and the check crates, and call the binary to write
  their records.
- **Records unchanged:** every committed receipt and record stays byte for byte as it is and stays current. The migration
  is checked by comparing the Python and the Rust answers on the whole repository before the Python is removed.
- **Rocq proof records:** a record holds one entry per proved lemma, the SHA-256 of the lemma's file with the Rocq
  version, and the SHA-256 of every file of the shared Rocq library the lemmas build on. `rocq-known <file>` answers
  whether that exact text, on that exact library, is recorded as proved, so a driver skips it;
  `rocq-record <file>` adds the entry after Rocq accepted the file. Only a proof that Rocq accepted is recorded: a
  failure or a run stopped by a resource cap is never stored.
- **Prerequisite:** the shared Rocq library (constructs, the generic tactic, protocol-family lemmas), extracted from the
  experiment before the Rocq records are built, so that the records cover it from their first entry. A lemma whose
  library changed is never taken as proved: a library change could otherwise pass a lemma unseen.
- **Another repository:** every command takes `--root`; the binary finds specifications by `config.path` below it and
  reads the receipt list and the lists of refused errors from that root. It installs with `cargo install` from a pinned
  commit.

## Capabilities

### New Capabilities
- `ultrastate_receipts`: the record format, the hashes, the comparison of records with a checkout, the commands of the
  binary, Rocq proof records, and use from another repository.

### Modified Capabilities
None. The requirements on receipts in `tla_conformance`, `tla_proofs`, `tla_toolchain` and `protocol_examples` keep their
behaviour; this change replaces the implementation behind them.

## Impact

- New crate `crates/ultrastate_receipts` (library and binary), using the workspace's `sha2`.
- `scripts/`: `receipts.py`, `proof_records.py`, `crate_receipts.py` removed; `check-receipts.py`, `proof-gate.py`,
  `example-receipt.py` call the binary. Python tests of the removed modules move to Rust tests.
- `makefile`: `check-receipts` runs the script, which runs the binary; CI builds the binary first.
- The open change `generate-for-another-repository` gives the Python scripts a `--root`; its task for the receipt and
  proof scripts is served by this change instead, and should be coordinated with whichever lands first.
- The generated check crates write receipts in the same format from their own templates; they are not changed here.
- Longshore: a later change pins the binary and uses it for its own records.
