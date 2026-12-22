# Raft

Raft in four specifications, each with its own generated crate. The three beside the core have proofs of their own; the
core has none at present, and one in Rocq is planned:

| Folder | Holds | Source |
|---|---|---|
| [`raft_core`](raft_core) | Election and log: the servers agree on one sequence of commands | Ongaro and Ousterhout, *In Search of an Understandable Consensus Algorithm*, §5 |
| [`raft_sessions`](raft_sessions) | Duplicate requests: a command that a client sends again takes effect once | The same, §8; Ongaro's dissertation, §6.3 |
| [`raft_reads`](raft_reads) | Safe reads: a leader answers from its own state, without a log entry, and never from old data | The same, §8; Ongaro's dissertation, §6.4 |
| [`raft_transfer`](raft_transfer) | Handover: a leader gives the leadership to a server of your choice | Ongaro's dissertation, §3.10 |

Each folder has the parts that [`../README.md`](../README.md) describes: `paper/`, `spec/`, `out/` and, but for the core,
`proof/`.

## How the four fit together

The core is complete without the other three. They sit beside it, and the calling program connects them:

```text
   committed entries, in order                  +---------------+
  +-------------------------------------------> | raft_sessions | --> run the command, or repeat its answer
  |                                             +---------------+
+-----------+   term, commit index if ready     +---------------+
| raft_core | --------------------------------> | raft_reads    | --> answer the read from the state
+-----------+                                   +---------------+
  |    ^        term, leader or not             +---------------+
  +----|--------------------------------------> | raft_transfer | --> refuse commands meanwhile
       |                                        +---------------+
       +------------------ Timeout ----------------------+
```

They are separate because a rule that does not touch the log needs no proof about the log. The core's specification
and crate stay as they are, and each addition is small enough to explore and to prove on its own.

What each relies on. No proof shows the core's part at present:

| | Relies on the core for | Shown by |
|---|---|---|
| `raft_sessions` | Every server applies the same command at an index | `StateMachineSafety`, in [the models explored](raft_core/spec/README.md#the-models) |
| `raft_reads` | Four promises about terms, leaders and commit indices | Nothing: an assumption |
| `raft_transfer` | Nothing: the core lets any server stand for election at any time | |

## What is left out

A production implementation also needs these two, and neither is specified here:

- **Log compaction and snapshots** (§7 of the paper). A log keeps every entry, and a leader whose log holds `MaxLog`
  entries refuses further commands. Snapshots change nearly every rule that speaks of an index, so they belong in the
  core's specification and need a claim of their own: a log never contradicts its own snapshot.
- **Membership changes** (§6). The set of servers is fixed.
