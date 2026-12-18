# Reaching a Decision: Single-Decree Paxos

The last chapter derived two rules, *Adopt* and *Promise*, under which three servers never sell seat 12 twice, and
argued for them with three scenarios. Three scenarios do not cover every execution. This chapter turns the rules into
a specification and checks them against every order of events within a model.

The starting point changes too. In Part 1 you designed the protocol yourself. Here it comes from a published paper, as
most protocols worth implementing do. A paper is written for human readers: it leaves choices open, uses unbounded
numbers, and trusts the reader to fill in the rest. The skill this chapter teaches is how to turn such a text into a
specification that adds nothing, drops nothing, and records every departure it has to make.

The finished specification is in
[`examples/paxos/paxos_single`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_single).
Compare your reading with it as you go.

## The paper

Leslie Lamport published Paxos in 1998, as *The Part-Time Parliament*. A copy is in the example's
[`paper`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_single/paper) folder. The paper
poses as an archaeologist's report on the Greek island of Paxos, whose part-time legislators reach agreement although
they keep wandering in and out of the chamber.

Strip away the allegory, and you have the theater. The priests are the servers, and the decree is the name for seat 12.
Each priest keeps a ledger that survives a crash, and a slip of paper with working notes that does not. The rest of the
vocabulary maps as follows:

| You called it | The paper calls it | Often called |
|---|---|---|
| server | priest | acceptor, proposer |
| the name to agree on | decree | value |
| round | ballot | ballot, proposal number |
| the majority that votes | quorum | quorum |
| disk | ledger | stable storage |
| memory | slip of paper | |
| "I start a round. What was your latest vote?" | `NextBallot` | Prepare |
| "I promise, and this was my latest vote." | `LastVote` | Promise |
| "Vote for this name." | `BeginBallot` | Accept |
| "I have voted." | `Voted` | Accepted |
| "It is decided." | `Success` | Learn |

Section 2.3 gives the protocol in six steps, on about one page, and both rules are in it. *Promise* is step 2, where a
priest records the number of the ballot it agrees to join. *Adopt* is half a sentence in step 3: the decree "is chosen
to satisfy B3". B3 is the paper's condition that a ballot carries the decree of the latest earlier vote among its
quorum, if any member of the quorum has voted before.

## Read the paper for the specification's parts

A sentence-by-sentence translation drowns in detail. You know from Part 1 that a specification in UltraState's subset
has a fixed shape, so read the paper for exactly those parts:

1. What does a node remember, and what of it survives a crash? That is `Node`.
2. Which messages does it send? That is `Message`.
3. What else can happen to it? That is `LocalEvent`.
4. What does the paper promise? Those are the claims.

Appendix A1 answers the first question with a list of variables, which becomes the record `Node`:

```tla
Node == [me : Priest,
         \* the ledger, kept across a crash
         outcome : OptDecree, lastTried : OptBallot, prevBal : OptBallot,
         prevDec : OptDecree, nextBal : OptBallot,
         \* the slip of paper, lost in a crash
         status : Status, prevVotes : [Priest -> VoteSlot],
         quorum : SUBSET Priest, voters : SUBSET Priest, decree : OptDecree]
```

`OptDecree` is `Decree \cup {NoDecree}`, the stand-in for `Option` from Part 1. `[Priest -> VoteSlot]` is the set of
all functions from priests to vote slots; in Rust, an array indexed by priest.

The ledger holds what the node must never forget. `nextBal` is the promise: the latest ballot the node has agreed to
join. `prevBal` and `prevDec` are its latest vote, as a ballot and a decree. `lastTried` is the last ballot the node
started itself, so that it never uses a number twice. `outcome` is the decision, once the node learns it.

The slip of paper holds the state of the ballot the node is conducting: which answers have arrived, whom it asks to
vote, and who has voted. Losing it costs liveness, not safety. The ballot fails, nothing false has been said, and a
later ballot can finish the job.

The messages are the five in the table. The local events are the rest of Appendix A1's actions: start a ballot, send
each kind of message, start the vote once enough answers are in, and record the decision; Appendix A2 adds `Forget`,
the crash, which blanks the slip of paper and keeps the ledger. Note that Appendix A1 separates *receiving* a message
from *sending* the reply. The split matters below. The fourth question waits until the steps are in place.

