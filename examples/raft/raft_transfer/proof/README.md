# The proofs: the claims hold at any size

The model checker explores a few servers and small bounds. These TLAPS proofs cover the same specification for every
`N` of at least 1, every natural `MaxTerm`, and `Buggy = FALSE`:

| Module | Theorem | In every state |
|---|---|---|
| [`RaftTransferProof`](RaftTransferProof.tla) | `TransfersEnd` | `EndsWithItsTerm`: a handover ends with the term it began in |
| [`RaftTransferProof`](RaftTransferProof.tla) | `TargetsAreReady` | `StandsWhenReady`: only a server that held the leader's log is told to stand |
| [`RaftTransferProof`](RaftTransferProof.tla) | `TypesHold` | `TypeOK`: every state has the declared types |

They are about the specification. [`PROOF_TRANSFER.md`](../../../../docs/PROOF_TRANSFER.md#beside-rafts-core) says
when they hold for a generated crate too.

**Not proved:** that a handover ever succeeds, or that the calling program keeps the limit of rule 5 in
[`../README.md`](../README.md).

## How it goes

The claims are nearly inductive as they stand. The invariant adds one sentence: the addressee of every `TimeoutNow`
held the log of that term's leader.

## The modules

| Module | Holds | Obligations |
|---|---|---:|
| `RaftTransferConstants` | What the proofs assume of the constants | 0 |
| `RaftTransferProof` | The invariant, that each event keeps it, and the theorems | 176 |

The proofs rest on the assumption in [`assumptions.txt`](assumptions.txt), which `RaftTransferAssumptions` lets
`tla-rs` evaluate, and on TLAPS. [The proof of single-decree
Paxos](../../../paxos/paxos_single/proof/README.md#checking-them) is checked in the same way and describes it.
