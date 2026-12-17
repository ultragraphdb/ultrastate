# Reaching a Decision: Single-Decree Paxos

In your election, each node votes once. If the votes split, no node ever wins. Paxos lets nodes vote again, and
still never decides two different things.

This chapter shows how a published paper becomes a specification. You write nothing yourself: the finished example
is [`examples/paxos/paxos_single`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_single).
Its full check takes minutes, so this chapter quotes the recorded results.

## The paper

Leslie Lamport published Paxos in 1998, in *The Part-Time Parliament*. He tells it as the story of an island whose
priests must agree on one decree, although they come and go as they please. The specification keeps his words:

| In the paper | In a distributed system |
|---|---|
| priest | node |
| decree | the value to decide |
| ballot | a numbered attempt to decide |
| quorum | the majority that a ballot needs |
| ledger | what a node keeps on disk |
| slip of paper | what a node keeps in memory |

A crash loses the slip of paper and keeps the ledger.

## The protocol in two rules

A ballot succeeds when its whole quorum votes for its decree. If the priest who started it disappears, another
priest starts a later ballot. But the earlier ballot may have succeeded, or may still succeed, without the new
priest knowing. Two rules prevent a contradiction:

1. **Promise.** Before a ballot begins, its priest asks a majority to take part. Each of them reports its last vote
   and promises to vote in no earlier ballot.
2. **Adopt.** The new ballot takes the decree of the latest vote reported. Only if nobody has voted may its priest
   choose a decree freely.

They work because two majorities always share a priest. Either that priest has voted in the earlier ballot, and
the new one learns of it; or it never will, and the earlier ballot cannot succeed.

Five messages carry this out:

| Message | Says | Often called |
|---|---|---|
| `NextBallot` | I start ballot *b*. | Prepare |
| `LastVote` | I promise to take part. This was my last vote. | Promise |
| `BeginBallot` | Vote for decree *d* in ballot *b*. | Accept |
| `Voted` | I voted in ballot *b*. | Accepted |
| `Success` | Decree *d* has passed. | Learn |

## From the paper to the specification

The paper's appendix describes the protocol as a list of actions, each with a condition and its effects. One of them
begins:

> **Receive BeginBallot(*b*, *d*) Message**\
> If *b* = *nextBal*[*p*] > *prevBal*[*p*] then\
> – Set *prevBal*[*p*] to *b*.\
> – Set *prevDec*[*p*] to *d*.

Here *nextBal* is the ballot the priest last promised to join, and *prevBal* and *prevDec* are its last vote. Such an
action translates almost word for word into an arm of `Step`:

```tla
    [] e.tag = "BeginBallot" ->
         IF (Buggy \/ e.b = s.nextBal) /\ e.b > s.prevBal
         THEN Quiet([s EXCEPT !.prevBal = e.b, !.prevDec = e.d])
         ELSE Quiet(s)
```

As in your election, `Buggy` switches on a deliberate bug: here, a priest that forgets its promise.

Other actions leave a choice to the priest: which ballot number, which majority, which decree. But `Step` must give
exactly one result, so the event carries the choice. `StartPolling` brings a majority `q` and a decree `d`:

```tla
    [] e.tag = "StartPolling" ->
         IF /\ s.status = "trying"
            /\ IsMajority(e.q)
            /\ e.q \subseteq Senders(s)
         THEN Quiet([s EXCEPT !.status = "polling", !.quorum = e.q,
                       !.voters = {},
                       !.decree = IF MaxVoteDec(s) = NoDecree THEN e.d
                                  ELSE MaxVoteDec(s)])
         ELSE Quiet(s)
```

`Senders(s)` holds the priests whose `LastVote` has arrived, and `MaxVoteDec(s)` is the decree of the latest vote
they reported. The last two lines of the record are the rule *Adopt*. `Next` offers every choice, so the check tries
them all.

## List every departure

