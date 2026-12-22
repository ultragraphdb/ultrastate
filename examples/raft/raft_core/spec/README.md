# The Raft specification

- `RaftServer.tla`: one server of Raft, Figure 2 and §5, written in TLA-core. `Step(s, e)` takes the server's state
  and an event to its next state and the messages it sends, at most one to each other server (`NodeOut`).
  `InitNode(p)` is server `p` at first boot.
- `RaftCluster.tla`: `N` servers and the network between them, which loses, duplicates and reorders messages; a crash
  is the server's `Restart`. Three history variables, `elected`, `leaderLog` and `applied`, record what Figure 3's
  properties speak of. Which entries are committed is not stored: `IsCommitted` derives it from `leaderLog` and the
  acknowledgements in the network. The five properties and `AppliedCommitted` are defined here.
- [`config`](config): the models, each a module and its configuration, all with 3 servers.
- [`lib`](lib): `BoundedSeq`, copied unchanged from `crates/ultrastate_tla/tla/`.

[`../paper/README.md`](../paper/README.md) lists the claims and every departure from the paper.

## The claims

| Figure 3             | Checked as                                                                                                |
|----------------------|-----------------------------------------------------------------------------------------------------------|
| Election Safety      | `ElectionSafety`: no two `<<term, server>>` in `elected` share a term                                     |
| Leader Append-Only   | `LeaderAppendOnly`: `[][LeaderAppendOnlyStep]_vars`, a step that keeps a server leader extends its log   |
| Log Matching         | `LogMatching`: two logs whose entries at index `i` share a term agree on every entry up to `i`           |
| Leader Completeness  | `LeaderCompleteness`: each committed entry is in the log of every leader of a higher term: in `leaderLog` for each leader elected, and in the server's log while it leads |
| None (§5.3, §5.4.2)  | `AppliedCommitted`: each entry in `applied` is committed                                                  |
| State Machine Safety | `StateMachineSafety`: no two entries in `applied` share an index and differ                              |

`tla-rs` checks all six, and `TypeOK`: the invariants in each state, `LeaderAppendOnly` on each step. It reports a
violation of `LeaderAppendOnly` during the search: a copy in which a leader's log may not grow fails within 60 states.

## The models

| Model                | Terms | Log | Commands | What it is for                                                                        |
|----------------------|------:|----:|---------:|---------------------------------------------------------------------------------------|
| `MCRaftCluster`      |     1 |   2 |        1 | The committed crates and every check of them                                          |
| `MCRaftClusterValues`|     1 |   2 |        2 | Entries of one term that differ, so that Log Matching and State Machine Safety can fail |
| `MCRaftClusterTerms1`|     2 |   1 |        1 | A second leader, so that Leader Completeness can fail                                 |
| `MCRaftClusterTerms` |     2 |   2 |        1 | Two terms and an entry after the first; explored by the covering search below |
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

## The covering search

`net` only grows, and more messages never take a step away. So of two states that differ only in `net`, the one with
more messages can do all that the other can, and [`../cover`](../cover) keeps only the states with the largest `net`. The
search is [`ultrastate_sweep`'s](../../../../crates/ultrastate_sweep/README.md#a-covering-search), 2026-12-22, on one thread:

| Model                 | Result                          | States kept | States expanded | Time |
|-----------------------|---------------------------------|------------:|----------------:|-----:|
| `MCRaftClusterTerms1` | no error                        |      68,654 |         157,317 | <1 s |
| `MCRaftClusterTerms`  | no error                        |     897,050 |       1,655,830 |  8 s |
| `MCRaftClusterBuggy`  | `LeaderCompleteness` violated   |   1,455,956 |       3,119,090 | 15 s |

It covers `ElectionSafety`, `LogMatching`, `LeaderCompleteness` and `StateMachineSafety`. It does not cover
`AppliedCommitted`, which more messages can make true: a state left out could violate it while the state kept does not.
Only the full explorations above decide that claim. The search does not compare the crate with the specification either.

`make check-raft-cover` runs the last two models. `make check-raft-cover-compare` holds the search to a full exploration of
`MCRaftClusterTerms1`: a state kept covers each of the 48,278,483 reachable states, and each state kept is reachable. The tests of
`../cover` do the same for `MCRaftCluster`.

## The histories, old against new

An earlier `RaftCluster` stored the committed entries in a history `committed`, and each leader's log at its election in
`inherited`. Both were kept beside `leaderLog` in one specification, and two invariants compared them in each state:
that `IsCommitted` holds for exactly the entries in `committed`, and that `inherited` holds exactly the entries of
`leaderLog` whose term is older than the leader's.

| Model                 | States compared                       | Result        |
|-----------------------|---------------------------------------|---------------|
| `MCRaftCluster`       | all 403,101                           | no difference |
| `MCRaftClusterValues` | all 1,601,781                         | no difference |
| `MCRaftClusterTerms1` | all 48,278,483                        | no difference |
| `MCRaftClusterTerms`  | the first 100,000,000, up to depth 18 | no difference |

The comparison finds each of three planted errors: a majority one server short, an entry that does not commit itself,
and a `leaderLog` recorded only at the election.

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
in seconds. With two terms and logs of two entries, the full exploration reaches 45 GB before it ends: the network keeps
every message sent, so a state also records which requests have been delivered and answered. The covering search
explores that model in 8 s.

An entry of an earlier term committed through a later one (§5.4.2), and the repair of a log that differs before its
last entry (§5.3), need two terms and logs of two entries. Only the covering search reaches them, without `AppliedCommitted`.
[`../paper/TRACEABILITY.md`](../paper/TRACEABILITY.md#findings) lists every such gap.

The history operators `LogOf` and `NewlyApplied` keep `tla-rs`'s memory in proportion to its
states. Written as expressions of the action, the same set took 28 KB a state (7.2 GB for 259,223 states) instead of
1.6 KB.
