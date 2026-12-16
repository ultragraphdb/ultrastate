# Viewstamped Replication: the paper

[`vr-revisited.pdf`](vr-revisited.pdf): Barbara Liskov and James Cowling, *Viewstamped Replication Revisited*, MIT
Computer Science and Artificial Intelligence Laboratory, 2012.

## Sections in scope

| Section   | Content                                                                                                                        |
|-----------|--------------------------------------------------------------------------------------------------------------------------------|
| §2.1–§2.2 | Assumptions (nodes fail only by crashing; messages may be lost, delayed, reordered or duplicated) and replica groups of 2f + 1 |
| §4        | The replica's state (Figure 2) and the primary chosen round-robin                                                              |
| §4.1      | Normal operation                                                                                                               |
| §4.2      | View changes                                                                                                                   |
| §4.3      | Recovery, with the nonce fresh by assumption                                                                                   |
| §8.1–§8.2 | Correctness of view changes and of recovery                                                                                    |

Out of scope: clients, the client-table and the up-calls to the service (§2.3, §4.1 steps 1, 2 and the replies), §4.4
(non-deterministic operations), §4.5 (client recovery), §5 (efficient recovery, state transfer, efficient view
changes), §6 (optimizations), §7 (reconfiguration), §8.3; liveness. None of them is cheap: each adds messages or
state the claims do not need.

## Claims to prove

| Where | Claim                                                                                                           | Invariant in `spec/VsrCluster.tla` |
|-------|-----------------------------------------------------------------------------------------------------------------|------------------------------------|
| §8.1  | every committed operation survives into every later view, at the same position in the serial order             | `CommittedSurvives`                |
| §8.1  | no replica commits at a position another operation than the one first committed there, a crash notwithstanding | `CommittedKept`                    |
| §8.1  | two replicas' committed entries agree at every position: the committed log is one prefix                        | `CommittedAgree`                   |
| §8.2  | a replica that recovers rejoins only with a state that keeps §8.1's claims                                      | the three above, over every replica whose status is normal, recovered ones included |

The model adds `TypeOK` and `CommitInLog`, a commit-number that never passes the op-number.

## State kept across a crash

The replica's number, its nonce counter and its view-number. The counter stands for the clock the paper reads a nonce
from (§4.3): the clock survives a crash and only advances. The rest of the state a recovering replica restores from
the others (§4.3).

