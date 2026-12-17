# Raft's safe reads: an answer without a log entry

A read changes nothing, so it seems that the leader can answer it from its own state. But a leader that has been
replaced may not know it, and would answer from old data. Sending every read through the log is safe, and costs an
entry and a disk write each time.

Instead, the leader asks the others whether they are still in its term. Once a majority has said yes *after* the read
arrived, no later leader can have committed anything before it arrived. The leader then answers from its state, as
soon as it has applied every entry that was committed when the read began.

From the publication to generated Rust:

1. [`paper`](paper): the sections in scope, the claims, and every departure.
2. [`spec`](spec): the specifications, the models checked, and their results.
3. [`proof`](proof): the TLAPS proofs that the claims hold at any size.
4. [`out`](out): the generated crates, [`raft_reads`](out/raft_reads) and its checks,
   [`raft_reads_check`](out/raft_reads_check), which write their receipt,
   [`raft_reads.receipt.md`](out/raft_reads.receipt.md).

[`../README.md`](../README.md) shows how it sits beside Raft's core.

## What is proved of the Rust

The claims are proved in TLA+ for any size. For each generated crate, we check that its step function equals the
specification's on every node and event. So the proof holds for the Rust too, provided the calling program keeps the
rules below. [`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md#beside-rafts-core) gives the argument.

Safe means that a confirmed read covers every entry that any leader had committed when the read began. This rests on
four promises of the core: a server's term never falls; a majority has reached the term of a leader; a term has one
leader, which leads it without a break; and a leader commits at or above all that earlier leaders ever commit.
[`RaftPromises`](../raft_core/proof/RaftPromises.tla) proves that the core keeps them.

## What the calling program must do

The [rules for every crate](../../../docs/PROOF_TRANSFER.md#what-the-calling-program-must-do) apply: among them, one
event after the other, and no message changed on its way. In addition:

1. **Report the core at once.** After every step of the core, and before any other event, call `step` with
   `Event::raft(term, ready)`. `term` is its `current_term`. `ready` is its `commit_index` if it is leader and the
   entry at that index is from the current term, and 0 otherwise. A new leader cannot serve reads before it has
   committed an entry of its own term: a no-op does.
2. **Begin a read** with `Event::ask()`. If `sent` rose, the read has that number; otherwise the server cannot serve
   reads now, or another read is under way. Several reads of clients may share one `ask`, if all of them arrived
   before it.
3. **Answer it** once `done` equals `sent`, from a state that has applied at least the entries of the core's log up to
   `index`.
4. **Give it up** when the term changes or `ready` becomes 0: `sent` is then 0 again, and the client has to ask the
   new leader.
5. **Restart both together.** After a crash, start from `init_node(p)` and report the core's term before anything
   else. Nothing needs to be stored.
6. **Choose `MaxRead` large enough.** Once a leader has begun `MaxRead` reads in one term, `ask` changes nothing. Send
   further reads through the log, which is always safe.

## When a file changes

A receipt names the SHA-256 of each file of the specification, comments included. After any change to a file, even to
a comment, generate the crates again and run the checks again: `make check-receipts` names the receipts and the
commands.

[`../../README.md`](../../README.md) states the method.
