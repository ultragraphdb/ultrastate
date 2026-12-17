## Why

The Raft example stopped at §5 of the paper. Three things were missing that a program around it needs: a command
sent twice ran twice, a leader had no safe way to answer a read without a log entry, and leadership could not be
handed over. Antithesis reported a deadlock in HashiCorp Raft whose cause is a handover that outlives its term.

## What Changes

- **Duplicate requests** (`raft_sessions`): a command that a client sends again takes effect once.
- **Safe reads** (`raft_reads`): a leader answers from its own state once a majority has confirmed its term.
- **Handover** (`raft_transfer`): a leader gives the leadership away, and the handover ends with its term.
- **Each with** a specification, a deliberate bug, a proof for any number of servers, generated crates and a receipt.
- **The core is proved to keep the promises** that safe reads rely on (`RaftReports`, `RaftPromises`).
- **One folder for each specification:** Raft's core moves to `examples/raft/raft_core`, its contents unchanged.

Snapshots and membership changes are left out. A production implementation needs both.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `protocol_examples`: the three specifications beside Raft's core.
- `tla_proofs`: their proofs.

## Impact

- **New crates:** `raft_sessions`, `raft_reads`, `raft_transfer` and their check crates.
- **Checks:** `make ci-raft-extensions` on each push; three receipts, three explorations, eight conformance rows.
- **Unchanged:** the generator, the core's specification, its crates and its receipt; the other examples.
