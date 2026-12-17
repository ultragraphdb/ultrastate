# Raft's handover: giving the leadership away

You want to restart the leader, for a new version say. Without a handover, the others notice only after a timeout that
it is gone. With one, the leader takes no new commands, waits until a server of your choice holds its whole log, and
tells that server to stand for election at once.

The core lets any server stand at any time, so a handover cannot break its safety. What can go wrong is a handover
that never ends: in [a bug Antithesis reported in HashiCorp
Raft](https://antithesis.com/blog/2026/finding-bugs-in-raft-implementations/), a leader lost its term during a
handover, kept the note that one was under way, and refused every command when it led again later.

From the publication to generated Rust:

1. [`paper`](paper): the sections in scope, the claims, and every departure.
2. [`spec`](spec): the specifications, the models checked, and their results.
3. [`proof`](proof): the TLAPS proofs that the claims hold at any size.
4. [`out`](out): the generated crates, [`raft_transfer`](out/raft_transfer) and its checks,
   [`raft_transfer_check`](out/raft_transfer_check), which write their receipt,
   [`raft_transfer.receipt.md`](out/raft_transfer.receipt.md).

[`../README.md`](../README.md) shows how it sits beside Raft's core.

## What is proved of the Rust

The claims are proved in TLA+ for any size. For each generated crate, we check that its step function equals the
specification's on every node and event. So the proof holds for the Rust too, provided the calling program keeps the
rules below. [`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md#beside-rafts-core) gives the argument.

Safe means that only a leader refuses commands, and only for a handover that began in its current term; and that a
server is told to stand only after it held the leader's whole log. That a handover succeeds is not claimed.

## What the calling program must do

The [rules for every crate](../../../docs/PROOF_TRANSFER.md#what-the-calling-program-must-do) apply: among them, one
event after the other, and no message changed on its way. In addition:

1. **Report the core at once.** After every step of the core, and before any other event, call `step` with
   `Event::raft(term, leads)`: its `current_term`, and whether it is leader.
2. **Begin** with `Event::transfer(server)`. Refuse the commands of clients while `target` is not `NIL`.
3. **Report that the target is ready** with `Event::holds(server)`, once the core's `match_index` of that server has
   reached the end of the leader's log. This sends `TimeoutNow`.
4. **Stand when told.** While `stand` is true, give the core the event `Timeout`, and report the core again as in rule
   1.
5. **Set a limit.** If the term has not changed after about one election timeout, call `step` with `Event::abort()`,
   and take commands again. Without this rule, a target that has crashed blocks the leader for the rest of its term.
6. **Restart both together.** After a crash, start from `init_node(p)` and report the core's term before anything
   else. Nothing needs to be stored.

## When a file changes

A receipt names the SHA-256 of each file of the specification, comments included. After any change to a file, even to
a comment, generate the crates again and run the checks again: `make check-receipts` names the receipts and the
commands.

[`../../README.md`](../../README.md) states the method.
