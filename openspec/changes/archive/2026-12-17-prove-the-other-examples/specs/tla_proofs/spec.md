## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Declared assumptions
A committed list in each `proof/` SHALL name every `ASSUME` and `AXIOM` its proofs rest on, outside TLAPS's
library. The gate SHALL fail on one that the list does not name. `tla-rs` SHALL evaluate the listed
assumptions to true in a model of that example.

#### Scenario: An undeclared assumption
- **WHEN** a proof module adds an `ASSUME` that the list does not name
- **THEN** the gate fails and names the assumption
