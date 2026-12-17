## ADDED Requirements

### Requirement: Specifications beside Raft's core
Raft's duplicate requests, safe reads and handover SHALL each be an example of their own under `examples/raft/`,
beside the core in `examples/raft/raft_core`. Their READMEs SHALL state what each relies on the core for, and what the
calling program must pass on from the core, and when.

#### Scenario: A handover that outlives its term
- **WHEN** `tla-rs` checks `MCRaftTransferClusterBuggy`
- **THEN** `EndsWithItsTerm` fails

#### Scenario: A read without a majority
- **WHEN** `tla-rs` checks `MCRaftReadsClusterBuggy`
- **THEN** `MajorityWasStillThere` fails

#### Scenario: A snapshot without the table of clients
- **WHEN** `tla-rs` checks `MCRaftSessionsClusterBuggy`
- **THEN** `RunsOnce` fails
