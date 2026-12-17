# Single-decree Paxos: *The Part-Time Parliament*'s Synod protocol

From the publication to generated Rust:

1. [`paper`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec`](spec): the TLA+ specification of a priest and of the cluster,
   and the model checked.
3. [`proof`](proof): the TLAPS proofs that the specification is safe for
   every number of priests, ballots and decrees, and what they rest on.
4. [`out`](out): the Rust crate [`paxos_single`](out/paxos_single), the priest
   and the cluster generated from the specification, and the crate of their
   checks against it, [`paxos_single_check`](out/paxos_single_check), which
   writes their receipt, [`paxos_single.receipt.md`](out/paxos_single.receipt.md).
   The traceability table is [`paper/TRACEABILITY.md`](paper/TRACEABILITY.md).
5. [`scripted`](scripted): the paper's scenarios replayed on the generated
   cluster, written by hand: one ballot end to end, and a second ballot that
   must keep the decree of a vote it learns. Each step is also checked
   against the specification through `tla-rs`.

## What is proved of the Rust

The protocol is proved safe in TLA+ for any size. For each generated crate, we
check that its step function equals the specification's on every node and event.
The safety proof therefore holds for the Rust, with no second proof, provided
the calling program keeps [six stated rules](../../../docs/PROOF_TRANSFER.md#what-the-calling-program-must-do).

Safe means that no two priests ever decide different decrees. That a decision is
reached is not proved. The check covers each crate at the size it was generated
for. [`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md) gives the argument
and lists what it trusts.

## When a file changes

A receipt names the SHA-256 of each file of the specification, comments
included. After any change to a file, even to a comment, generate the crates
again and run the checks again: `make check-receipts` names the receipts and
the commands.

## See also

The multi-decree Parliament, Multi-Paxos, is the example
[`../paxos_multi`](../paxos_multi).

[`../../README.md`](../../README.md) states the method.
