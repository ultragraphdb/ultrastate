# The code

[`raft_transfer`](raft_transfer) is the Rust crate generated from
[`../spec/RaftTransfer.tla`](../spec/RaftTransfer.tla) under the model
[`MCRaftTransferCluster.cfg`](../spec/config/MCRaftTransferCluster.cfg). [`raft_transfer_check`](raft_transfer_check),
generated with it, holds its checks against the specification. Both have the layout, the guarantees and the modes of
the [single-decree Paxos crates](../../../paxos/paxos_single/out/README.md), and no line of either is written by hand.
For other bounds, change the configuration and generate the crates again.

## The checks

    make receipt-raft-transfer        # every check and the bug control; writes raft_transfer.receipt.md
    make check-raft-transfer-servers  # three servers, over one term

The first checks the committed crates. The second generates, builds and checks crates of its own, which are not
committed, and writes [`raft_transfer_servers.exploration.md`](raft_transfer_servers.exploration.md).

[`raft_transfer.receipt.md`](raft_transfer.receipt.md) holds the verdict of every check and the hashes of what was
checked. `step` and `Step` agree on all 240,414 pairs of node and event that the obligations admit.
