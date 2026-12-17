# The proofs: Viewstamped Replication is safe at any size

The model checker explores Viewstamped Replication with 3 replicas, 2 views, a log of 1 entry and one
crash of each of two replicas. These TLAPS proofs cover the same specification for every odd number of
replicas and every largest view, log length, operation and number of crashes.

**They are about the specification.** They hold for a generated crate too once its check shows that the
Rust `step` agrees with `Step` on every node and event at the crate's size. Is the Rust proved for 5
replicas? Yes, if you generate the crate for 5 replicas and its check passes.
[`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md#the-other-examples) gives the argument and the rules the
calling program must keep.

## What is proved

[`VsrProof.tla`](VsrProof.tla), for every odd natural `N`, every natural `MaxView`, `MaxLog`, `MaxOp` and
`MaxNonce`, any `FirstFaulty` and `LastFaulty`, `DiskView = TRUE` and `Buggy = FALSE`:

| Theorem | In every behaviour of `VsrCluster` |
|---|---|
| `CommittedSurvivesHolds` | `CommittedSurvives`: an operation committed in a view is at its position in the log of every replica whose status is normal in a later view |
| `CommittedKeptHolds` | `CommittedKept`: a replica's committed operations are those first committed at their positions, a crash notwithstanding |
| `CommittedAgreeHolds` | `CommittedAgree`: the committed operations of two replicas agree at every position |
| `CommitInLogHolds` | `CommitInLog`: a commit-number never passes the end of the log |
| `TypesHold` | `TypeOK`: every state has the declared types |
| `VsrInvariant` | `VsrInv`, the invariant the others rest on, holds in every state |

The network may lose, duplicate and reorder messages. Each replica from `FirstFaulty` to `LastFaulty` may
crash up to `MaxNonce` times, even all of them at once.

**The repair is part of what is proved.** `DiskView = TRUE` says that the view-number survives a crash.
Recovery as the paper publishes it, `DiskView = FALSE`, loses committed operations: see
[why the view-number survives a crash](../paper/README.md#why-the-view-number-survives-a-crash).

**Not proved:** that an operation is ever committed or a recovery ever ends, and that the specification
describes the protocol as intended; [`../paper/README.md`](../paper/README.md) lists its departures from the
paper. The group is fixed: reconfiguration is not part of the specification.

## What the proofs rest on

- **The assumptions** in [`assumptions.txt`](assumptions.txt), and no others. That two quorums share a replica is proved, not assumed.
  `VsrAssumptions` lets `tla-rs` evaluate them, which shows that they can hold.
- **TLAPS:** `tlapm`, its provers (Z3, Zenon, Isabelle) and its library of theorems.
- **One reading of TLA+:** that `tlapm` and `tla-rs` understand the modules alike.

## How it goes

The invariant speaks of two tables that the specification does not keep: for each view, the log of its
primary, and the length that log had when the view started. It says that such tables exist. What a replica
acknowledged in a view either can no longer be committed, because `f + 1` replicas left that view without
acknowledging it, or is in the log of every later view. Its operators take the state as arguments, so one
step of a replica is proved as a chain of smaller ones.

## The modules

Each extends the one above it.

| Module | Holds |
|---|---|
| `VsrInvariant` | The invariant |
| `VsrViews` | Two quorums share a replica; what later views have of earlier logs; what stays true |
| `VsrMoves` | What a step of one replica asks for: all other parts of the invariant stay true |
| `VsrHistory` | The history takes what a replica newly knows to be committed |
| `VsrSteps` | The two kinds of step: one that accepts nothing new, and one that ends with status normal |
| `VsrJoins` | Small steps: messages are sent, a commit-number rises, a replica joins a view change or crashes |
| `VsrStarts` | Small steps: a log is acknowledged, taken over or appended to, and a view starts |
| `VsrEvents`, `VsrRecovery`, `VsrViewChange` | Each event as a chain of small steps |
| `VsrTakes` | Every event of `Step` |
| `VsrProof` | The invariant in every state, and the theorems above |

## Checking them

```sh
scripts/install-tlapm.sh                     # once: builds tlapm; needs opam with OCaml 5
TLA_RS=/path/to/tla-rs make check-proofs     # every proof without a current record
```

[`scripts/proof-gate.py`](../../../scripts/proof-gate.py) checks every obligation from an empty cache, with
one pinned commit of `tlapm`. It refuses a citation of a theorem without a checked proof, and an
assumption that `assumptions.txt` does not list.

A proof that passes gets a record, `proof.receipt.md`. It names the SHA-256 of each module and configuration here,
of `assumptions.txt`, of each module of the specification the proof reaches and of
[the list of errors the gate refuses](../../../conformance/README.md#the-errors-the-checks-refuse), and the
versions of `tlapm` and `tla-rs`. `make check-receipts` compares it with the files, on each push too. The nightly
run proves an example again only when its record is stale; `scripts/proof-gate.py --all` proves every one. All
else, `make check-receipts` included, needs no TLAPS.
