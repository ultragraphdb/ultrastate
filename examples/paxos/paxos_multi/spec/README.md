# The Parliament specification

- `ParliamentLegislator.tla`: one legislator of the multi-decree Parliament,
  written in TLA-core. `Step(s, e)` takes the legislator's state and an
  event to his next state and the messages he sends, at most one to each
  legislator (`NodeOut`, an outbox of `BSeq(Message, N)`).
- `ParliamentCluster.tla`: `N` legislators and the network between them,
  which loses, duplicates and reorders messages; a crash is the
  legislator's `Forget`. The history variable `votes` records every vote
  under every decree number. The claims are `TypeOK`, `Consistent`,
  `OutcomeChosen`, `Ordering` and `OrderingAsStated`.
- `MCParliamentCluster.tla`: the model, with one instance of Lamport's
  `Voting` for each decree number (`V0`, `V1`), their refinement
  (`VotingSpec0`, `VotingSpec1`) and their invariant (`VotingInv0`,
  `VotingInv1`). It replaces `NodeOut` with `MCNodeOut`, because `tla-rs`
  evaluates every constant definition when it loads a model, and
  `BSeq(Message, 3)` does not fit in memory.
- `MCParliamentClusterBuggy.tla`: the same model, loaded with
  `MCParliamentClusterBuggy.cfg`, which sets `Buggy = TRUE`.
- [`lib`](lib): the modules imported. `BoundedSeq` is
  `crates/ultrastate_tla/tla/BoundedSeq.tla`, unchanged; the others are
  copies of [`../../paxos_single/spec/lib`](../../paxos_single/spec/lib),
  whose README gives their sources.

## The models

Every model has 3 legislators, ballots 0–1, decrees 0–1 (0 the olive-day
decree) and decree numbers 0–1, except where the table says otherwise.

| Config                             | Checks                                                    | Expected |
|------------------------------------|-----------------------------------------------------------|----------|
| `MCParliamentCluster.cfg`          | `TypeOK`, `Consistent`, `OutcomeChosen`, `Ordering`       | holds    |
| `MCParliamentClusterVoting0.cfg`   | `VotingInv0`; `VotingSpec0`                               | holds    |
| `MCParliamentClusterVoting1.cfg`   | `VotingInv1`; `VotingSpec1`                               | holds    |
| `MCParliamentClusterBuggy.cfg`     | as `MCParliamentCluster.cfg`, with `Buggy = TRUE`         | fails    |
| `MCParliamentClusterOrdering.cfg`  | `OrderingAsStated`, with decrees 0–2                      | fails    |

Two legislators own a ballot each, so two presidents can poll at once. The
third only votes.

## Results

Checked with `tla-rs` at commit `f1f6c66` on 8 workers, 2026-12-14:

```sh
tla-rs MCParliamentCluster.tla -config MCParliamentCluster.cfg --library lib -workers 8
```

| Config                            | Distinct states | Depth | Time        | Peak memory | Outcome |
|-----------------------------------|----------------:|------:|------------:|------------:|---------|
| `MCParliamentCluster.cfg`         | 3,058,495       | 36    | 5 min 7 s   | 2.80 GB     | no error; 21,995,972 states generated |
| `MCParliamentClusterVoting0.cfg`  | 3,058,495       | 36    | 20 min 7 s  | 2.43 GB     | no error |
| `MCParliamentClusterVoting1.cfg`  | 3,058,495       | 36    | 18 min 42 s | 2.46 GB     | no error |
| `MCParliamentClusterBuggy.cfg`    | 46,106          | 17    | 12 s        | 110 MB      | `Ordering` violated, 17 states |
| `MCParliamentClusterOrdering.cfg` | 155,212         | 17    | 46 s        | 286 MB      | `OrderingAsStated` violated, 17 states |

With the invariants of `MCParliamentCluster.cfg` and Voting's invariants in
one run, the same 3,058,495 states took 10 min 23 s; the refinement
properties cost more still: with both numbers' refinements, one run would
pass the 30-minute watchdog. The normal run leaves them to one run for each
decree number.

**The bug.** `Ordering` fails first: legislator 1 polls decree 1 as a new
decree under number 0, where ballot 0 chose it, because the reply that
should have reported it hid it. With `INVARIANT Consistent` alone, the
buggy model fails `Consistent` in a 23-state behaviour (453,739 distinct
states, 2 min 38 s): legislator 0 passes decree 1 under number 0 in
ballot 0 and proposes decree 1 under number 1. His reply to ballot 1 hides
number 0, which is in his ledger, and reports his vote under number 1.
Legislator 1 finds number 0 free below a taken number 1, proposes the
olive-day decree for it, and passes it: legislator 0's ledger holds
decree 1 under number 0, legislator 1's decree 0.

**The claim as stated.** Legislator 0 begins ballot 0 and collects a
majority of replies. Legislator 1 begins ballot 1, collects a majority, and
passes decree 1 under number 0. Legislator 0, still polling ballot 0,
then proposes decree 2 under number 0, after decree 1 passed there. Ballot 0
cannot pass it: a member of its quorum voted in ballot 1 and so promised
ballot 1. `Consistent` and `Ordering` hold throughout.

## How to run

From this folder, with `tla-rs` built at the commit above:

```sh
tla-rs MCParliamentCluster.tla -config MCParliamentCluster.cfg --library lib -workers 8
tla-rs MCParliamentCluster.tla -config MCParliamentClusterVoting0.cfg --library lib -workers 8
tla-rs MCParliamentCluster.tla -config MCParliamentClusterVoting1.cfg --library lib -workers 8
tla-rs MCParliamentClusterBuggy.tla -config MCParliamentClusterBuggy.cfg --library lib -workers 8
tla-rs MCParliamentCluster.tla -config MCParliamentClusterOrdering.cfg --library lib -workers 8
```

Each run above went under a watchdog that ends it past 8,000 MB resident or
1,800 s.

## Generation

`gen` does not yet generate this specification. It refuses:

1. `LastVote.vote` and `LastVote.known`, functions over decree numbers, and
   `BeginBallot.q`, a set of legislators: the network's index numbers only
   messages whose fields are integers;
2. `NodeOut` as `MCParliamentCluster.cfg` overrides it, so `tla-rs` and
   `gen` cannot share one config;
3. the obligations of the `LastVote` arm, which need 688,747,536
   evaluations against a budget of 200,000,000, measured on a copy with
   `LastVote`'s fields flattened to integers.

With the three set aside in a scratch copy (the fields flattened to
integers for 2 decree numbers, the override dropped, and
`--skip_obligations`), `gen` writes both crates: 13,380 messages, the
outbox `MessageSeq3`, and the cluster with `Consistent` translated.
