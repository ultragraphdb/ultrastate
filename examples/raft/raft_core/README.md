# Raft's core: election and log

Servers elect a leader, and the leader copies its log to the others: §5 of the paper. [`../README.md`](../README.md)
shows what sits beside it: duplicate requests, safe reads and the handover of leadership.

From the publication to generated Rust:

1. [`paper/`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec/`](spec): the server and cluster specifications in TLA-core, the
   models `tla-rs` checks, and their results.
3. [`out`](out): the generated crates, [`raft`](out/raft), the server and its
   cluster, and [`raft_check`](out/raft_check), their checks against the
   specification, which write their receipt,
   [`raft.receipt.md`](out/raft.receipt.md).
4. [`cover`](cover): the search that explores two terms with logs of two entries.

## What is shown

**This specification has no proof at present.** One in Rocq is planned. Until then, its claims are shown for the
[models explored](spec/README.md#the-models) only, all with three servers, and for no other size.

The claims are the five properties of the paper's Figure 3, for one that no two servers
ever apply different entries at one index, and that a server applies only committed
entries. That a leader is elected or an entry committed is not shown.

For the committed crate, we check that its step function equals the specification's on every
node and event. A proof of the specification will therefore hold for the Rust too, as
[`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md) argues, provided the calling program
keeps [the stated rules](../../../docs/PROOF_TRANSFER.md#the-other-examples).

## When a file changes

A receipt names the SHA-256 of each file of the specification, comments
included. After any change to a file, even to a comment, generate the crates
again and run the checks again: `make check-receipts` names the receipts and
the commands.

[`../../README.md`](../../README.md) states the method.