The paper keeps the view-number in memory only (§1, §4.3), and that loses committed operations: see [the next
section](#why-the-view-number-survives-a-crash). An implementation writes the view-number to disk whenever it grows,
before it sends a message of the new view.

## Why the view-number survives a crash

§8.2 argues that a replica that crashed during a view change "is certain to recover in that view or a later one",
because `f + 1` replicas already know of the view change. Those replicas may crash and recover too, and forget it.
With three replicas, one crash of replica 1, and later one of replica 2, at most one of them down at a time:

1. Replica 1 times out into view 1, sends `StartViewChange` and crashes.
2. Replicas 0 and 2 answer its `Recovery` from view 0. The old `StartViewChange` then takes replica 2 into view 1, and
   it sends `DoViewChange` with an empty log, which stays in the network.
3. Replica 1 recovers in view 0. Replica 2 crashes; replicas 0 and 1 answer its `Recovery` from view 0.
4. Replica 2's old `StartViewChange` takes replica 1 into view 1. With its own `DoViewChange` and replica 2's old one it
   starts view 1 with an empty log.
5. Replica 2 recovers in view 0 and acknowledges an operation of replica 0, which commits it. View 1 lacks it.

Ellis Michael, Dan Ports, Naveen Kr. Sharma and Adriana Szekeres report the flaw in *Recovering Shared Objects Without
Stable Storage* (DISC 2017, §6): the recovering replica may operate in a lower view than one it committed to take part
in. The original protocol does not have it. §8.2 describes what that protocol did, "having replicas write the new view
number to disk before sending the `DoViewChange` messages", as a way to avoid the round of `StartViewChange` messages;
the model keeps the round.

`DiskView = TRUE` is that repair: a crash keeps the view-number, and a recovering replica counts only the responses from
that view or a later one. `DiskView = FALSE` is §4.3 as published. The model
[`MCVsrClusterPaper`](../spec/config/MCVsrClusterPaper.cfg) sets it, and its check must fail.

## The nonce, fresh by assumption

§4.3 needs each `Recovery` message to carry a nonce that no earlier recovery of that replica used, and leaves its
source open: a clock that always advances, or a counter on disk. The model assumes such a source. A crash takes the
next nonce from `1..MaxNonce` and never reuses one; past `MaxNonce` the crash is an outcome of its own, which changes
nothing. A recovering replica accepts only the `RecoveryResponse` messages that carry its current nonce.

## The deliberate bug

A recovering replica takes part in a view change before its recovery completes (`Buggy = TRUE`): it times out, joins
a later view on `StartViewChange` or `DoViewChange`, and accepts `StartView`. §4.3 forbids this. The check must fail,
and the generated code with the bug must disagree with the specification without it.

The model check fails it: replica 0, the primary of view 0, commits an operation with replica 2's `PrepareOk`, and
replica 2 crashes. Replica 1 times out into view 1; replica 2, still recovering and with an empty log, joins it and
sends `DoViewChange`. Replica 1 starts view 1 from the two empty logs, and `CommittedSurvives` fails.

## Departures from the paper

Every place where the model differs from the paper,
with its reason. A departure not listed here is a defect of the model.

| Paper | Model | Reason |
|-------|-------|--------|
| View-numbers are unbounded (§4) | `View` is `0..MaxView`. A `Timeout` at `MaxView` is an outcome of its own, which changes nothing | A domain is bounded |
| A log of any length | `Log` is `BSeq(Op, MaxLog)`. A client request to a primary whose log is full is an outcome of its own, which changes nothing | A domain is bounded |
| An operation is any request a client sends | `Op` is `0..MaxOp`; the request carries only its operation | A domain is bounded; two operations let two primaries assign different ones to a position |
| Replicas numbered from 1 by IP address; the configuration, a sorted array of IP addresses (§4, Figure 2) | `Replica` is `0..N - 1`; no configuration. The primary of view `v` is `v % N` | Round-robin from the first replica, as the paper chooses it; the addresses serve only to number the replicas |
| The op-number, a field of the state (Figure 2) | `Len(log)`. `DoViewChange`, `StartView` and `RecoveryResponse` omit `n`; `Prepare` and `PrepareOk` keep it | The log holds op-number entries, so the two cannot differ |
| Clients, `Request`, `Reply`, the client-table, the up-call that executes an operation (§4.1 steps 1, 2, 5, 7) | A client request is the local event `ClientRequest{op}` at the primary. Executing an operation is advancing the commit-number | Out of scope; the claims concern which operation commits at which position |
| The status `view-change` | `"viewChange"` | The generator names a Rust variant after the string, and a hyphen is not part of a Rust name |
| A message to "all other replicas" | One step sends `N - 1` messages, to `me + 1`, `me + 2`, … modulo `N` | The node does not deliver; the cluster's network will |
| A replica sends `DoViewChange` once `f` `StartViewChange` messages arrived (§4.2 step 2) | A step of its own, the local event `SendDoViewChange`, enabled from then on; repeating it sends the same message | The outbox holds `N - 1` messages: `tla-rs` computes `NodeOut` when it starts, and `BSeq(Message, N)` holds one sequence for each triple of messages, 495³ in the committed model. Repeating stands for re-sending a lost message, which §4.2 leaves out |
| The new primary receives `f + 1` `DoViewChange` messages "(including itself)" | The `f + 1` must include its own, which reaches it through the network | The parenthesis read as a condition |
| The new primary selects among the `f + 1` messages the log with the largest `v'`, among those the largest `n` | It folds each message into the best log so far, the greatest `v'` and the greatest commit-number, and keeps the earlier log on a tie | A tie of `v'` and `n` holds the same log in a correct run: both are prefixes of the log of `v'`'s primary |
| The recovering replica waits for `f + 1` responses, then takes the state of the latest view's primary | It folds each response into the latest view so far and that view's primary's log and commit-number, and completes once it holds `f + 1` responses and the primary's | The same selection, made one response at a time |
| The primary waits for `f` `PrepareOk` messages for an operation (§4.1 step 5) | It keeps the greatest op-number each backup acknowledged, and commits up to the greatest op-number `f` backups acknowledged | A `PrepareOk` for `n` reports that operation `n` "and all earlier ones" prepared |
| The primary sends `Commit` when no new request arrives in time (§4.1 step 6) | The local event `SendCommit`, enabled when the commit-number equals the op-number | The paper's own condition; the timer is the event |
| A backup that learns of a commit waits until it has the request in its log (§4.1 step 7) | It advances its commit-number to the smaller of `k` and its op-number; the message stays in the network for later | A delivery keeps the message, so waiting is a later delivery |
| A `Prepare` for an operation the backup already holds: not stated | Changes nothing, and sends no second `PrepareOk`. A replica that recovered an uncommitted operation never acknowledges it in that view | §4.3 sends no `PrepareOk` after a recovery. The first one stays in the network; a missing one can delay a commit, never falsify one |
| A message from a later view, or a `Prepare` past the next op-number, triggers state transfer (§4.1, §5.2) | Ignored; the message stays in the network | §5.2 is out of scope; the `StartView` of that view stays deliverable |
| A replica notices the need for a view change by its timer (§4.2 step 1) | The local event `Timeout`, enabled for a backup whose status is normal and for any replica whose status is view-change | Backups monitor the primary, and a view change that does not succeed is followed by another |
| On `StartView`, a replica advances its commit-number to `k` (§4.2 step 5) | To the greater of its own and `k`. It sends `PrepareOk` only when the log is longer than that | The commit-number only advances: an executed operation stays executed |
| A replica crashes, then comes back up and sends `Recovery` (§4.3) | One local event, `Crash`, resets every field but the number, the nonce and the view-number, sets the status recovering, and sends `Recovery` to the others | A replica that crashes and never comes back takes no further step, as a slow one does |
| A crash loses the view-number (§1, §4.3) | It survives the crash (`DiskView = TRUE`), and a recovering replica ignores a `RecoveryResponse` from an earlier view | The published recovery loses committed operations; the original protocol wrote the view-number to disk (§8.2). [Why](#why-the-view-number-survives-a-crash) |
| Any `f` replicas may fail, again and again | Only replicas `FirstFaulty` to `LastFaulty` crash, each at most `MaxNonce` times and with no limit on how many are down at once: replicas 1 and 2 in `MCVsrCluster`, replica 0 in `MCVsrClusterViews` | The state space. More than `f` down at once only adds behaviours, and the claims hold in them |
| View changes follow each other without end (§4.2) | One in `MCVsrCluster`, where every `DoViewChange` carries `v' = 0`; two in `MCVsrClusterViews`, where the largest `v'` selects the log and a recovered replica takes part in a later view change | The state space |
| A nonce from a clock or a counter on disk (§4.3) | The field `nonce`, kept across a crash, in `1..MaxNonce`; a `Crash` at `MaxNonce` changes nothing. With `MaxNonce = 1` no response to an earlier recovery exists, and no replica crashes again while it recovers | A domain is bounded |
| A replica may answer `Recovery` again, from a later view (§4.3) | Each response is folded in, a replica's later ones too; the `f + 1` counts different replicas | A replica that answered before it became the primary of the latest view answers again as the primary, and completes the recovery |
| Messages are lost, delayed, reordered, duplicated (§2.1) | `net` keeps every message ever sent; each names its destination `to` | A kept message can be delivered later, again, or never |
| An action not enabled does not happen; the filtering of duplicate messages is left out (§4.2) | Its event changes nothing: view-change messages of an earlier view, or of a view already normal, and a second `DoViewChange` of one replica | A machine handles every event it is given |
| A non-primary's `RecoveryResponse` carries nil for `l`, `n` and `k` | `l = <<>>` and `k = NoCommit` | A sentinel stands for nil |
| The paper keeps no record of past commits | The cluster's history variable `committed`: each position's operation and the view of the replica that first committed it | A replica loses its commits in a crash; §8.1's claim needs them |
