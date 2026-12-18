# The proofs: the Synod is safe at any size

The model checker explores the Synod with 3 priests, 2 ballots and at most 3 decrees. These TLAPS
proofs cover the same specification for every number of priests and every largest ballot and decree.

**They are about the specification.** They hold for a generated crate too once its check shows that the
Rust `step` agrees with `Step` on every node and event at the crate's size. Is the Rust proved for 5
priests? Yes, if you generate the crate for 5 priests and its check passes.
[`PROOF_TRANSFER.md`](../../../../docs/PROOF_TRANSFER.md) gives the argument, and the command that runs
the check for the committed crate.

## What is proved

[`SynodProof.tla`](SynodProof.tla), for every `N` of at least 1, every natural `MaxBallot` and
`MaxDecree`, and `Buggy = FALSE`:

| Theorem | In every behaviour of `SynodCluster` |
|---|---|
| `SynodConsistent` | Two written outcomes are equal |
| `SynodOutcomeChosen` | A written outcome is a decree that a majority voted for in one ballot |
| `SynodRefinesVoting` | Each step is a step of Lamport's `Voting`, or changes nothing `Voting` sees |
| `SynodInvariantHolds` | `SynodInv`, the invariant the others rest on, holds in every state |

The network may lose, duplicate and reorder messages, and a priest may crash at any time.

[`VotingProof.tla`](VotingProof.tla), for any acceptors, any values, every natural ballot, and any
quorums of which every two share an acceptor:

| Theorem | In every behaviour of `Voting` |
|---|---|
| `VotingConsistent` | At most one value is chosen |
| `VotingRefines` | A chosen value stays chosen: `Voting` refines `Consensus` |
| `VotingInvariant` | `Voting`'s own invariant `Inv` holds in every state |

**Not proved:** that a decree is ever chosen, and that the specification describes Paxos as intended;
[`../paper/README.md`](../paper/README.md) lists its departures from the paper. B3 of §2.1 is not proved either: it is
false of the specification when a ballot's quorum is the set `Q` of Start Polling, as that README shows. `Safe` of
`SynodInvariant.tla` stands in its place: some majority shows the decree safe, here the priests who reported.

## What the proofs rest on

- **The assumptions** in [`assumptions.txt`](assumptions.txt), and no others. That two majorities share
  a priest is proved, not assumed. `VotingAssumptions` and `SynodAssumptions` let `tla-rs` evaluate
  them, which shows that they can hold.
- **TLAPS:** `tlapm`, its provers (Z3, Zenon, Isabelle) and its library of theorems.
- **One reading of TLA+:** that `tlapm` and `tla-rs` understand the modules alike.

## The modules

Each extends the one above it, except `VotingProof`, which stands alone, and `SynodMessages` and
`SynodBallots`, which stand side by side.

| Module | Holds |
|---|---|
| `VotingProof` | The safety of `Voting` |
| `SynodInvariant` | The invariant: what holds of every priest, vote and message |
| `SynodMajorities` | Two majorities share a priest; the greatest vote reported to a priest |
| `SynodSteps` | What one step does to the priests, the network and the votes |
| `SynodStable` | What no step undoes; why the decree a priest picks is safe |
| `SynodMessages` | Each step keeps the ledgers', `LastVote`, `Voted` and outcome parts of the invariant |
| `SynodBallots` | Each step keeps the slips' and `BeginBallot` parts |
| `SynodProof` | The invariant in every state, the refinement and the theorems above |

`ShowsSafeIsSafe` in `VotingProof` follows `ShowsSafety` in `Voting_proof.tla` of
[tlaplus/Examples](https://github.com/tlaplus/Examples) at commit
`59fd4c8af32d7e4d6787a5547a8955a0e0aa893e`
([MIT License](../../../../conformance/licenses/tlaplus-Examples.md)).

## Checking them

```sh
scripts/install-tlapm.sh                     # once: builds tlapm; needs opam with OCaml 5
TLA_RS=/path/to/tla-rs make check-proofs     # every proof without a current record
```

[`scripts/proof-gate.py`](../../../../scripts/proof-gate.py) checks every obligation, 1,519 of them here,
from an empty cache, with one pinned commit of `tlapm`. It also refuses what `tlapm` accepts: a citation of
a theorem without a checked proof, and an assumption that `assumptions.txt` does not list.

A proof that passes gets a record, `proof.receipt.md`. It names the SHA-256 of each module and configuration here,
of `assumptions.txt`, of each module of the specification the proof reaches and of
[the list of errors the gate refuses](../../../../conformance/README.md#the-errors-the-checks-refuse), and the
versions of `tlapm` and `tla-rs`. `make check-receipts` compares it with the files, on each push too. The nightly
run proves an example again only when its record is stale; `scripts/proof-gate.py --all` proves every one. All
else, `make check-receipts` included, needs no TLAPS.
