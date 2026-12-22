# Raft: the code

[`raft`](raft) is the Rust crate generated from [`../spec/RaftServer.tla`](../spec/RaftServer.tla) under the model of
[`../spec/config/MCRaftCluster.cfg`](../spec/config/MCRaftCluster.cfg) (3 servers, terms 0–1, logs of two entries, one
command). [`raft_check`](raft_check), generated with it, holds its checks against the specification. Both have the
layout, the guarantees and the modes of the
[single-decree Paxos crates](../../../paxos/paxos_single/out/README.md), and no line of either is written by hand:

    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec \
        examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out

## The checks

    make receipt-raft       # every check and the bug control; writes raft.receipt.md
    make check-raft-values  # two commands, so that entries of one term differ
    make check-raft-terms   # two terms, with logs of one entry
    make check-raft-cover   # two terms, with logs of two entries, by a covering search; and its bug

The first checks the committed crates; the others generate, build and check crates of their own, which are not
committed, and the two after the receipt write `raft_values.exploration.md` and `raft_terms.exploration.md`.
[`../spec/README.md`](../spec/README.md) holds the results of each model.

[`raft.receipt.md`](raft.receipt.md) holds the verdict of every check and the hashes of what was checked; it took 1 min
33 s on 16 threads.