## Translate an action

Appendix A1 also lists everything a priest may do, as actions, each a condition and a list of effects. Here is the
start of the action in which a priest votes:

> **Receive BeginBallot(*b*, *d*) Message**\
> If *b* = *nextBal*[*p*] > *prevBal*[*p*] then\
> – Set *prevBal*[*p*] to *b*.\
> – Set *prevDec*[*p*] to *d*.

The condition contains *Promise*. The priest votes only in *nextBal*, the ballot it last promised to join. If it has
promised a later ballot since, *nextBal* is larger and the message changes nothing. The second half,
*nextBal* > *prevBal*, ensures it has not yet voted in this ballot.

A condition with effects is already an arm of `Step`:

```tla
    [] e.tag = "BeginBallot" ->
         IF (Buggy \/ e.b = s.nextBal) /\ e.b > s.prevBal
         THEN Quiet([s EXCEPT !.prevBal = e.b, !.prevDec = e.d])
         ELSE Quiet(s)
```

Only `Buggy` is not from the paper. As in the election, it switches on a deliberate bug, here a vote that breaks the
promise. A later section uses it.

Translate the action that makes the promise yourself:

> **Receive NextBallot(*b*) Message**\
> If *b* ≥ *nextBal*[*p*] then\
> – Set *nextBal*[*p*] to *b*.

The message arrives as the event `e` and carries its ballot in `e.b`.

<details>
<summary>Solution</summary>

```tla
    [] e.tag = "NextBallot" ->
         IF e.b >= s.nextBal THEN Quiet([s EXCEPT !.nextBal = e.b])
         ELSE Quiet(s)
```

The arm sends no reply. The paper makes the reply an action of its own, "Send LastVote Message", and the specification
keeps the split as the local event `SendLastVote`. A node can therefore repeat its answer when the first one is lost.

</details>

## Let the event carry the paper's choices

Not every action translates this directly. Once a priest has enough answers, it starts the vote with "a majority set
*Q*", and if none of the priests who answered has voted, its decree "can equal any decree". The paper leaves both
choices open, rightly, because the protocol must be safe whatever the priest picks. `Step`, however, is a function: one
result for each node and event.

TLA+ expresses choice through nondeterminism: `Next` holds if *some* event leads to the next state, so the model
checker follows every event. The subset keeps all nondeterminism in `Next` and none in `Step`. To keep the paper's
choices, move them into the event. `StartPolling` carries a majority `q` and a decree `d`:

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

`Senders(s)` are the priests who have answered, and `MaxVoteDec(s)` is the decree of the latest vote they reported. The
last two lines are *Adopt*: take the event's decree if nobody has voted, the reported one otherwise.

Nothing is lost. `LocalEvent` contains one `StartPolling` for every majority and every decree, so the checker tries every
choice the paper leaves open. In the generated Rust, the choice becomes an argument: your program picks the quorum and
the decree, and every pick it could make has been checked.

## Record every departure

Some parts of a paper cannot be followed at all. Its ballot numbers are unbounded, but a Rust type needs a finite set. A
departure is not a mistake, but a hidden departure is dangerous, because readers will trust your specification as
they trust the paper. So write each one down with its reason. A departure without a good reason is a bug.

