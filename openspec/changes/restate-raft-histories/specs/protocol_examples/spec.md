## ADDED Requirements

### Requirement: Raft's histories hold the leaders' logs
`RaftCluster` SHALL keep a history `leaderLog` that holds, for each term, every entry its leader's log has held while it
led, and SHALL compute no history from the network. Whether an entry is committed SHALL be an operator of `leaderLog` and
the network: an entry is committed in a term once a majority, the leader included, holds an entry of that term at or above
it in the leader's log, whether or not the leader learns of it.

Every exploration of a generated Raft cluster SHALL evaluate `ElectionSafety`, `LogMatching`, `LeaderCompleteness`,
`AppliedCommitted` and `StateMachineSafety`, and SHALL fail when the crate lacks one of them.

#### Scenario: A leader that never learns
- **WHEN** a majority acknowledges an entry and its leader restarts before it takes the last acknowledgement
- **THEN** the entry is committed, and `LeaderCompleteness` requires it of every later leader

#### Scenario: The states of the committed model
- **WHEN** the generated cluster of `MCRaftCluster` is explored
- **THEN** it reaches 403,101 states, and the five claims hold in each

#### Scenario: An entry of an earlier term committed by counting
- **WHEN** a copy of the server without the rule of §5.4.2 is explored in `MCRaftClusterTerms1`
- **THEN** `AppliedCommitted` is violated

#### Scenario: A claim the generator does not translate
- **WHEN** a claim is worded so that the generated crate lacks its predicate
- **THEN** the exploration fails and names the claim

### Requirement: Raft over two terms with logs of two entries
Each push SHALL explore `MCRaftClusterTerms` by the covering search, for `ElectionSafety`, `LogMatching`,
`LeaderCompleteness` and `StateMachineSafety`. The README SHALL say that `AppliedCommitted` is not covered there, and that
the result is neither a full exploration nor a proof. The search SHALL be compared with the full exploration on
`MCRaftCluster` and `MCRaftClusterTerms1`.

#### Scenario: The four claims
- **WHEN** the search runs on `MCRaftClusterTerms`
- **THEN** it completes, reports the four claims as covered, and names `AppliedCommitted` as not covered

#### Scenario: The deliberate bug
- **WHEN** the search runs on `MCRaftClusterBuggy`, which has the same bounds
- **THEN** it reports `LeaderCompleteness` violated, with a path

#### Scenario: A declaration that is wrong
- **WHEN** the control leaves out the history `applied`
- **THEN** the comparison with the full exploration fails
