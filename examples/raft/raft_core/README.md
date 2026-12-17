# Raft's core: election and log

Servers elect a leader, and the leader copies its log to the others: §5 of the paper. [`../README.md`](../README.md)
shows what sits beside it: duplicate requests, safe reads and the handover of leadership.

From the publication to generated Rust:

1. [`paper/`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec/`](spec): the server and cluster specifications in TLA-core, the
   models `tla-rs` checks, and their results.
3. [`proof`](proof): the TLAPS proofs that the specification is safe for
   every number of servers, terms and log entries.
4. [`out`](out): the generated crates, [`raft`](out/raft), the server and its
   cluster, and [`raft_check`](out/raft_check), their checks against the
   specification, which write their receipt,
   [`raft.receipt.md`](out/raft.receipt.md).

## What is proved of the Rust

The protocol is proved safe in TLA+ for any size. For each generated crate, we
check that its step function equals the specification's on every node and event.
The safety proof therefore holds for the Rust, with no second proof, provided
the calling program keeps [the stated rules](../../../docs/PROOF_TRANSFER.md#the-other-examples).

Safe means the five properties of the paper's Figure 3: for one, no two servers
ever apply different entries at one index. That a leader is elected or an entry
committed is not proved. The check covers each crate at the size it was generated for.
[`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md) gives the argument and lists
what it trusts.

## When a file changes

A receipt names the SHA-256 of each file of the specification, comments
included. After any change to a file, even to a comment, generate the crates
again and run the checks again: `make check-receipts` names the receipts and
the commands.

[`../../README.md`](../../README.md) states the method.
