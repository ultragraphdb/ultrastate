# The proofs: Multi-Paxos is safe at any size

The model checker explores the Parliament with 3 legislators, 2 ballots, 2 decrees and 2 decree
numbers. These TLAPS proofs cover the same specification for every number of legislators and every
largest ballot, decree and decree number.

**They are about the specification.** They hold for a generated crate too once its check shows that the
Rust `step` agrees with `Step` on every node and event at the crate's size. Is the Rust proved for 5
legislators? Yes, if you generate the crate for 5 legislators and its check passes.
[`PROOF_TRANSFER.md`](../../../../docs/PROOF_TRANSFER.md#the-other-examples) gives the argument and the rules the
calling program must keep.

## What is proved

[`ParliamentProof.tla`](ParliamentProof.tla), for every `N` of at least 1, every natural `MaxBallot`,
`MaxDecree` and `MaxNumber`, and `Buggy = FALSE`:

| Theorem | In every behaviour of `ParliamentCluster` |
|---|---|
| `LedgersAgree` | `Consistent`: two ledgers hold the same decree under a number, if both hold one |
| `WrittenIsChosen` | `OutcomeChosen`: a written decree is one that a majority voted for, under its number, in one ballot |
| `BallotsOrdered` | `Ordering`: while a president polls a new important decree under number `k`, no lower ballot has chosen an important decree under a number at or above `k` |
| `ProposalsOrdered` | `OrderingInBallot`: within one ballot, each new important decree gets a number above those of the important decrees proposed before |
| `TypesHold` | `TypeOK`: every state has the declared types |
| `ParliamentInvariant` | `ParliamentInv`, the invariant the others rest on, holds in every state |

The network may lose, duplicate and reorder messages, and a legislator may crash at any time.

**Not proved:**

- that a decree is ever chosen;
- that each decree number refines Lamport's `Voting`. `tla-rs` checks that
  [within the model's bounds](../spec/README.md). The proof shows directly that a number has one chosen
  decree;
- that the specification describes the protocol as intended;
  [`../paper/README.md`](../paper/README.md) lists its departures from the paper, and a claim of the paper
  that is false as stated.

## What the proofs rest on

- **The assumptions** in [`assumptions.txt`](assumptions.txt), and no others. That two majorities share a legislator is proved, not assumed.
  `ParliamentAssumptions` lets `tla-rs` evaluate them, which shows that they can hold.
- **TLAPS:** `tlapm`, its provers (Z3, Zenon, Isabelle) and its library of theorems.
- **One reading of TLA+:** that `tlapm` and `tla-rs` understand the modules alike.

## The modules

Each extends the one above it.

| Module | Holds |
|---|---|
| `ParliamentInvariant` | The invariant: what holds of every legislator, vote and message, under each decree number |
| `ParliamentMajorities` | Two majorities share a legislator |
| `ParliamentSteps` | What each event does to a legislator, and the messages he sends |
| `ParliamentMoves` | What one step does to the legislators, the network and the votes |
| `ParliamentStable` | What no step undoes; why the decree a president picks is safe |
| `ParliamentLedger` | Each step keeps the parts of the invariant about ledgers and slips |
| `ParliamentMessages` | Each step keeps the parts about messages, votes and ledger entries |
| `ParliamentProof` | The invariant in every state, and the theorems above |

## Checking them

```sh
scripts/install-tlapm.sh                     # once: builds tlapm; needs opam with OCaml 5
TLA_RS=/path/to/tla-rs make check-proofs     # every proof without a current record
```

[`scripts/proof-gate.py`](../../../../scripts/proof-gate.py) checks every obligation from an empty cache, with
one pinned commit of `tlapm`. It refuses a citation of a theorem without a checked proof, and an
assumption that `assumptions.txt` does not list.

A proof that passes gets a record, `proof.receipt.md`. It names the SHA-256 of each module and configuration here,
of `assumptions.txt`, of each module of the specification the proof reaches and of
[the list of errors the gate refuses](../../../../conformance/README.md#the-errors-the-checks-refuse), and the
versions of `tlapm` and `tla-rs`. `make check-receipts` compares it with the files, on each push too. The nightly
run proves an example again only when its record is stale; `scripts/proof-gate.py --all` proves every one. All
else, `make check-receipts` included, needs no TLAPS.
