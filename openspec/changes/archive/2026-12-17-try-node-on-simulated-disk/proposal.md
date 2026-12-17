## Why

The proofs say that a group is safe if the program around each core keeps [six
rules](../../../../docs/PROOF_TRANSFER.md#what-the-calling-program-must-do), such as "store first, then send". Today these
rules are text, and no check notices when a program breaks one.

The [plan](../../../notes/2026-12-17-simulated-disk-and-network.md) is to move Longshore's simulator into UltraState and to
explore such a program exhaustively, one machine at a time. It stands or falls with one number: the states of one
machine with its disk. Longshore's own explorations show the danger. Four operations on files in flight, with power
losses, came to 19.5 million states in 17 minutes, and that was dropped.

This change finds the number before anything is moved. It writes the program for the smallest protocol, single-decree
Paxos, and explores it on Longshore's simulator as it is.

## What Changes

- **A program for one Synod node,** written by hand around the committed core `paxos_single`: the bytes of its messages
  and of its stored record, the store, and the loop "step, store, send". It is the template for the crate that `gen` is
  to write later.
- **An exploration of this program** on Longshore's simulated disk. Whatever can arrive in a group may arrive, and power
  may fail or the process end between any two steps. It checks rules 1 to 5.
- **Fourteen planted bugs,** each of which the exploration must find.
- **A measurement** in three levels: the core alone, the program with crashes, and one failed call to the system.
- **Advice on the disk** in `PROOF_TRANSFER.md` and in the book: damaged blocks are the file system's task.
- **A recommendation:** move the simulator, move it with a smaller check, or rethink the plan.

Rule 6, one process for each node, is left out: Longshore's simulator cannot run two processes on one disk.

## Capabilities

### New Capabilities
- `node_program`: what a program around a generated core must keep, and how an exploration of one machine checks it.

### Modified Capabilities
None.

## Impact

- **New:** `trials/synod_node`, a Cargo workspace of its own, about 1,500 to 2,000 lines with tests; `scripts/trial.sh`
  and `make trial-synod-node`.
- **Longshore** is a dependency of the trial alone, from its public repository at commit `8ea679a8`. Nothing in
  Longshore changes. No crate of UltraState depends on it.
- **Unchanged:** the specification, the proof, the committed crates, the receipts and the generator. Nothing is
  generated again.
- **CI** does not run the trial. It ends with a result, not with a check that has to stay green.
- **If the trial fails,** `trials/synod_node` and the capability are removed, and the result stays as a note.
