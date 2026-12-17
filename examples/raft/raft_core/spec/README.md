# The Raft specification

- `RaftServer.tla`: one server of Raft, Figure 2 and §5, written in TLA-core. `Step(s, e)` takes the server's state
  and an event to its next state and the messages it sends, at most one to each other server (`NodeOut`).
  `InitNode(p)` is server `p` at first boot.
- `RaftCluster.tla`: `N` servers and the network between them, which loses, duplicates and reorders messages; a crash
  is the server's `Restart`. Four history variables, `elected`, `inherited`, `committed` and `applied`, record what
  Figure 3's properties speak of. The five properties and `AppliedCommitted` are defined here.
- [`config`](config): the models, each a module and its configuration, all with 3 servers.
- [`lib`](lib): `BoundedSeq`, copied unchanged from `crates/ultrastate_tla/tla/`.

[`../paper/README.md`](../paper/README.md) lists the claims and every departure from the paper.

## The claims

| Figure 3             | Checked as                                                                                                |
|----------------------|-----------------------------------------------------------------------------------------------------------|
| Election Safety      | `ElectionSafety`: no two `<<term, server>>` in `elected` share a term                                     |
| Leader Append-Only   | `LeaderAppendOnly`: `[][LeaderAppendOnlyStep]_vars`, a step that keeps a server leader extends its log   |
| Log Matching         | `LogMatching`: two logs whose entries at index `i` share a term agree on every entry up to `i`           |
| Leader Completeness  | `LeaderCompleteness`: each entry in `committed` is in the log of every leader of a higher term, at its election (`inherited`) and while it leads |
| None (§5.3, §5.4.2)  | `AppliedCommitted`: each entry in `applied` is in `committed`                                             |
| State Machine Safety | `StateMachineSafety`: no two entries in `applied` share an index and differ                              |

`tla-rs` checks all six, and `TypeOK`: the invariants in each state, `LeaderAppendOnly` on each step. It reports a
violation of `LeaderAppendOnly` during the search: a copy in which a leader's log may not grow fails within 60 states.

## The models

| Model                | Terms | Log | Commands | What it is for                                                                        |
|----------------------|------:|----:|---------:|---------------------------------------------------------------------------------------|
| `MCRaftCluster`      |     1 |   2 |        1 | The committed crates and every check of them                                          |
| `MCRaftClusterValues`|     1 |   2 |        2 | Entries of one term that differ, so that Log Matching and State Machine Safety can fail |
| `MCRaftClusterTerms1`|     2 |   1 |        1 | A second leader, so that Leader Completeness can fail                                 |
| `MCRaftClusterTerms` |     2 |   2 |        1 | Two terms and an entry after the first; too large to explore                                                            |
| `MCRaftClusterBuggy` |     2 |   2 |        1 | `Buggy = TRUE`: a server votes for a candidate whose log is less up-to-date than its own (§5.4.1) |
| `MCRaftClusterBuggy1`|     1 |   2 |        1 | The same bug in the bounds of `MCRaftCluster`, for the bug control of its check crate |

The generated cluster, explored in full by the check crate's mode `plain` on 16 threads, 2026-12-16, every claim but
`TypeOK` and `LeaderAppendOnly` evaluated on each state:

| Model                 | Result   | Distinct states | Time |
|-----------------------|----------|----------------:|-----:|
| `MCRaftCluster`       | no error |         403,101 |  1 s |
| `MCRaftClusterValues` | no error |       1,601,781 |  1 s |
| `MCRaftClusterTerms1` | no error |      48,278,483 | 14 s |

`make check-raft-values` and `make check-raft-terms` generate, build and check the crates of the last two.

`MCRaftClusterValues` sees what `MCRaftCluster` cannot: a copy in which a leader overwrites its last entry violates
`LogMatching` and `StateMachineSafety` with two commands, and nothing with one.

## Running

Checked with `tla-rs` at commit `f1f6c66`, on 8 workers, from `config/`:

```sh
tla-rs MCRaftCluster.tla -config MCRaftCluster.cfg --library .. --library ../lib -workers 8
tla-rs MCRaftClusterBuggy.tla -config MCRaftClusterBuggy.cfg --library .. --library ../lib -workers 8
```

| Model                | Result                                   | Distinct states | Depth | Time       | Peak memory |
|----------------------|------------------------------------------|-----------------|-------|------------|-------------|
| `MCRaftCluster`      | no error                                 | 403,101         | 25    | 1 min 22 s | 524 MB      |
| `MCRaftClusterBuggy` | `LeaderCompleteness` violated, 9 states  | 16,318          | 9     | 4 s        | 1.0 GB      |

TLC checks `MCRaftClusterValues` with no error: 1,601,781 distinct states at depth 25, as many as the generated cluster
reaches, in 24 min 49 s on one worker.

In the counterexample, server 0 wins term 1 and takes a command. Server 1 times out into term 2 with an empty log.
Server 2 accepts the entry, which commits it. A server that holds the entry then votes for server 1, against §5.4.1,
and server 1 becomes leader of term 2 without the committed entry.

## The bounds

`MCRaftCluster` has one term, so `LeaderCompleteness` holds there vacuously: no leader has a higher term than a commit.
`MCRaftClusterTerms1` gives it two. That model lies past what `tla-rs` can check, and the generated cluster explores it
in seconds. With two terms and logs of two entries, the exploration reaches 45 GB before it ends. The network keeps
every message sent, so a state also records which requests have been delivered and answered.

No model that is explored in full covers an entry of an earlier term committed through a later one (§5.4.2), or the
repair of a log that differs before its last entry (§5.3): both need two terms and logs of two entries.
[`../paper/TRACEABILITY.md`](../paper/TRACEABILITY.md#findings) lists every such gap.

The history operators `Inherits`, `NewlyCommitted` and `NewlyApplied` keep `tla-rs`'s memory in proportion to its
states. Written as expressions of the action, the same set took 28 KB a state (7.2 GB for 259,223 states) instead of
1.6 KB.
