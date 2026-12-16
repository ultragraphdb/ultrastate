# The Raft specification

- `RaftServer.tla`: one server of Raft, Figure 2 and §5, written in TLA-core. `Step(s, e)` takes the server's state
  and an event to its next state and the messages it sends, at most one to each other server (`NodeOut`).
  `InitNode(p)` is server `p` at first boot.
- `RaftCluster.tla`: `N` servers and the network between them, which loses, duplicates and reorders messages; a crash
  is the server's `Restart`. Three history variables, `elected`, `committed` and `applied`, record what Figure 3's
  properties speak of. The five properties are defined here.
- [`config`](config): the models, each a module and its configuration.
- `MCRaftCluster.tla` and `.cfg`: the model checked, with 3 servers, 1 term, logs of at most 2 entries and 1 command.
- `MCRaftClusterBuggy.tla` and `.cfg`: the same model with 2 terms and `Buggy = TRUE`, which lets a server vote for a
  candidate whose log is less up-to-date than its own (§5.4.1).
- [`lib`](lib): `BoundedSeq`, copied unchanged from `crates/ultrastate_tla/tla/`.

[`../paper/README.md`](../paper/README.md) lists the claims and every departure from the paper.

## The claims

| Figure 3             | Checked as                                                                                                |
|----------------------|-----------------------------------------------------------------------------------------------------------|
| Election Safety      | `ElectionSafety`: no two `<<term, server>>` in `elected` share a term                                     |
| Leader Append-Only   | `LeaderAppendOnly`: `[][LeaderAppendOnlyStep]_vars`, a step that keeps a server leader extends its log   |
| Log Matching         | `LogMatching`: two logs whose entries at index `i` share a term agree on every entry up to `i`           |
| Leader Completeness  | `LeaderCompleteness`: each entry in `committed` is in the log of every leader of a higher term           |
| State Machine Safety | `StateMachineSafety`: no two entries in `applied` share an index and differ                              |

`tla-rs` checks all five, and `TypeOK`: the invariants in each state, `LeaderAppendOnly` on each step. It reports a
violation of `LeaderAppendOnly` during the search: a copy in which a leader's log may not grow fails within 60 states.

## Running

Checked with `tla-rs` at commit `f1f6c66`, on 8 workers, on 2026-12-14, from `config/`:

```sh
tla-rs MCRaftCluster.tla -config MCRaftCluster.cfg --library .. --library ../lib -workers 8
tla-rs MCRaftClusterBuggy.tla -config MCRaftClusterBuggy.cfg --library .. --library ../lib -workers 8
```

| Model                | Result                                   | Distinct states | Depth | Time       | Peak memory |
|----------------------|------------------------------------------|-----------------|-------|------------|-------------|
| `MCRaftCluster`      | no error                                 | 403,101         | 25    | 1 min 9 s  | 539 MB      |
| `MCRaftClusterBuggy` | `LeaderCompleteness` violated, 10 states | 46,308          | 10    | 11 s       | 1.1 GB      |

In the counterexample, server 0 wins term 1 and takes a command. Server 1 times out into term 2 with an empty log.
Server 2 accepts the entry, and server 0 commits it. Server 0 then votes for server 1, against §5.4.1, and server 1
becomes leader of term 2 without the committed entry.

## The bounds

The normal model has one term, so `LeaderCompleteness` holds there vacuously: no leader has a higher term than a
commit. Two terms are the fewest in which a Figure 3 property can fail, and the buggy model has two. A complete check
of two terms lies past the budget: with logs of 1 entry, the search held 3,164,410 states at depth 15 and 1,494,189
more queued when it was stopped; without `Restart`, 6,397,164 at depth 19 and 1,591,419 queued after 15 minutes. The
network keeps every message sent, so a state also records which requests have been delivered and answered.

The history operators `NewlyCommitted` and `NewlyApplied` keep `tla-rs`'s memory in proportion to its states. Written
as expressions of the action, the same set took 28 KB a state (7.2 GB for 259,223 states) instead of 1.6 KB.