No specification equals its paper. The example
[lists each difference](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/paper/README.md#departures-from-the-paper)
with its reason, among them:

| The paper | The specification | Reason |
|---|---|---|
| Ballot numbers have no limit | Ballots 0 and 1 in the model | Every field needs a finite set |
| A priest collects the votes reported to it in a set | One slot for each priest | A priest always reports the same vote for the same ballot |
| Messages in transit get lost or duplicated | `net` keeps every message | Any message can arrive late, twice or never, as in your election |

It also names what it leaves out, above all the paper's rules for making progress. A difference missing from the
list counts as a defect of the specification.

A [second table](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/paper/TRACEABILITY.md)
leads from each section of the paper to the lines of the specification and to the Rust.

## Claim more than the goal

The paper's goal is that no two ledgers hold different decrees:

```tla
Consistent == \A p, q \in Priest :
                (nodes[p].outcome # NoDecree /\ nodes[q].outcome # NoDecree)
                  => nodes[p].outcome = nodes[q].outcome
```

This claim sees only the finished decisions. A wrong vote may do its harm many steps later, or only in a larger
model. So the specification claims something stronger: every step also obeys a simpler algorithm.

That algorithm is Lamport's module `Voting`. It knows no messages and no crashes, only the votes and the promises. It
has two steps, promising and voting, and a vote is allowed only where it is safe. The cluster states how the two fit
together:

```tla
V == INSTANCE Voting WITH Value <- Decree, Acceptor <- Priest,
       Quorum <- {Q \in SUBSET Priest : IsMajority(Q)},
       votes <- votes, maxBal <- [p \in Priest |-> nodes[p].nextBal]

VotingSpec == V!Spec
```

`INSTANCE` imports `Voting` and gives each of its names a meaning in the cluster. Its promises `maxBal`, for example,
are the priests' `nextBal`. The cluster's variable `votes` records every vote for this purpose only, and no priest
reads it.

`V!Spec` is the `Spec` of `Voting` with these meanings. `VotingSpec` thus claims that every step of the cluster is a
step of `Voting`, or changes nothing that `Voting` sees. We say that the cluster *refines* `Voting`.

An invariant speaks about states, but this claim speaks about steps. The model lists it as a `PROPERTY`:

```text
INVARIANT TypeOK Consistent OutcomeChosen
PROPERTY VotingSpec
```

`OutcomeChosen` adds that a majority voted for every decree in a ledger, all in the same ballot.

## What the check covers

The model has three priests, two ballots and two decrees. That is small, yet it contains the dangerous case: two
priests start ballots for different decrees. All claims hold:

```text
15662382 states generated, 3085868 distinct states found, 0 states left on queue.
```

Your election had 16,415 states and took 2 seconds. This check took 7 min 37 s on 8 threads. To repeat it:

```sh
cd examples/paxos/paxos_single/spec/config
tla-rs MCSynodCluster.tla -config MCSynodCluster.cfg --library .. --library ../lib -workers 8
```

`--library` names the folders of the imported modules. A second model adds a third decree and passes too, with
5,152,404 states.

## Break the promise

With `Buggy = TRUE`, a priest votes even in a ballot earlier than the one it promised to join. The check fails:

```text
Error: Action property line 174, col 17 to line 174, col 42 of module Voting is violated.
```

Line 174 is the `Spec` of `Voting`. The counterexample has 15 steps: a priest promises to join ballot 1, then votes in
ballot 0. No ledger holds a decree yet, so `Consistent` is still true. The harm comes later, for example like this:

1. Priest 0 starts ballot 0. Priests 1 and 2 promise to join and report no votes. Priest 0 proposes decree 1, but its
   requests are slow.
2. Priest 1 starts ballot 1. Priests 0 and 2 promise to join and report no votes. Priest 1 proposes decree 0.
3. The slow requests arrive. Priests 1 and 2 vote in ballot 0, and priest 2 breaks its promise. Priest 0 writes
   decree 1 in its ledger.
4. Priests 0 and 2 vote in ballot 1. Priest 1 writes decree 0.

This run contradicts itself only after 38 steps. `Consistent` shows the damage; the refinement shows the step that
caused it. If priest 2 keeps its promise, it ignores the slow request, and only ballot 1 succeeds.

## The Rust

The generator turns the 14 arms of `Step` into 14 Rust functions. This is the arm from above:

```rust,ignore
pub(crate) fn step_begin_ballot(s: Node, e_b: Int, e_d: Int) -> NodeOut {
    if (e_b == s.next_bal) && (e_b > s.prev_bal) {
        quiet({
            let mut r = s;
            r.prev_bal = e_b;
            r.prev_dec = e_d;
            r
        })
    } else {
        quiet(s)
    }
}
```

`Buggy` is gone, because the model sets it to `FALSE`. You can explore the Rust yourself. On 16 threads, all its
states take about a second:

```sh
cargo run --release -p paxos_single_check -- plain
```

The checks are those of your election, and their
[receipt](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/out/paxos_single.receipt.md)
records no difference between the Rust and the specification:

| Check | Compared |
|---|---|
| `steps` | 86,256 pairs of a node and an event, all that occur |
| `edges` | the next states of all 3,085,868 states |
| `obligation_steps` | 666,838 pairs, whether they occur or not |

The last line shows what a check by fields saves. The set `Node` has 419,904,000 elements, and with 235 events they
form more than 98 billion pairs. Since each arm reads only a few fields, 666,838 pairs suffice, and they take less
than a second.

## Replay the paper

The checks show that the Rust matches the specification. No check can tell whether the specification matches the
paper. But you can replay the paper's scenarios on the Rust and see whether they end as the paper says. The example
does so in the handwritten crate
[`scripted`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_single/scripted).

In one of them, priest 2 has voted for decree 1 in a ballot that never finished. Priest 1 starts the next ballot and
offers decree 0:

```rust,ignore
    let start = LocalEvent::start_polling(quorum, OFFERED).unwrap();
    run.take(1, start).unwrap();
    let p = node(run, 1);
    assert_eq!(p.status(), Status::Polling);
    assert_eq!(p.quorum(), quorum);
    assert_eq!(p.decree(), D, "B3: the decree of the greatest vote");
```

`OFFERED` is 0 and `D` is 1. The priest must adopt decree 1, as condition B3 of the paper demands.

## What this does not show

- **That the priests ever decide.** Two priests can overtake each other with ever later ballots. The paper adds
  timers against this, and the specification leaves them out.
- **More than two ballots.** The model stops there. A proof covers every number of priests, ballots and decrees; a
  later chapter presents it.
- **That the specification means what the paper means.** The list of departures, the table and the scenarios help
  you judge, but the judgment is yours.

## Start from your own paper

1. Choose the sections to cover, and say what you leave out.
2. Turn the paper's promises into claims.
3. Turn each action into an event, and each free choice into a field of the event.
4. List every departure with its reason.
5. If a simpler algorithm makes the same promise, claim that yours refines it.
6. Break a rule of the paper on purpose, and watch the check fail.
7. Replay the paper's examples on the Rust.

## What comes next

These priests decide once. A database must decide again and again, once for each entry of its log. The next chapter
extends the protocol to many decisions.
