# The Viewstamped Replication specification

- `VsrReplica.tla`: one replica of normal operation, view changes and
  recovery, written in TLA-core. `Step(s, e)` takes the replica's state and an
  event to its next state and the messages it sends, at most `N - 1`.
  `InitNode(i)` is replica `i`'s initial state.
- `VsrCluster.tla`: `N` replicas and the network between them, which loses,
  duplicates and reorders messages; a crash is the replica's `Crash` event.
  The history variable `committed` records each position's first committed
  operation and its view. The claims are invariants.
- `MCVsrCluster.tla` and `.cfg`: the model checked, with 3 replicas, views
  0–1, a log of one entry, operations 0–1, and one crash of replica 0.
- `MCVsrClusterLog.tla` and `.cfg`: the same with a log of two entries and no
  crash, so the claims see a prefix longer than one.
- `MCVsrClusterBuggy.tla` and `.cfg`: the model of `MCVsrCluster` with
  `Buggy = TRUE`, where a recovering replica takes part in a view change.
- [`lib`](lib): `BoundedSeq.tla`, copied unchanged from
  `crates/ultrastate_tla/tla/BoundedSeq.tla`.

[`../paper/README.md`](../paper/README.md) lists the claims and every
departure from the paper.

## Results

Checked with `tla-rs` at commit `f1f6c66`, 8 workers, on 2026-12-16, while
other checks shared the machine:

```sh
tla-rs MCVsrCluster.tla -config MCVsrCluster.cfg --library lib -workers 8
tla-rs MCVsrClusterLog.tla -config MCVsrClusterLog.cfg --library lib -workers 8
tla-rs MCVsrClusterBuggy.tla -config MCVsrClusterBuggy.cfg --library lib -workers 8
```

| Model               | Bounds                                     | Distinct states | Depth | Time     | Peak memory | Result                                             |
|---------------------|--------------------------------------------|-----------------|-------|----------|-------------|----------------------------------------------------|
| `MCVsrCluster`      | log 1, replica 0 crashes once              | 456,584         | 30    | 33 s     | 343 MB      | every invariant holds                              |
| `MCVsrClusterLog`   | log 2, no crash                            | 1,381,978       | 30    | 1 min 47 s | 1.12 GB   | every invariant holds                              |
| `MCVsrClusterBuggy` | as `MCVsrCluster`, `Buggy = TRUE`          | 88,623 when it stopped | 12 | 20 s | 163 MB      | `CommittedSurvives` violated by a behaviour of 12 states |

The common bounds are `N = 3`, `MaxView = 1`, `MaxOp = 1` and `MaxNonce = 1`.
Each run holds `TypeOK`, `CommitInLog`, `CommittedAgree`, `CommittedKept` and
`CommittedSurvives`.

## Bounds

With every replica able to crash once and a log of one entry, the check
passed 3 million distinct states without finishing, and a log of two entries
with one crash passed 2.2 million. `Faulty` names the replicas that may
crash, so the crash runs finish within a minute.

The outbox holds `N - 1` messages. `tla-rs` computes every constant
definition when it starts, as TLC does, and at these bounds
`NodeOut == [node : Node, out : BSeq(Message, N)]` holds about 1,500³
sequences: the run exhausted 8 GB before it computed the initial state.
