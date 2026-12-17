# Multi-Paxos: *The Part-Time Parliament*'s multi-decree Parliament

From the publication to generated Rust:

1. [`paper`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec`](spec): the TLA+ specification of a legislator and of the
   cluster, and the models checked.
3. [`proof`](proof): the TLAPS proofs that the specification is safe for
   every number of legislators, ballots, decrees and decree numbers.
4. [`out`](out): the Rust crate [`paxos_multi`](out/paxos_multi), the
   legislator and the cluster generated from the specification, and the crate
   of their checks against it, [`paxos_multi_check`](out/paxos_multi_check),
   which writes their receipt,
   [`paxos_multi.receipt.md`](out/paxos_multi.receipt.md).

The Parliament agrees on a sequence of decrees, one Synod instance for each
decree number, under a president who runs the first phase once for all of
them. The single-decree Synod protocol it builds on is the example
[`../paxos_single`](../paxos_single).

## What is proved of the Rust

The protocol is proved safe in TLA+ for any size. For each generated crate, we
check that its step function equals the specification's on every node and event.
The safety proof therefore holds for the Rust, with no second proof, provided
the calling program keeps [the stated rules](../../../docs/PROOF_TRANSFER.md#the-other-examples).

Safe means that no two legislators ever hold different decrees under one number.
That a decision is reached is not proved. The check covers each crate at the size it was generated for.
[`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md) gives the argument and lists
what it trusts.

## When a file changes

A receipt names the SHA-256 of each file of the specification, comments
included. After any change to a file, even to a comment, generate the crates
again and run the checks again: `make check-receipts` names the receipts and
the commands.

[`../../README.md`](../../README.md) states the method.
