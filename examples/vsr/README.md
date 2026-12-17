# Viewstamped Replication

From the publication to generated Rust:

1. [`paper/`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec/`](spec): the replica and cluster specifications in TLA-core, the
   checked models and their results.
3. [`proof/`](proof): the TLAPS proofs that the specification is safe for
   every odd number of replicas, every number of views and any log length.
4. [`out/`](out): the generated crates, `vsr`, the replica and its cluster,
   and `vsr_check`, their checks against the specification, which write their
   receipt, [`vsr.receipt.md`](out/vsr.receipt.md).

Recovery as the paper publishes it can lose a committed operation. The
specification repairs it by keeping the view-number across a crash, and one
model keeps the paper's version, whose check must fail: see
[why the view-number survives a crash](paper/README.md#why-the-view-number-survives-a-crash).

## What is proved of the Rust

The protocol is proved safe in TLA+ for any size. For each generated crate, we
check that its step function equals the specification's on every node and event.
The safety proof therefore holds for the Rust, with no second proof, provided
the calling program keeps [the stated rules](../../docs/PROOF_TRANSFER.md#the-other-examples).

Safe means that a committed operation is never lost or changed, through view
changes and crashes. That an operation is ever committed is not proved. The check covers each crate at the size it was generated for.
[`PROOF_TRANSFER.md`](../../docs/PROOF_TRANSFER.md) gives the argument and lists
what it trusts.

## When a file changes

A receipt names the SHA-256 of each file of the specification, comments
included. After any change to a file, even to a comment, generate the crates
again and run the checks again: `make check-receipts` names the receipts and
the commands.

[`../README.md`](../README.md) states the method.
