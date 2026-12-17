## ADDED Requirements

### Requirement: A receipt for the scheduled models
The gate SHALL write `conformance/scheduled.receipt.md` with an entry for each scheduled model that passed: the SHA-256
of its row in `expected.tsv` and of each file the model reads, the `tla-rs` version and the SHA-256 of
`conformance/refused/gate.txt`. Its last line SHALL hold the SHA-256 of every byte above that line. It SHALL say that
the `tla-rs` version is the one the repository pins, which the gate does not read from the binary.

An entry is current when the receipt's own SHA-256 matches, each hash is that of the file in the checkout, and the
`tla-rs` version is the pinned one. The nightly run SHALL check the scheduled models without a current entry, and no others.
`conformance/refused/gate.txt` SHALL name each self-test the gate must refuse, and the gate SHALL fail when the two
differ.

#### Scenario: A recorded count changes
- **WHEN** the row `RaftCluster` of `expected.tsv` changes
- **THEN** the nightly run checks `RaftCluster` and no other scheduled model

#### Scenario: Another tla-rs
- **WHEN** the pinned `tla-rs` changes
- **THEN** no entry is current, and the nightly run checks every scheduled model

## MODIFIED Requirements

### Requirement: The conformance gate
A committed table SHALL record TLC's results for each gated model: the verdict, the distinct and
generated counts, the depth and the counterexample length. The gate covers:
- the 15 models of the evaluation (tlaplus/Examples `efba04f`);
- every specification in this repository.

CI SHALL run the gated models against the pinned `tla-rs`, the scheduled ones when their receipt is not current, and
any difference SHALL fail the build. The gate SHALL include a fixture whose recorded result is deliberately wrong, which the
gate must refuse. It SHALL also include `tla-rs`'s deadlock check on at least one model.

#### Scenario: The pinned commit agrees
- **WHEN** the gate runs on the pinned commit
- **THEN** every model's verdict, counts, depth and counterexample length equal TLC's recorded results

#### Scenario: The gate refuses its fixture
- **WHEN** the fixture with a wrong recorded count runs
- **THEN** the gate fails and names the model and the differing count
