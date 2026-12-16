# The Viewstamped Replication specification

- `VsrReplica.tla`: one replica of normal operation, view changes and
  recovery, written in TLA-core. `Step(s, e)` takes the replica's state and an
  event to its next state and the messages it sends, at most `N - 1`.
  `InitNode(i)` is replica `i`'s initial state.
- `VsrCluster.tla`: `N` replicas and the network between them, which loses,
  duplicates and reorders messages; a crash is the replica's `Crash` event.
  The history variable `committed` records each position's first committed
  operation and its view. The claims are invariants.
- [`config`](config): the models.
- [`lib`](lib): `BoundedSeq.tla`, copied unchanged from
  `crates/ultrastate_tla/tla/BoundedSeq.tla`.

[`../paper/README.md`](../paper/README.md) lists the claims and every
departure from the paper.

## Models

Each model is a module and a configuration of the same name. All have
`N = 3`, `MaxOp = 1` and `MaxNonce = 1`, so a replica crashes at most once.

| Model               | Views | Log | Replicas that may crash | `DiskView` | `Buggy` | Must    |
|---------------------|-------|-----|-------------------------|------------|---------|---------|
| `MCVsrCluster`      | 0–1   | 1   | 1 and 2                 | `TRUE`     | `FALSE` | pass    |
| `MCVsrClusterLog`   | 0–1   | 2   | none                    | `TRUE`     | `FALSE` | pass    |
| `MCVsrClusterViews` | 0–2   | 1   | 0                       | `TRUE`     | `FALSE` | pass    |
| `MCVsrClusterBuggy` | 0–1   | 1   | 1 and 2                 | `TRUE`     | `TRUE`  | fail    |
| `MCVsrClusterPaper` | 0–1   | 1   | 1 and 2                 | `FALSE`    | `FALSE` | fail    |

- `MCVsrCluster` is the model the committed crates are generated from.
- `MCVsrClusterLog` lets the claims see a prefix longer than one.
- `MCVsrClusterViews` lets a recovered replica take part in a later view
  change, and the largest `v'` select the log.
- `MCVsrClusterBuggy` is the bug control: a recovering replica takes part in a
  view change.
- `MCVsrClusterPaper` is recovery as the paper publishes it, where a crash
  loses the view-number: see
  [why the view-number survives a crash](../paper/README.md#why-the-view-number-survives-a-crash).

The repair is exercised within these limits:

- In `MCVsrCluster`, replica 1 cannot recover once it has crashed in view 1: it
  waits for a response of that view's primary, itself, and there is no later
  view. Replica 2 can recover into view 1, the last one.
- `MCVsrClusterViews` has a view change after a recovery, but one crash: with
  `DiskView = FALSE` it passes too. The flaw needs crashes of two replicas.
- No model has both. With views 0–2, crashes of replicas 1 and 2 and one
  operation, the exploration had not ended after 70 s at 34 GB.
- No replica crashes a second time.

`FirstFaulty` and `LastFaulty` name the first and the last replica that may
crash; none may when the first is the greater. They bound the state space, as
do the one-entry logs wherever a replica crashes.

## Results

Each run checks `TypeOK`, `CommitInLog`, `CommittedAgree`, `CommittedKept` and
`CommittedSurvives`, except that the exploration of the generated cluster
leaves out `TypeOK`.

### The generated cluster

The crates `gen` writes for each model, explored to the last state by the mode
`plain` of their check binary, with 10 threads on a 16-core Apple Silicon
machine, 2026-12-16:

| Model               | States      | Time   | Peak memory | Result                                                                            |
|---------------------|------------:|-------:|------------:|-----------------------------------------------------------------------------------|
| `MCVsrCluster`      | 18,182,118  | 17 s   | 1.2 GB      | every claim holds                                                                 |
| `MCVsrClusterLog`   | 1,381,978   | 1 s    | 0.2 GB      | every claim holds                                                                 |
| `MCVsrClusterViews` | 115,291,260 | 53 s   | 6.8 GB      | every claim holds                                                                 |
| `MCVsrClusterBuggy` | 117,409,340 | 2 min 13 s | 6.0 GB  | `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives` violated |
| `MCVsrClusterPaper` | 60,273,512  | 1 min 12 s | 2.5 GB  | the same four violated                                                            |

### The specification

Model-checked with `tla-rs` at commit `f1f6c66`, 2026-12-16, from `config/`:

```sh
tla-rs MCVsrClusterLog.tla -config MCVsrClusterLog.cfg --library .. --library ../lib -workers 8
tla-rs MCVsrClusterBuggy.tla -config MCVsrClusterBuggy.cfg --library .. --library ../lib -workers 1
```

| Model               | Distinct states          | Depth | Time       | Peak memory | Result                                                   |
|---------------------|-------------------------:|------:|-----------:|------------:|----------------------------------------------------------|
| `MCVsrCluster`      | 18,182,118               | 41    | 13 min 5 s | not measured alone | every invariant holds; run by `make receipt-vsr` on 16 workers |
| `MCVsrClusterLog`   | 1,381,978                | 30    | 1 min 20 s | 1.1 GB      | every invariant holds                                    |
| `MCVsrClusterBuggy` | 312,498 when it stopped  | 12    | 37 s       | 0.3 GB      | `CommittedSurvives` violated by a behaviour of 12 states |

`tla-rs` has not checked the other two to a verdict. On `MCVsrClusterPaper`
it was stopped after 3 minutes and 1.2 million distinct states, before it
reached a violation; the exploration above finds it.

## The outbox

The outbox holds `N - 1` messages. `tla-rs` computes every constant definition
when it starts, as TLC does, and `BSeq(Message, N)` would hold a sequence for
each triple of the 495 messages of `MCVsrCluster`: 121 million.
