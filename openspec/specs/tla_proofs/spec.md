# tla_proofs Specification

## Purpose
What the TLAPS proofs of the examples establish, how a gate checks them, and what they rest on.
## Requirements
### Requirement: Voting proved safe for every cluster size
A TLAPS proof SHALL establish, for every set of acceptors, every set of quorums that pairwise
intersect, every value and every natural ballot, that each behaviour of `Voting`:
- satisfies `Inv` in every state;
- has at most one chosen value in every state;
- refines `Consensus`, so a chosen value stays chosen.

#### Scenario: The proof is checked
- **WHEN** the proof gate runs on `VotingProof`
- **THEN** TLAPS proves every obligation, with no acceptor count, ballot bound or value set fixed

### Requirement: The Synod cluster proved to refine Voting
A TLAPS proof SHALL establish, for every `N` of at least 1 and all natural `MaxBallot` and
`MaxDecree`, with `Buggy = FALSE`, that each behaviour of `SynodCluster`:
- satisfies `VotingSpec`;
- satisfies `OutcomeChosen` and `Consistent` in every state.

The proof SHALL derive that any two majorities intersect, and SHALL NOT assume it.

#### Scenario: The proof is checked
- **WHEN** the proof gate runs on `SynodProof`
- **THEN** TLAPS proves every obligation with `N`, `MaxBallot` and `MaxDecree` symbolic

#### Scenario: The specification changes
- **WHEN** a change to `SynodPriest` or `SynodCluster` makes a proof step fail
- **THEN** the gate fails and names the module and the step

### Requirement: Proofs apart from the specifications
Proofs SHALL live in `proof/` beside the example's `spec/`, in modules that extend the
specification's own modules. A proof SHALL NOT restate a definition of the specification, and
SHALL NOT require a change to a specification, a vendored module or a generated file.

#### Scenario: Generated files unaffected
- **WHEN** a proof module is added or changed
- **THEN** `make check-generated` passes with no generated file changed

### Requirement: Incomplete proofs refused
The proof gate SHALL fail when a checked module has:
- an obligation that TLAPS does not prove;
- a step whose proof is missing or omitted;
- a citation of a theorem that neither a checked proof module nor TLAPS's library states.

Each case SHALL have a fixture that the gate must refuse.

#### Scenario: An omitted step
- **WHEN** a proof module omits the proof of one step
- **THEN** the gate fails and names the module

#### Scenario: A cited theorem without a proof
- **WHEN** a proof cites `Voting`'s `Invariance`, which `Voting` states without a complete proof
- **THEN** the gate fails and names the theorem

### Requirement: Declared assumptions
A committed list in each `proof/` SHALL name every `ASSUME` and `AXIOM` its proofs rest on, outside TLAPS's
library. The gate SHALL fail on one that the list does not name. `tla-rs` SHALL evaluate the listed
assumptions to true in a model of that example.

#### Scenario: An undeclared assumption
- **WHEN** a proof module adds an `ASSUME` that the list does not name
- **THEN** the gate fails and names the assumption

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

### Requirement: Claims stated with their limits
The README in `proof/` SHALL list each proved theorem, the constants it ranges over, its
assumptions and what is trusted. It SHALL state that the proofs are about the specification, and that
they hold for a generated crate only once its check shows that `step` agrees with `Step` on every node
and event at the crate's size.

#### Scenario: A reader asks about a larger cluster
- **WHEN** a reader looks up whether the Rust is proved for 5 priests
- **THEN** the README says that it is if a crate generated for 5 priests passes its check, and points
  to the argument

### Requirement: The specifications beside Raft's core proved safe for every size
TLAPS proofs SHALL establish, for every `N` of at least 1 and all natural bounds, with `Buggy = FALSE`:
- `RunsOnce`, `SameEffect` and `NothingLost` in every state of `RaftSessionsCluster`;
- `MajorityWasStillThere` and `EndsWithItsTerm` in every state of `RaftReadsCluster`;
- `ReadsAreFresh` in every state of `RaftReadsFresh`;
- `EndsWithItsTerm` and `StandsWhenReady` in every state of `RaftTransferCluster`.

#### Scenario: The proofs are checked
- **WHEN** the proof gate runs on the three examples
- **THEN** TLAPS proves every obligation with all constants symbolic

### Requirement: Raft keeps the promises its reads rely on
A TLAPS proof SHALL establish that what a server of `RaftCluster` reports after each step keeps the promises that
`RaftReadsFresh` states in `Promised`.

#### Scenario: The promises are checked
- **WHEN** the proof gate runs on `RaftPromises`
- **THEN** TLAPS proves `RaftKeepsPromises` with all constants symbolic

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
- **THEN** the gate proves Multi-Paxos's and reports the others as current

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

### Requirement: Multi-Paxos proved safe for every size
A TLAPS proof SHALL establish, for every `N` of at least 1 and all natural `MaxBallot`, `MaxDecree` and
`MaxNumber`, with `Buggy = FALSE`, that each behaviour of `ParliamentCluster` satisfies `Consistent`,
`OutcomeChosen` and `Ordering` in every state, and `OrderingInBallot`.

#### Scenario: The proof is checked
- **WHEN** the proof gate runs on `ParliamentProof`
- **THEN** TLAPS proves every obligation with all four constants symbolic

### Requirement: Raft proved safe for every size
A TLAPS proof SHALL establish, for every `N` of at least 1 and all natural `MaxTerm`, `MaxLog` and
`MaxValue`, with `Buggy = FALSE`, that each behaviour of `RaftCluster` satisfies `ElectionSafety`,
`LogMatching`, `LeaderCompleteness`, `AppliedCommitted` and `StateMachineSafety` in every state, and
`LeaderAppendOnly`.

#### Scenario: The proof is checked
- **WHEN** the proof gate runs on `RaftProof`
- **THEN** TLAPS proves every obligation with all four constants symbolic

### Requirement: Viewstamped Replication proved safe for every size
A TLAPS proof SHALL establish, for every odd `N` and all natural `MaxView`, `MaxLog`, `MaxOp` and
`MaxNonce`, with `DiskView = TRUE` and `Buggy = FALSE`, that each behaviour of `VsrCluster` satisfies
`CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives` in every state.

#### Scenario: The proof is checked
- **WHEN** the proof gate runs on `VsrProof`
- **THEN** TLAPS proves every obligation with `N` and all bounds symbolic

### Requirement: The proof gate on another root
`scripts/proof-gate.py` SHALL take `--root`, whose default is UltraState's root, and check every specification below it
that has a `config.path` and a `proof/` folder, with the same rules as for UltraState's examples. It SHALL plant its
errors from UltraState's fixtures, and SHALL refuse a root whose `conformance/refused/proofs.txt` or pinned tools differ
from its own, before it proves anything.

#### Scenario: A component's proof in another repository
- **WHEN** `proof-gate.py --root <repo>` runs on a repository whose component has a complete proof
- **THEN** the gate passes and names the component

#### Scenario: A root with an older list
- **WHEN** the root's `conformance/refused/proofs.txt` lacks a line that UltraState's holds
- **THEN** the gate names the file, proves nothing and writes no record

