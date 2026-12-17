## ADDED Requirements

### Requirement: A record for every checked proof
A proof gate that passes for an example SHALL write `proof/proof.receipt.md`, which SHALL name:
- the SHA-256 of each `.tla` and `.cfg` file in `proof/` and of `assumptions.txt`;
- the SHA-256 of each module of the specification the proof reaches;
- the `tlapm` version, the `tla-rs` version and the SHA-256 of `conformance/refused/proofs.txt`;
- the modules checked and the number of obligations proved;
- in its last line, the SHA-256 of every byte above that line.

It SHALL say that the `tla-rs` version is the one the repository pins, which the gate does not read from the binary.

A gate that fails for an example SHALL leave its record as it was. The record SHALL name no commit of this
repository.

The record is current when its own SHA-256 matches, each file it names has the hash it names, the list included,
`proof/` holds no other such file, and the two versions are those the repository pins. The gate SHALL prove only the
examples whose record is missing or not current; with `--all` it SHALL prove every one, and with `--recorded` only
those whose record exists and is not current.

The nightly run SHALL pass `--recorded`.

`conformance/refused/proofs.txt` SHALL name each case the gate must refuse. The gate SHALL fail when the list and the
cases differ, or when it accepts one of them.

#### Scenario: A proof changes
- **WHEN** a module in the Synod's `proof/` changes
- **THEN** the Synod's proof record is not current, and the receipts of `paxos_single` and `paxos_single_larger` stay
  current

#### Scenario: A record edited by hand
- **WHEN** someone changes the number of obligations in a committed record
- **THEN** `make check-receipts` fails and reports the record as edited

#### Scenario: A core changes
- **WHEN** a generated core changes and its specification does not
- **THEN** the example's proof record stays current

#### Scenario: A module is added
- **WHEN** `proof/` gains a module that the record does not name
- **THEN** the record is not current

#### Scenario: One proof among several
- **WHEN** the gate runs and only Multi-Paxos's proof has no current record
- **THEN** the gate proves Multi-Paxos's and reports the other three as current

#### Scenario: A night with a proof in progress
- **WHEN** the nightly run starts, and the only proof without a current record has no record
- **THEN** the run proves nothing

### Requirement: A proof is optional
An example MAY have no proof. `make check-receipts` SHALL report:
- an example without `proof/` as having no proof, without failing;
- a `proof/` without a record as a proof not checked, without failing;
- a record that is not current as a failure, naming what differs.

It SHALL report a generated crate as proved only when the crate's receipt and the example's proof record are both
current and name the same SHA-256 for each module of the specification that both name. Beside it, it SHALL print the
crate's constants and the assumptions the proof rests on.

#### Scenario: A minor example
- **WHEN** `examples/book/election` has no `proof/`
- **THEN** `make check-receipts` reports no proof for it, and passes

#### Scenario: A proof for some constants only
- **WHEN** the receipt of `vsr` and the proof's record are both current
- **THEN** `make check-receipts` reports `vsr` as proved, and prints its constants and the proof's assumption that `N`
  is odd

#### Scenario: A proof in progress
- **WHEN** an example's `proof/` holds modules and no record
- **THEN** `make check-receipts` passes and reports the proof as not checked

## MODIFIED Requirements

### Requirement: TLAPS pinned and needed only for proofs
The gate SHALL run one recorded commit of `tlapm` and SHALL fail on another version. It SHALL check
every obligation of each proof it runs anew, under a time and a memory limit. On Apple Silicon, `tlapm` and its
provers SHALL run natively, without Rosetta. Building, generating, testing, model
checking and comparing a proof's record SHALL NOT need TLAPS.

#### Scenario: A machine without TLAPS
- **WHEN** `make build`, `make test` and `make check-receipts` run on a machine without TLAPS
- **THEN** all three run, and only `make check-receipts` reports a proof as checked, from its record

#### Scenario: Apple Silicon without Rosetta
- **WHEN** the gate runs on an Apple Silicon Mac without Rosetta
- **THEN** every prover the proofs use starts and the gate passes

#### Scenario: Another version
- **WHEN** the installed `tlapm` is not the recorded commit
- **THEN** the gate fails, naming both versions
