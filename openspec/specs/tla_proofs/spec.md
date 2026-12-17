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
A committed list SHALL name every `ASSUME` and `AXIOM` the proofs rest on, outside TLAPS's
library. The gate SHALL fail on one that the list does not name. `tla-rs` SHALL evaluate the listed
assumptions to true in the Synod model.

#### Scenario: An undeclared assumption
- **WHEN** a proof module adds an `ASSUME` that the list does not name
- **THEN** the gate fails and names the assumption

### Requirement: TLAPS pinned and needed only for proofs
The gate SHALL run one recorded commit of `tlapm` and SHALL fail on another version. It SHALL check
every obligation anew, under a time and a memory limit. On Apple Silicon, `tlapm` and its provers
SHALL run natively, without Rosetta. Building, generating, testing and model
checking SHALL NOT need TLAPS.

#### Scenario: A machine without TLAPS
- **WHEN** `make build` and `make test` run on a machine without TLAPS
- **THEN** both run as before, and neither reports a proof as checked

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

