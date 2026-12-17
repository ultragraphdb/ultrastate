# Raft's handover: the source

- The paper: Diego Ongaro and John Ousterhout, *In Search of an Understandable Consensus Algorithm* (extended
  version), 2014, in [`../../raft_core/paper`](../../raft_core/paper/raft.pdf).
- The dissertation: Diego Ongaro, *Consensus: Bridging Theory and Practice*, PhD dissertation, Stanford University,
  2014. It is [published by its author](https://github.com/ongardie/dissertation) and not copied here.

## Sections in scope

| Section | Content |
|---|---|
| Dissertation, §3.10 | Leadership transfer extension: the steps of the prior leader and of the target, and when to abort |

Out of scope: choosing the target, and the timer behind `Abort`. The paper itself does not describe a handover.

## Claims to prove

| Where | Claim |
|---|---|
| §3.10: the prior leader stops accepting requests, and resumes if the transfer does not complete | `EndsWithItsTerm`: a server with a target leads, and that handover began in its current term |
| §3.10: the target's log matches the leader's before it stands | `StandsWhenReady`: a server told to stand held the log of the leader that hands over to it in this term |

Each is an invariant of [`../spec/RaftTransferCluster.tla`](../spec/RaftTransferCluster.tla). The core may report
anything there, so neither needs a promise of it.

## State kept across a crash

None. A restart forgets the handover.

## The deliberate bug

A handover outlives the term it began in (`Buggy` in [`../spec/RaftTransfer.tla`](../spec/RaftTransfer.tla)), the
cause of the deadlock in HashiCorp Raft. `EndsWithItsTerm` must fail, and does after 46 states, with a counterexample
of three steps: a server leads, begins a handover, and loses the leadership.

## Departures from the source

A departure not listed here is a defect of the model.

| Source | Model | Reason |
|---|---|---|
| The prior leader brings the target's log up to date | The local event `Holds` reports that it is | The core's AppendEntries do it |
| The target starts an election: it increments its term and becomes candidate | `stand` becomes true; the program gives the core the event `Timeout` | The core allows that event at any time, so its proof covers the handover |
| The prior leader resumes if the transfer does not complete within about an election timeout | The local event `Abort`, at any time | Safety must not depend on timing |
| `TimeoutNow` tells the target to stand | It carries the leader's term, and only a server in that term obeys it | A late message must not start an election in a later term |
| A handover that was aborted | A `TimeoutNow` under way may still make the target stand | That costs an election and breaks no claim |
| Terms are unbounded | `Term` is `0..MaxTerm` | A domain is bounded |
