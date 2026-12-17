## 1. Move the receipts over

- [x] 1.1 Generate the crates of `paxos_single_larger` and `vsr_log` into a temporary folder
- [x] 1.2 Compute each receipt's old hash from its crates, before 2.8 changes them; all seven agreed on 2026-12-17
- [x] 1.3 Confirm that `ultrastate_tla`, `ultrastate_reads` and `ultrastate_sweep` have not changed since `558a6cd`; they
  had not at `6c9e693`
- [x] 1.4 After 2.1, rewrite the sources of those that agree, and add the hash of the text; run no check
- [x] 1.5 Ask before running the checks of any receipt that no longer agrees

## 2. The receipt

- [x] 2.1 `conformance/refused/checks.txt`: a line for each error that a receipt rests on and that the tests of
  `ultrastate_codegen`, `ultrastate_reads`, `ultrastate_tla` or `ultrastate_sweep` plant, the Synod's bug control
  included
- [x] 2.2 Each crate's tests fail when its lines and its planted errors differ
- [x] 2.3 The generator is built with the list and writes its SHA-256 into the check crate. The mode `receipt` takes
  `--refused=<file>` and refuses without it or with another list; `examples.sh`, `example-receipt.py` and the fixture
  tests pass the repository's
- [x] 2.4 The receipt names the specification, the core, the `tla-rs` version and the list's SHA-256
- [x] 2.5 The check crate's hash and the headers' values move to the section "Run"
- [x] 2.6 The receipt ends with the SHA-256 of its own text
- [x] 2.7 Always ignore the test that runs `obligation_steps`, naming the mode
- [x] 2.8 Ask, then generate the check crates again, once, after 2.1 to 2.7 and their lints and tests; confirm that no
  core changed. `gen` checks the obligations, about 13 minutes for Multi-Paxos

## 3. The comparison

- [x] 3.1 `conformance/receipts.tsv`: each receipt, the `make` target that writes it, the one that verifies it if any, and
  whether a stale one fails a push
- [x] 3.2 `scripts/check-receipts.py`: compare each receipt, and name what differs and the command to run
- [x] 3.3 Refuse a receipt or record whose own hash differs or is missing, before any other comparison
- [x] 3.4 Refuse a receipt that the list does not name
- [x] 3.5 Receipts whose crate is not committed
- [x] 3.6 Proof records, proofs without a record, and examples without a proof
- [x] 3.7 Report a crate as proved only over the same specification, with its constants beside the proof's assumptions
- [x] 3.8 Print the stale targets for a workflow, and accept a folder of receipts from the cache
- [x] 3.9 Tests: one for each row of the proposal's table and of D10's, a changed comment, and a file added to and
  removed from `proof/`
- [x] 3.10 `make check-receipts`, and a step in `ci.yml`

## 4. The proofs

- [x] 4.1 A passing proof gate writes `proof/proof.receipt.md`, with the hash of its text; a failing one leaves the old
  record
- [x] 4.2 The gate skips a proof whose record is current; `--all` proves every one, and `--recorded` leaves out those
  without a record
- [x] 4.3 `conformance/refused/proofs.txt`, held to the gate's cases
- [x] 4.4 The record says that its `tla-rs` version is the pin, not a reading of the binary
- [x] 4.5 Tests of all four
- [x] 4.6 Ask, then run the gate once for the records of the four examples; the last run took 13 min 41 s

## 5. The explorations and the gate

- [x] 5.1 `scripts/example-explore.py` writes `out/<name>.exploration.md` after a passing run with `--record`, and says how
  far `step` was compared with `Step`
- [x] 5.2 `scripts/examples.sh` passes `--record` for the five nightly explorations, and not for `election-bug`
- [x] 5.3 `scripts/conformance-gate.py` writes `conformance/scheduled.receipt.md`, says that its `tla-rs` version is the
  pin, and skips its current rows
- [x] 5.4 `conformance/refused/gate.txt`, held to the gate's self-tests
- [x] 5.5 Tests of all four, a failing run that writes nothing included

## 6. The regeneration

- [x] 6.1 `check-generated` replays commands with `--skip_obligations`
- [x] 6.2 Fail on other inputs; report a crate that lags
- [x] 6.3 `ci-multi-paxos` builds the generator and compares a fresh generation, as the other examples do
- [x] 6.4 Tests of all three

## 7. The workflows

- [x] 7.1 `conformance.yml`: a first job compares, and the nightly jobs run its stale receipts' writing targets only. The
  Synod's receipt moves from the job `gate` to the matrix of the others
- [x] 7.2 `proofs.yml`: the same for proofs with a record, by `--recorded`; a push runs it only for a change to the gate or
  its fixtures
- [x] 7.3 Offer each new receipt for download, name it in the summary, and keep it in the cache
- [x] 7.4 An input of the manual run that checks everything again, by the verifying targets where a receipt is current
- [ ] 7.5 Commit the receipts of the first nightly run, then confirm that the next one stops after the comparison
  (deferred on 2026-12-17: it needs two nights of CI)

## 8. The documents

- [x] 8.1 `AGENTS.md`: to close a hole in a check, first plant the error that got through
- [x] 8.2 `docs/PROOF_TRANSFER.md`: what shows that the source is what `gen` wrote, now that a crate may lag; that
  signing is each organization's decision
- [x] 8.3 The text of D12, that comments count, in `README.md`, `examples/README.md` and the README of the election,
  the Synod, Multi-Paxos, Viewstamped Replication and Raft
- [x] 8.4 What the nightly run does, where a document says that it verifies: `conformance/README.md`, the README of each
  `proof/`, and the Synod's `spec/` and `out/` READMEs
