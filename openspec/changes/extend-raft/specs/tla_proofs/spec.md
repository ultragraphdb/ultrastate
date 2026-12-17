## ADDED Requirements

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
