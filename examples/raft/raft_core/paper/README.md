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
| Figure 3 | The five safety properties                                                                                               |

Out of scope: §5.6 (timing and availability, which is liveness), §6 (cluster membership changes), §7 (log compaction),
§8 (client interaction). The model has no membership change and no snapshot: the set of servers is fixed, and a log
keeps every entry. Two parts of §8 have specifications of their own: duplicate requests in
[`raft_sessions`](../../raft_sessions) and reads without a log entry in [`raft_reads`](../../raft_reads).

## Claims to prove

Figure 3's five properties and one that ties a server's `commitIndex` to them, each a definition in
[`../spec/RaftCluster.tla`](../spec/RaftCluster.tla):

| Where            | Claim                                                                                            | Definition           | Kind                                   |
|------------------|--------------------------------------------------------------------------------------------------|----------------------|----------------------------------------|
| Figure 3, §5.2   | Election Safety: at most one leader is elected in a given term                                   | `ElectionSafety`     | invariant over the history `elected`   |
| Figure 3, §5.3   | Leader Append-Only: a leader never overwrites or deletes entries in its log                      | `LeaderAppendOnly`   | action property `[][...]_vars`         |
| Figure 3, §5.3   | Log Matching: two logs with an entry of the same index and term are identical up to that index   | `LogMatching`        | invariant over the servers' logs       |
| Figure 3, §5.4   | Leader Completeness: an entry committed in a term is in the log of every leader of a higher term | `LeaderCompleteness` | invariant over `leaderLog`, `elected`, the network and the present leaders' logs |
| §5.3, §5.4.2     | A server applies only committed entries                                                          | `AppliedCommitted`   | invariant over `applied`, `leaderLog` and the network |
| Figure 3, §5.4.3 | State Machine Safety: no two servers apply different entries at the same index                  | `StateMachineSafety` | invariant over the history `applied`   |

An entry is committed once the leader of its term has replicated it on a majority, and every entry before it with it
(§5.3). `IsCommitted` holds from the step in which the last server of the majority acknowledges it, whether or not the
leader ever takes the acknowledgement. It is derived from the acknowledgements in the network and from `leaderLog`, which
records every entry that a term's leader held while it led. So `LeaderCompleteness` also covers a leader that has
stepped down or crashed since. `applied` records the entries every
server's `commitIndex` passes.

## State kept across a crash

`currentTerm`, `votedFor` and `log[]`, the persistent state of Figure 2, and the server's identity. A crash, the event
`Restart`, returns the rest to its initial values: the role (follower), `commitIndex`, the votes received, `nextIndex[]`
and `matchIndex[]`.

## The deliberate bug

A server grants its vote to a candidate whose log is less up-to-date than its own, against §5.4.1 (`Buggy` in
[`../spec/RaftServer.tla`](../spec/RaftServer.tla)). Leader Completeness must fail, and the back-to-back run of the
generated code must fail at the first step that shows the bug.

The bug breaks a Figure 3 property only in a second term, whose leader lacks an entry committed in the first. In one
term it adds steps but no states: the only candidate a server can still vote for there is the term's leader, through a
RequestVote sent before the leader's log grew. With 3 servers and logs of 2 entries, the buggy model takes 4,145,455
steps to the correct model's 3,828,559, and both reach the same 403,101 states.

Figure 8's hazard, a leader that commits an entry of an earlier term by counting replicas (§5.4.2), is the other bug of
the paper's kind. It breaks a Figure 3 property only in a fourth term: an entry of term 1 committed in term 3 is lost
when the server holding term 2's entry wins term 4. Those bounds lie past what the checker can explore, so the election
restriction is the deliberate bug. `AppliedCommitted` sees the hazard in two terms: a copy of the server without the
rule violates it in `MCRaftClusterTerms1`, and no other claim.

## Departures from the paper

Every place where the model differs from the paper,
with its reason. A departure not listed here is a defect of the model.

