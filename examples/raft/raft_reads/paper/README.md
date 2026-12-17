# Raft's safe reads: the source

- The paper: Diego Ongaro and John Ousterhout, *In Search of an Understandable Consensus Algorithm* (extended
  version), 2014, in [`../../raft_core/paper`](../../raft_core/paper/raft.pdf).
- The dissertation: Diego Ongaro, *Consensus: Bridging Theory and Practice*, PhD dissertation, Stanford University,
  2014. It is [published by its author](https://github.com/ongardie/dissertation) and not copied here.

## Sections in scope

| Section | Content |
|---|---|
| Paper, §8 | Read-only operations without writing to the log: the leader needs a committed entry of its term, and must check that it has not been deposed |
| Dissertation, §6.4 | The same in steps: `readIndex`, a round of heartbeats, and when to answer |

Out of scope: leases, which replace the round of messages by a clock (§6.4.1), and reads served by followers (§6.4).

## Claims to prove

| Where | Claim |
|---|---|
| §8: a leader must check whether it has been deposed before it answers | `MajorityWasStillThere`: a majority, the leader included, took the question of a confirmed read while in the leader's term |
| None | `EndsWithItsTerm`: the reads of a leader began in its current term, so a new leader can begin one |
| §8: a read must not return stale data | `ReadsAreFresh`: a confirmed read covers every entry that any leader had committed when it began |

Each is an invariant: the first two of [`../spec/RaftReadsCluster.tla`](../spec/RaftReadsCluster.tla), where the core
may report anything, and the third of [`../spec/RaftReadsFresh.tla`](../spec/RaftReadsFresh.tla), where it keeps its
promises.

## State kept across a crash

None. A restart ends every read under way, and the client asks again.

## The deliberate bug

A leader confirms a read without asking anybody (`Buggy` in [`../spec/RaftReads.tla`](../spec/RaftReads.tla)).
`MajorityWasStillThere` must fail, and does after 23 states; `ReadsAreFresh` fails after 1,147.

## Departures from the source

A departure not listed here is a defect of the model.

| Source | Model | Reason |
|---|---|---|
| The leader exchanges heartbeats with a majority | Messages of their own, `Check` and `Answer`, which carry the term and the number of the read | The core stays as it is. The number tells an answer to this read from one to an earlier read |
| The core's term, role and `commitIndex` | The local event `Raft`, which reports them | The core is specified and proved on its own |
| Any number of reads at once | One after the other; several reads of clients can share one | One round of messages serves all reads that arrived before it |
| Any number of reads in a term | At most `MaxRead`. After that `Ask` changes nothing | A domain is bounded |
| The leader waits until its state machine has applied up to `readIndex` | `index` holds that position; the program waits | The state machine is not part of the model |
| A deposed leader | When the core reports a new term or no leadership, the reads under way are void | Their answers could no longer be trusted |
| A server in an older term | It does not answer a `Check` of another term | Only a server still in the leader's term counts. The core brings it to the new term |
