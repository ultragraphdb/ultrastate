## Why

Only single-decree Paxos was proved safe for every size. The specifications of Multi-Paxos, Raft and
Viewstamped Replication were model-checked within bounds: 3 nodes, and at most 2 ballots, terms or views.
So the argument that carries a proof over to the generated Rust lacked its first half for three of the four
examples.

## What Changes

- **Multi-Paxos proved safe** for every number of legislators and every largest ballot, decree and decree
  number: `Consistent`, `OutcomeChosen`, `Ordering` and `OrderingInBallot`.
- **Raft proved safe** for every number of servers and every largest term, log length and command: the
  five properties of the paper's Figure 3, and `AppliedCommitted`.
- **Viewstamped Replication proved safe** for every odd number of replicas and every largest view, log
  length, operation and number of crashes, with a view-number that survives a crash: `CommitInLog`,
  `CommittedAgree`, `CommittedKept` and `CommittedSurvives`.
- **The transfer argument extended:** for each example, the event that stands for a restart and the fields
  a program must store.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `tla_proofs`: the three proofs; assumptions evaluated in a model of each example.

## Impact

- **New files:** `proof/` in `examples/paxos/paxos_multi`, `examples/raft` and `examples/vsr`.
- **The proof gate** finds the new folders by itself, and takes longer.
- **Unchanged:** the specifications, the generator, the generated crates and their receipts.
