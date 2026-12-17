# Next: the proofs of the other examples

The Synod is proved safe for every size, and its proof holds for a generated crate whose check passes
([`../../../docs/PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md)). Multi-Paxos, Viewstamped Replication and Raft
come next. Their specifications are model-checked within bounds, not proved. Multi-Paxos is on hold;
no work on any of the three has started.

## What carries over

- **The second half of the argument, as it is.** The check that `step` equals `Step` on every node and event
  is the same for every crate. With the check of 2026-12-16, Raft passes on 67,004,310 pairs and Viewstamped
  Replication on 2,532,316. Multi-Paxos has not been run with it.
- **The tools:** the proof gate, the pinned `tlapm`, the list of assumptions and the CI job.
- **`VotingProof`, for Multi-Paxos.** Its `Voting` module is the same file as the Synod's.

Each example needs its own proof that the specification is safe, its own lemma about crashes, and its own rules
for what a program must store before it sends.

## Multi-Paxos

1. `Consistent` and `OutcomeChosen`: the Synod's proof once for each decree number. The state of number `i` is
   `VotesAt(i)`. New is that one `LastVote` reports the votes of every number, and that one ballot serves all.
2. `Ordering`: relates different decree numbers, so nothing carries over. It needs its own invariant.
3. `OrderingInBallot`, last. `OrderingAsStated` is not a claim of the protocol: a president still polling an
   old ballot breaks it.

Find each invariant with `tla-rs` before proving it, as for the Synod.

## Viewstamped Replication and Raft

Neither specification instantiates `Voting`, so each needs an invariant of its own, over logs.

## Open before that

- **Receipts.** All six were written before the check compared every node, the Synod's two included. Their
  nightly verification on GitHub fails until `scripts/examples.sh receipt` writes them again. From their last runs:
  about 35 minutes for the Synod's two, 30 for Viewstamped Replication's two, 5 for Raft's, and an hour or
  more for Multi-Paxos's.
- **The proof job on GitHub** has not run yet. It starts with the first push that holds it.