| Paper | Model | Reason |
|-------|-------|--------|
| Terms are unbounded | `Term` is `0..MaxTerm`. A `Timeout` at `MaxTerm` changes nothing | A domain is bounded |
| A log is unbounded | `BSeq(Entry, MaxLog)`. A client's command to a leader whose log holds `MaxLog` entries changes nothing; an AppendEntries whose entries would pass `MaxLog` fails the consistency check | A domain is bounded. The cluster never sends such an AppendEntries: a leader sends only entries of its own log |
| A command for the state machine: any command | `Value` is `0..MaxValue` | A domain is bounded |
| The servers: a fixed set of any size | `Server` is `0..N - 1` | A domain is bounded |
| `votedFor`: null | `Nil`, -1, in `OptServer` | No server id is -1 |
| The server's own id, used as `candidateId` and `leaderId` | A durable field `me` | A node knows its identity; a crash keeps it, though Figure 2 does not list it |
| An RPC and its results | A request message and a response message. Each names its addressee `to`. A response names its sender `from`; AppendEntries's response carries `matchIndex`, the index of the last entry the request covered | A message, unlike an RPC's result, does not say which request it answers or who sent it. The leader needs both to update `nextIndex[]` and `matchIndex[]` |
| Raft retries an RPC that fails (§5.5) | The network keeps every message sent; delivering one again is the retry | The cluster's network loses, duplicates and reorders messages |
| Election timeout and heartbeat timing | A nondeterministic local event, `Timeout`, which a follower or candidate takes at any time | Safety must not depend on timing (§5.6). Any time includes every time a timer allows |
| On conversion to candidate: increment `currentTerm`, vote for self, reset the election timer, send RequestVote to all other servers | One step, `Timeout`, which sends a RequestVote to each other server. No timer | The paper issues the RPCs in parallel. A message never delivered is a lost one |
| RequestVote: a reply to every request | A vote refused at the candidate's own term sends no response; a vote granted, or refused because the request's term is older, does | The refusal could change nothing: its receiver ignores a refused vote, and its term is at least the request's, which the response carries. Leaving it out cuts the same model from 42,489 states to 5,205 |
| Last log index and term of an empty log; `prevLogTerm` of the first entry: not given | 0 for each. `prevLogIndex = 0` passes the consistency check | Terms of entries start at 1, so 0 orders an empty log before every other. Nothing precedes the first entry, so nothing can conflict |
| AppendEntries: `leaderCommit` is the leader's `commitIndex` | The smaller of `commitIndex` and the index of the request's last entry | The receiver uses only `min(leaderCommit, index of last new entry)` (rule 5), so its behaviour is the same; the network holds fewer distinct requests. Ongaro's TLA+ specification [31] sends the same |
| Leaders: send AppendEntries to each server that lags; heartbeats during idle periods; an initial empty AppendEntries upon election | No event of its own. A leader sends AppendEntries to each other server in every step that changes its state: its election (the initial heartbeat), a client's command, and an AppendEntries response. Each carries the entry at `nextIndex[p]` if the log holds one, else none. A heartbeat repeated later is the same message delivered again | A request sent later is the request sent now and delayed by the network, so the servers' behaviours are the same, but for the next row. The network then holds fewer distinct histories: with 3 servers, 1 term and logs of 1 entry the model has 42,489 states instead of 103,515 |
| A heartbeat carries no entries, to a server that lags too (§5.2) | Not modeled: a request to a server that lags carries its next entry. Ongaro's TLA+ specification [31] does the same | The empty request does less than the one modeled: it raises `commitIndex` at most to `prevLogIndex`, up to which the logs agree, and leaves the log alone. A server that lags comes to know of a commit without the next entry only through an empty request sent before the leader had that entry |
| `entries[]`: empty for a heartbeat, "may send more than one for efficiency" | At most one entry, `BSeq(Entry, 1)` | One entry per request replicates any log; more is an optimization |
| Candidates: "if votes received from majority of servers: become leader" | Checked in the step that counts a vote, and in `Timeout` for a cluster of one server | A rule that "triggers independently" fires in the step that enables it; a later separate step adds states and no behaviour |
| Leaders: "if there exists an N such that N > commitIndex, a majority of matchIndex[i] ≥ N, and log[N].term == currentTerm: set commitIndex = N" | Checked in the step that appends a command and in the step that takes a successful AppendEntries response; `commitIndex` becomes the greatest such N; the leader counts itself | Only these two steps change `log` or `matchIndex[]` on a leader. The greatest N commits every smaller one |
| Receiver rule 5: "if leaderCommit > commitIndex, set commitIndex = min(leaderCommit, index of last new entry)" | `commitIndex` becomes the larger of itself and that minimum. Without entries, the index of the last new entry is `prevLogIndex` | Figure 2 has `commitIndex` increase monotonically; a stale AppendEntries with a small `prevLogIndex` would lower it under the literal rule |
| On success: update `nextIndex` and `matchIndex` for the follower | `nextIndex[p]` becomes the response's `matchIndex` + 1; `matchIndex[p]` the larger of itself and the response's | Figure 2 has `matchIndex` increase monotonically; a response delivered late must not lower it |
| On failure: decrement `nextIndex` and retry | `nextIndex[p]` decreases by one, not below 1, on every failure that carries the leader's term, one for a request of an older term or one delivered twice too; the retry is the AppendEntries the leader sends in the same step. A failure carries `matchIndex` 0, which no step reads | `nextIndex` starts at 1. It only selects the entry to send: a needless decrement costs messages, and the consistency check still guards the log |
| A response of an earlier term: not stated | Changes nothing | It answers a request of a term the server no longer leads or stands in |
| A follower redirects a client to the leader (§5.1) | A server that is not leader drops a command; `leaderId` serves only as the address of the response | Client interaction (§8) is out of scope |
| `lastApplied` and the state machine | Not modeled: a server applies an entry when it commits it, and the history `applied` records each | The claims concern which entries are applied, not when |
| The votes a candidate received | `votesGranted`, a set of servers, volatile | Figure 2 counts the votes without naming a variable |
| `nextIndex[]` and `matchIndex[]`: "reinitialized after election" | Also reset, with `votesGranted`, when the server becomes follower (a newer term, AppendEntries from the current leader, a restart); `votesGranted` is also reset on election | They are read only in the role that sets them; the reset keeps a past role's state out of the state space |
| A leader receiving AppendEntries of its own term | Changes nothing | Figure 2 does not say. Election Safety makes it unreachable |
| Leaders respond to the client after the entry is applied | No reply. A client's command is the local event `ClientRequest` | Client interaction (§8) is out of scope |
| Persistent state is updated on stable storage before responding | A step's new state and its messages are one atomic step | A crash between them is a crash before the step |
| A crashed server stops; it restarts later | A crash is the event `Restart`; a server that has crashed and not yet restarted is one that takes no event | The cluster may withhold events from a server for any time |
| Figure 3's histories: "elected", "committed in a given term", "applied" | Three history variables of the cluster: `elected`, each `<<term, server>>` that became leader; `leaderLog`, each `<<leader's term, index, entry's term, command>>` in a leader's log while it led; `applied`, each `<<index, entry's term, command>>` a server applied. "Committed in a given term" is the operator `IsCommitted` over `leaderLog` and the network | A server keeps none of them; the properties speak of them |
