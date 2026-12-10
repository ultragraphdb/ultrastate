# Raft: the paper

[`raft.pdf`](raft.pdf): Diego Ongaro and John Ousterhout, *In Search of an Understandable Consensus Algorithm* (extended
version), Stanford University, published 20 May 2014.

## Sections in scope

| Section  | Content                                                                                                                  |
|----------|--------------------------------------------------------------------------------------------------------------------------|
| §5.1     | Raft basics: terms, server states, the RPCs                                                                              |
| §5.2     | Leader election                                                                                                          |
| §5.3     | Log replication                                                                                                          |
| §5.4     | Safety: the election restriction (§5.4.1), committing entries from previous terms (§5.4.2), the safety argument (§5.4.3) |
| §5.5     | Follower and candidate crashes                                                                                           |
| Figure 2 | The state, the RPCs and the rules for servers                                                                            |

Out of scope: §5.6 (timing and availability, which is liveness), §6 (cluster membership changes), §7 (log compaction),
§8 (client interaction).

## Claims to prove

| Where    | Claim                                                                                            |
|----------|--------------------------------------------------------------------------------------------------|
| Figure 3 | Election Safety: at most one leader is elected in a given term                                   |
| Figure 3 | Leader Append-Only: a leader never overwrites or deletes entries in its log                      |
| Figure 3 | Log Matching: two logs with an entry of the same index and term are identical up to that index   |
| Figure 3 | Leader Completeness: an entry committed in a term is in the log of every leader of a higher term |
| Figure 3 | State Machine Safety: no two servers apply different entries at the same index                   |

## State kept across a crash

`currentTerm`, `votedFor` and `log[]`, the persistent state of Figure 2. `commitIndex`, `lastApplied`, `nextIndex[]` and
`matchIndex[]` are lost in a crash.

## The deliberate bug

A server grants its vote to a candidate whose log is less up-to-date than its own, against §5.4.1. The proof must fail,
and the back-to-back run of the
generated code must fail at the first step that shows the bug.

## Departures from the paper

Every place where the model in [`../proof/`](../proof) differs from the paper,
with its reason. A departure not listed here is a defect of the model.

| Paper | Model | Reason |
|-------|-------|--------|
