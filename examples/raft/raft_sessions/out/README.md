# The code

[`raft_sessions`](raft_sessions) is the Rust crate generated from
[`../spec/RaftSessions.tla`](../spec/RaftSessions.tla) under the model
[`MCRaftSessionsCluster.cfg`](../spec/config/MCRaftSessionsCluster.cfg). [`raft_sessions_check`](raft_sessions_check),
generated with it, holds its checks against the specification. Both have the layout, the guarantees and the modes of
the [single-decree Paxos crates](../../../paxos/paxos_single/out/README.md), and no line of either is written by hand.
For other bounds, change the configuration and generate the crates again.

## The checks

    make receipt-raft-sessions    # every check and the bug control; writes raft_sessions.receipt.md
    make check-raft-sessions-log  # one client's two commands, with logs of three entries

The first checks the committed crates. The second generates, builds and checks crates of its own, which are not
committed, and writes [`raft_sessions_log.exploration.md`](raft_sessions_log.exploration.md).

[`raft_sessions.receipt.md`](raft_sessions.receipt.md) holds the verdict of every check and the hashes of what was
checked. `step` and `Step` agree on all 160,676 pairs of node and event that the obligations admit.