Three entries from the
[list for this example](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/paper/README.md#departures-from-the-paper):

| The paper | The specification | The reason |
|---|---|---|
| Ballot numbers have no limit | The model has ballots 0 and 1 | Every field needs a finite set |
| A priest collects the reported votes in a set | One slot per priest | However often a priest answers for a ballot, it reports the same vote |
| Messages can be lost and duplicated in transit | `net` keeps every message | A message that stays can arrive late, twice or never, as in the election |

Record what you omit as well. This example omits the advice in Section 2.4 on when a priest should start a ballot,
because it affects only how soon a decision comes, never whether two decisions can differ.

## Decide what to claim

The fourth question: what does the paper promise? No two ledgers hold different decrees:

```tla
Consistent == \A p, q \in Priest :
                (nodes[p].outcome # NoDecree /\ nodes[q].outcome # NoDecree)
                  => nodes[p].outcome = nodes[q].outcome
```

This invariant is the property the theater cares about, but it is a weak detector. It is evaluated on states, and a
broken promise does no visible harm in the state where it happens. The contradiction reaches the ledgers only after both
ballots have been counted and written, many steps later. `Consistent` reports that something went wrong, not where; and
if the model is too small to reach the contradiction, it reports nothing.

A stronger claim checks every step against a simpler algorithm that makes the same promise. Lamport has written one, a
short module named `Voting`. It knows no messages, crashes or slips of paper. Its state is who has voted for what, and
who has promised what, and it allows two actions: raise a promise, and cast a vote that is safe. Its theorems state
that every behavior keeps its invariant, and that the invariant allows at most one chosen value. If every step of the
cluster is a step of `Voting`, the cluster *refines* `Voting` and inherits that guarantee.

The claim names `Voting`'s variables in terms of the cluster's:

```tla
V == INSTANCE Voting WITH Value <- Decree, Acceptor <- Priest,
       Quorum <- {Q \in SUBSET Priest : IsMajority(Q)},
       votes <- votes, maxBal <- [p \in Priest |-> nodes[p].nextBal]

VotingSpec == V!Spec
```

`INSTANCE … WITH` imports the module and substitutes an expression for each of its constants and variables: this is the
*refinement mapping*. `Voting`'s values are our decrees, and its `maxBal` is our `nextBal`, the promise. Its `votes` is
every vote ever cast, but a node keeps only its latest. So the cluster carries a *history variable* `votes`, which
records each vote as it is cast. No node reads it; it exists only for the mapping.

`V!Spec` is `Voting`'s `Spec` under this substitution: its `Init`, and `[][Next]_<<votes, maxBal>>`. Each step must
either be a `Voting` step or leave `votes` and `maxBal` unchanged. That second clause, *stuttering*, is how messages,
crashes and bookkeeping pass unseen. The model also replaces `Voting`'s unbounded `Ballot`, which is `Nat`, with the
model's two ballots.

An invariant constrains single states. `VotingSpec` constrains pairs of consecutive states, so the model lists it as a
`PROPERTY`:

```text
INVARIANT TypeOK Consistent OutcomeChosen
PROPERTY VotingSpec
```

`OutcomeChosen` connects the two views: every decree in a ledger is one that `Voting` considers chosen, by a majority in
one ballot.

The technique carries over to any protocol. When a simpler algorithm makes the same promise, refine it, and the checker
reports the first step that leaves it.

## Check every order of events

The model has three priests, two ballots and two decrees. It looks tiny, but every failure in the last chapter needed
only two rounds and two names. One ballot would be too few: neither rule constrains anything until a second ballot
exists. This is the bet behind every bounded check, that the bugs worth finding already appear at small sizes.
[A later chapter](beyond-the-bounds.md) shows how a proof removes the bet.

The check covers every interleaving, loss, duplication and crash in this model, and finds no violation:

```text
15662382 states generated, 3085868 distinct states found, 0 states left on queue.
```

The election had 16,415 states, and here there are three million. Three scenarios convinced you of the rules; three
million states check them.

The run took 7 min 37 s on 8 workers. To repeat it, `--library` tells `tla-rs` where the imported modules are:

```sh
cd examples/paxos/paxos_single/spec/config
tla-rs MCSynodCluster.tla -config MCSynodCluster.cfg --library .. --library ../lib -workers 8
```

## Break the promise

A passing check means something only if the check could fail. Remove *Promise* by setting `Buggy = TRUE`. The last
chapter predicts the failure: a delayed request from ballot 0 arrives, a priest votes although it has promised ballot
1, and the seat is sold twice. Which claim fails first, `Consistent` or `VotingSpec`?

```text
Error: Action property line 174, col 17 to line 174, col 42 of module Voting is violated.
```

The refinement. Line 174 of `Voting` is its `Spec`. The counterexample ends after 15 steps, at the vote in ballot 0
cast by a priest that has promised ballot 1, while every ledger is still empty. Played to its end, the same story takes
38 steps before two ledgers disagree. `Consistent` would have shown the damage; `VotingSpec` shows the step that caused
it.

## Trust the Rust

From here on, the workflow is the one from Part 1. The generator turns each arm of `Step` into a Rust function. This is
the vote:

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

Read it beside the paper's action: the condition runs unchanged from Lamport's text through the specification into the
code. `Buggy` is gone, because the model sets it to `FALSE` and the generator folds the constant away.

The five checks are those of the election, and the
[receipt](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/out/paxos_single.receipt.md)
records their results: from each of the 3,085,868 states, the Rust reaches the same next states as the specification.
The first check explores the Rust alone, in about a second on 16 threads:

```sh
cargo run --release -p paxos_single_check -- plain
```

`obligation_steps` earns its keep here. A node has so many fields that `Node` contains 419,904,000 values; with 235
events, that is more than 98 billion pairs. But each arm reads only a few fields, and the check varies only those. That
leaves 666,838 pairs, checked in under a second.

## Ask whether it is still Paxos

Every check so far compares the specification with its own claims, or the Rust with the specification. None of them
has read the paper. If you misread Lamport, you now have a verified implementation of your misreading.

No tool closes this gap, but you can make it cheap for a reviewer to judge. The list of departures helps, and so does a
[table](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/paper/TRACEABILITY.md) from
each section of the paper to the lines of the specification and the Rust. The strongest evidence is to play concrete
scenarios through the paper's steps and check each state against what the paper prescribes. The example does this in a
small handwritten crate,
[`scripted`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_single/scripted). In this scene,
priest 2 has voted for decree 1 in an unfinished ballot, and priest 1 starts the next ballot, offering decree 0:

```rust,ignore
    let start = LocalEvent::start_polling(quorum, OFFERED).unwrap();
    run.take(1, start).unwrap();
    let p = node(run, 1);
    assert_eq!(p.status(), Status::Polling);
    assert_eq!(p.quorum(), quorum);
    assert_eq!(p.decree(), D, "B3: the decree of the greatest vote");
```

`OFFERED` is 0, and `D` is 1. Priest 1 must propose decree 1, for the same reason that server 1 had to propose Ann.

## Know what you have not shown

State the limits of the result as plainly as the departures:

- **Liveness.** Nothing shows that the priests ever decide. Two priests can keep preempting each other with higher
  ballots, as the servers could in the last chapter. Every claim here is a safety property.
- **Size.** The model check shows nothing about a third ballot or a fourth priest; the model stops before them. The
  specification also has a proof for every number of both, and [a later chapter](beyond-the-bounds.md) explains what it
  adds.

## Check your understanding

<details>
<summary>Why does <code>nextBal</code> belong in the ledger, but <code>voters</code> on the slip of paper?</summary>

`nextBal` is a promise that other nodes rely on; forgetting it can lead to two decisions. `voters` only helps a node
finish its own ballot. Forgetting it makes the ballot fail, and a later one takes over.

</details>

<details>
<summary>The paper lets a priest choose any decree. How does the model checker try them all, if <code>Step</code> has
only one result?</summary>

The event carries the choice. `LocalEvent` holds one `StartPolling` for each majority and each decree, and `Next`
offers every one of them.

</details>

<details>
<summary>Why claim <code>VotingSpec</code>, if <code>Consistent</code> is what you care about?</summary>

`Consistent` fails only once the contradiction reaches the ledgers. `VotingSpec` fails at the first illegal step, so it
finds mistakes earlier, in smaller models, and points at their cause.

</details>

## Take a paper of your own

The same method works for any paper. First understand the problem, as in the last chapter, until you can explain why
each rule is there. Then read the paper for the specification's parts: what a node remembers, which messages it sends,
what else can happen to it, and what the paper promises. Translate action by action, let events carry the choices, and
record every departure. Look for a simpler algorithm to refine. Finally, remove a rule whose purpose you understand, and
confirm that the check fails.

## What comes next

Three servers can now agree on who gets seat 12. But the theater has hundreds of seats, and deciding each from scratch
costs two round trips every time. The next chapter asks how much of that work can be done once, and the answer is
Multi-Paxos.
