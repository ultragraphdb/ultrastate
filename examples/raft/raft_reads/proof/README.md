# The proofs: the claims hold at any size

The model checker explores a few servers and small bounds. These TLAPS proofs cover the same specification for every
`N` of at least 1, every natural `MaxTerm`, `MaxIndex` and `MaxRead`, and `Buggy = FALSE`:

| Module | Theorem | In every state |
|---|---|---|
| [`RaftReadsProof`](RaftReadsProof.tla) | `MajoritiesAnswer` | `MajorityWasStillThere`, whatever the core reports |
| [`RaftReadsProof`](RaftReadsProof.tla) | `ReadsEnd` | `EndsWithItsTerm`, whatever the core reports |
| [`RaftReadsProof`](RaftReadsProof.tla) | `TypesHold` | `TypeOK`: every state has the declared types |
| [`RaftReadsFreshProof`](RaftReadsFreshProof.tla) | `ReadsStayFresh` | `ReadsAreFresh`, if the core keeps `Promised` |

They are about the specification. [`PROOF_TRANSFER.md`](../../../../docs/PROOF_TRANSFER.md#beside-rafts-core) says
when they hold for a generated crate too.

**Not proved:** that `Promised` in [`../spec/RaftReadsFresh.tla`](../spec/RaftReadsFresh.tla) and `Kept` in
[`RaftPromises`](../../raft_core/proof/RaftPromises.tla), which the core is proved to keep, say the same. Their texts
are written to match, line by line, and no machine compares them.

## How it goes

A server that answered in term `t` was not in a later term when it did. A leader of a later term needs a majority that
has reached its term, and two majorities share a server. So when the read began, no later leader had committed
anything, and the leader's own `commitIndex` covers the rest.

## The modules

| Module | Holds | Obligations |
|---|---|---:|
| `RaftReadsConstants` | What the proofs assume of the constants | 0 |
| `RaftReadsMajorities` | Two majorities share a server; what one event does to a server | 171 |
| `RaftReadsProof` | The claims that need no promise of the core | 172 |
| `RaftReadsFreshInvariant` | The invariant behind `ReadsAreFresh` | 190 |
| `RaftReadsFreshProof` | That each event keeps it, and the theorem | 424 |

The proofs rest on the assumption in [`assumptions.txt`](assumptions.txt), which `RaftReadsAssumptions` lets `tla-rs`
evaluate, and on TLAPS. [The core's proofs](../../raft_core/proof/README.md#checking-them) are checked in the same way
and describe it.
