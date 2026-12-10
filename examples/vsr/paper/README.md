# Viewstamped Replication: the paper

[`vr-revisited.pdf`](vr-revisited.pdf): Barbara Liskov and James Cowling, *Viewstamped Replication Revisited*, MIT
Computer Science and Artificial Intelligence Laboratory, 2012.

## Sections in scope

| Section   | Content                                                                                                                        |
|-----------|--------------------------------------------------------------------------------------------------------------------------------|
| §2.1–§2.2 | Assumptions (nodes fail only by crashing; messages may be lost, delayed, reordered or duplicated) and replica groups of 2f + 1 |
| §4.1      | Normal operation                                                                                                               |
| §4.2      | View changes                                                                                                                   |
| §4.3      | Recovery                                                                                                                       |

Out of scope: §4.4 (non-deterministic operations), §4.5 (client recovery), §5 (efficient recovery and state transfer),
§6 (optimizations), §7 (reconfiguration), §8.3; liveness.

## Claims to prove

| Where | Claim                                                                                              |
|-------|----------------------------------------------------------------------------------------------------|
| §8.1  | every committed operation survives into every later view, at the same position in the serial order |
| §8.2  | a replica that recovers rejoins only with a state that keeps §8.1's claim                          |

## State kept across a crash

Nothing. The protocol uses no disk (§1), and a recovering replica restores its state from the others (§4.3).

## The deliberate bug

A recovering replica takes part in a view change or a commit before its recovery completes. The proof must fail, and the
back-to-back run of the
generated code must fail at the first step that shows the bug.

## Departures from the paper

Every place where the model in [`../proof/`](../proof) differs from the paper,
with its reason. A departure not listed here is a defect of the model.

| Paper | Model | Reason |
|-------|-------|--------|
