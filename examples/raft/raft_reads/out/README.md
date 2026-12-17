# The code

[`raft_reads`](raft_reads) is the Rust crate generated from [`../spec/RaftReads.tla`](../spec/RaftReads.tla) under the
model [`MCRaftReadsCluster.cfg`](../spec/config/MCRaftReadsCluster.cfg). [`raft_reads_check`](raft_reads_check),
generated with it, holds its checks against the specification. Both have the layout, the guarantees and the modes of
the [single-decree Paxos crates](../../../paxos/paxos_single/out/README.md), and no line of either is written by hand.
For other bounds, change the configuration and generate the crates again.

## The checks

    make receipt-raft-reads      # every check and the bug control; writes raft_reads.receipt.md
    make check-raft-reads-terms  # two servers, over two terms and two reads

The first checks the committed crates. The second generates, builds and checks crates of its own, which are not
committed, and writes [`raft_reads_terms.exploration.md`](raft_reads_terms.exploration.md).

[`raft_reads.receipt.md`](raft_reads.receipt.md) holds the verdict of every check and the hashes of what was checked.
`step` and `Step` agree on all 205,830 pairs of node and event that the obligations admit.
