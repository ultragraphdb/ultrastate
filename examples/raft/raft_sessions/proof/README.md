# The proofs: the claims hold at any size

The model checker explores a few servers and small bounds. These TLAPS proofs cover the same specification for every
`N` of at least 1, every natural `MaxClient`, `MaxSerial` and `MaxIndex`, and `Buggy = FALSE`:

| Module | Theorem | In every state |
|---|---|---|
| [`RaftSessionsProof`](RaftSessionsProof.tla) | `CommandsRunOnce` | `RunsOnce`: no command takes effect twice |
| [`RaftSessionsProof`](RaftSessionsProof.tla) | `ServersDecideAlike` | `SameEffect`: an entry takes effect on every server that applies it, or on none |
| [`RaftSessionsProof`](RaftSessionsProof.tla) | `OnlyOldCommandsAreSkipped` | `NothingLost`: only an old command is skipped |
| [`RaftSessionsProof`](RaftSessionsProof.tla) | `TypesHold` | `TypeOK`: every state has the declared types |

They are about the specification. [`PROOF_TRANSFER.md`](../../../../docs/PROOF_TRANSFER.md#beside-rafts-core) says
when they hold for a generated crate too.

**Not proved:** that the core keeps the premise. That is `StateMachineSafety` of the [core](../../raft_core), which
has no proof at present.

## How it goes

The table of every server, and of every snapshot under way, is what the first entries of the log give: for each
client, the highest number among them. So whether an entry takes effect depends on the log alone, and not on the
server that applies it. All three claims follow.

## The modules

| Module | Holds | Obligations |
|---|---|---:|
| `RaftSessionsConstants` | What the proofs assume of the constants | 0 |
| `RaftSessionsProof` | The invariant, that each event keeps it, and the theorems | 463 |

The proofs rest on the assumption in [`assumptions.txt`](assumptions.txt), which `RaftSessionsAssumptions` lets
`tla-rs` evaluate, and on TLAPS. [The proof of single-decree
Paxos](../../../paxos/paxos_single/proof/README.md#checking-them) is checked in the same way and describes it.
