## 1. Move the receipts over

- [ ] 1.1 Generate the crates of `paxos_single_larger` and `vsr_log` into a temporary folder
- [ ] 1.2 Compute each receipt's old hash from its crates, and list the receipts that agree
- [ ] 1.3 Confirm that no hole was closed in `ultrastate_tla`, `ultrastate_reads` or `ultrastate_sweep` since
- [ ] 1.4 After 2.1, rewrite the sources of those that agree, and add the hash of the text; run no check
- [ ] 1.5 Ask before running the checks of any receipt that does not agree, the election's included

## 2. The receipt

- [ ] 2.1 `conformance/refused/checks.txt`: a line for each error planted in the tests of `ultrastate_codegen` and
  `ultrastate_reads`
- [ ] 2.2 Those tests fail when the list and the planted errors differ
- [ ] 2.3 The generator writes the list's SHA-256 into the check crate, which refuses to write a receipt for another list
- [ ] 2.4 The receipt names the specification, the core, the `tla-rs` version and the list's SHA-256
- [ ] 2.5 The check crate's hash and the headers' values move to the section "Run"
- [ ] 2.6 The receipt ends with the SHA-256 of its own text
- [ ] 2.7 Always ignore the test that runs `obligation_steps`, naming the mode
- [ ] 2.8 Generate the check crates again, and confirm that no core changed

## 3. The comparison

- [ ] 3.1 `conformance/receipts.tsv`: each receipt, its `make` target, and whether a stale one fails a push
- [ ] 3.2 `scripts/check-receipts.py`: compare each receipt, and name what differs and the command to run
- [ ] 3.3 Refuse a receipt or record whose own hash differs or is missing, before any other comparison
- [ ] 3.4 Refuse a receipt that the list does not name
- [ ] 3.5 Receipts whose crate is not committed
- [ ] 3.6 Proof records, proofs without a record, and examples without a proof
- [ ] 3.7 Report a crate as proved only over the same specification, with its constants beside the proof's assumptions
- [ ] 3.8 Print the stale targets for a workflow, and accept a folder of receipts from the cache
- [ ] 3.9 Tests: one for each row of the proposal's table and of D10's, a changed comment, and a file added to and
  removed from `proof/`
- [ ] 3.10 `make check-receipts`, and a step in `ci.yml`

## 4. The proofs

- [ ] 4.1 A passing proof gate writes `proof/proof.receipt.md`, with the hash of its text; a failing one leaves the old
  record
- [ ] 4.2 The gate skips a proof whose record is current; `--all` proves every one
- [ ] 4.3 `conformance/refused/proofs.txt`, held to the gate's cases
- [ ] 4.4 Tests of all three
- [ ] 4.5 Ask, then run the gate once for the records of the four examples; the last run took 13 min 41 s

## 5. The explorations and the gate

- [ ] 5.1 `scripts/example-explore.py` writes `out/<name>.exploration.md` after a passing run
- [ ] 5.2 `scripts/conformance-gate.py` writes `conformance/scheduled.receipt.md`, and skips its current rows
- [ ] 5.3 `conformance/refused/gate.txt`, held to the gate's self-tests
- [ ] 5.4 Tests of all three, a failing run that writes nothing included

## 6. The regeneration

- [ ] 6.1 `check-generated` replays commands with `--skip_obligations`
- [ ] 6.2 Fail on other inputs; report a crate that lags
- [ ] 6.3 Tests of both

## 7. The workflows

- [ ] 7.1 `conformance.yml`: a first job compares, and the nightly jobs run its stale targets only
- [ ] 7.2 `proofs.yml`: the same for proofs with a record; a push runs it only for a change to the gate or its fixtures
- [ ] 7.3 Offer each new receipt for download, name it in the summary, and keep it in the cache
- [ ] 7.4 An input of the manual run that checks everything again
- [ ] 7.5 Commit the receipts of the first nightly run, then confirm that the next one stops after the comparison

## 8. The documents

- [ ] 8.1 `AGENTS.md`: to close a hole in a check, first plant the error that got through
- [ ] 8.2 `docs/PROOF_TRANSFER.md`: what shows that the source is what `gen` wrote, now that a crate may lag; that
  signing is each organization's decision
- [ ] 8.3 The text of D12, that comments count, in `README.md`, `examples/README.md` and the README of the election,
  the Synod, Multi-Paxos, Viewstamped Replication and Raft
- [ ] 8.4 What the nightly run does, where a document says that it verifies: `conformance/README.md`, the README of each
  `proof/`, and the Synod's `spec/` and `out/` READMEs
