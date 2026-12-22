# Raft's duplicate requests: each command takes effect once

A client whose leader crashes gets no answer. It cannot know whether its command was committed, so it sends the
command again. Now the log may hold the command twice, and a server that runs both sells two seats instead of one.

The clients therefore number their commands, and every server keeps a table with the number of each client's latest
command. An entry whose number is not higher than the one in the table is skipped. All servers apply the same entries
in the same order, so they all decide alike, and a new leader needs no extra knowledge.

From the publication to generated Rust:

1. [`paper`](paper): the sections in scope, the claims, and every departure.
2. [`spec`](spec): the specifications, the models checked, and their results.
3. [`proof`](proof): the TLAPS proofs that the claims hold at any size.
4. [`out`](out): the generated crates, [`raft_sessions`](out/raft_sessions) and its checks,
   [`raft_sessions_check`](out/raft_sessions_check), which write their receipt,
   [`raft_sessions.receipt.md`](out/raft_sessions.receipt.md).

[`../README.md`](../README.md) shows how it sits beside Raft's core.

## What is proved of the Rust

The claims are proved in TLA+ for any size. For each generated crate, we check that its step function equals the
specification's on every node and event. So the proof holds for the Rust too, provided the calling program keeps the
rules below. [`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md#beside-rafts-core) gives the argument.

Safe means that no command takes effect twice, that an entry takes effect on every server or on none, and that only an
old command is ever skipped. All three hold as long as the core gives every server the same entries. That is the
core's claim `StateMachineSafety`, which holds in [the models explored](../raft_core/spec/README.md#the-models) and has no
proof at present.

## What the calling program must do

The [rules for every crate](../../../docs/PROOF_TRANSFER.md#what-the-calling-program-must-do) apply: among them, one
event after the other, and no message changed on its way. In addition:

1. **Number the commands.** Each client numbers its commands from 1 and sends the next one only after it has an answer
   to the last. A command sent again keeps its number.
2. **Apply in order.** Give each entry the core commits to `step`, in the order of the log, as `Event::apply(client,
   serial)`. Leave out an entry that is no client's command, such as a no-op, on every server alike.
3. **Run what it says.** If `at` rose by one and `run` is true, run the command and store its answer beside the
   client. If `at` rose and `run` is false, send the stored answer again. If `at` did not rise, the bound `MaxIndex`
   is reached.
4. **Keep the table with the state.** `at` and `last` belong to the state that the commands change. Whoever saves this
   state or sends it to another server saves or sends them with it, and the stored answers too. `Event::ship(to)`
   gives the message; sent to the server itself, it stands for saving the state to disk.
5. **After a crash,** start from `init_node(p)` or from a saved state with its table, never from a saved state with an
   empty table.

## When a file changes

A receipt names the SHA-256 of each file of the specification, comments included. After any change to a file, even to
a comment, generate the crates again and run the checks again: `make check-receipts` names the receipts and the
commands.

[`../../README.md`](../../README.md) states the method.
