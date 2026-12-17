# Reaching a Decision: Single-Decree Paxos

In the last chapter, you worked out two rules by which three servers can sell a theater seat without ever selling it
twice. You convinced yourself with a handful of scenarios. Now the question is whether the rules hold in every scenario,
including those that neither of us has thought of.

Part 1 gave you the tool for that. What is new here is the starting point. This time you do not invent the protocol, but
take it from a published paper, as you will with most protocols worth using. A paper is written for people: it leaves
things open, trusts the reader to fill them in, and knows nothing of finite sets. So the skill to learn in this chapter
is how to get from such a text to a specification without losing or inventing anything on the way.

The specification is already finished, in
[`examples/paxos/paxos_single`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_single), so
you can always compare your own thoughts with it.

## Open the paper

Leslie Lamport described Paxos in 1998, in a paper called *The Part-Time Parliament*. You find it in the example's
folder [`paper`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_single/paper). Do not be
surprised by the first page: Lamport writes as an archaeologist who reports on the island of Paxos, where priests try
to agree on a decree although they keep wandering in and out of their chamber.

Behind the costume, you will recognize the theater. The priests are the servers, the decree is the name for seat 12, and
each priest owns a ledger that survives when he loses the slip of paper with his notes. Here is the rest of the
dictionary, with the terms that most programmers use today:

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

Now read Section 2.3 of the paper. It describes the protocol in six steps and takes about a page. Look for your two
rules while you read. *Promise* is in step 2, where a priest notes the number of the ballot he agrees to join. *Adopt*
hides in step 3, in half a sentence: the decree "is chosen to satisfy B3". B3 is the paper's name for the rule that a
ballot must take the decree of the latest earlier vote.

## Ask the paper four questions

You could now translate the paper sentence by sentence, but you would soon drown in details. It is easier to go through
it with four questions, because you know from Part 1 what a specification needs:

1. What does a node remember, and what of it survives a crash?
2. Which messages does it send?
3. What else can happen to it?
4. What does the paper promise?

The first question is the most important one, and the paper's appendix A1 answers it with a list of variables. In the
specification, the list becomes the record `Node`:

```tla
Node == [me : Priest,
         \* the ledger, kept across a crash
         outcome : OptDecree, lastTried : OptBallot, prevBal : OptBallot,
         prevDec : OptDecree, nextBal : OptBallot,
         \* the slip of paper, lost in a crash
         status : Status, prevVotes : [Priest -> VoteSlot],
         quorum : SUBSET Priest, voters : SUBSET Priest, decree : OptDecree]
```

The ledger holds what must never be forgotten, and you already know why. `nextBal` is the promise: the latest ballot the
priest has agreed to join. `prevBal` and `prevDec` are his latest vote, its ballot and its decree. `lastTried` is the
last ballot he started himself, so that he never uses a number twice. `outcome` is the decision, once he knows it.

The slip of paper holds the notes for the ballot he is conducting: which answers have arrived, whom he asks to vote, and
who has voted. If he loses it, the ballot fails, but nothing false has been said, and a later ballot can finish the job.

The messages are the five from the table. What else can happen to a priest? He can start a ballot, send each of these
messages, open the vote once enough answers are in, count the votes, and lose his slip of paper. Each of these becomes a local event, just as `Campaign`, `Win`
and `Crash` did in your election. The fourth question has to wait until the steps are in place.

## Translate an action

Appendix A1 also lists everything a priest may do, as actions. Each has a condition and a list of effects. This is how
the action begins by which a priest votes:

> **Receive BeginBallot(*b*, *d*) Message**\
> If *b* = *nextBal*[*p*] > *prevBal*[*p*] then\
> – Set *prevBal*[*p*] to *b*.\
> – Set *prevDec*[*p*] to *d*.

Read the condition slowly, because the rule *Promise* is in it. The priest votes only if *b* equals *nextBal*, the
ballot he last promised to join. If he has promised a later one since, *nextBal* is larger and nothing happens. The
second half, *nextBal* > *prevBal*, makes sure that he has not voted in this ballot yet.

An action with a condition and effects is almost an arm of `Step` already:

```tla
    [] e.tag = "BeginBallot" ->
         IF (Buggy \/ e.b = s.nextBal) /\ e.b > s.prevBal
         THEN Quiet([s EXCEPT !.prevBal = e.b, !.prevDec = e.d])
         ELSE Quiet(s)
```

Only `Buggy` is not from the paper. As in your election, it switches on a deliberate bug: it lets a priest vote although
he has promised not to. We will need it later.

Now it is your turn. This is the action by which a priest makes his promise:

> **Receive NextBallot(*b*) Message**\
> If *b* ≥ *nextBal*[*p*] then\
> – Set *nextBal*[*p*] to *b*.

Write the arm before you open the solution. The message arrives as the event `e` and carries its ballot in `e.b`.

<details>
<summary>Solution</summary>

```tla
    [] e.tag = "NextBallot" ->
         IF e.b >= s.nextBal THEN Quiet([s EXCEPT !.nextBal = e.b])
         ELSE Quiet(s)
```

Did you expect a reply to be sent here? The paper makes that an action of its own, "Send LastVote Message". So a priest
can repeat his answer if the first one gets lost.

</details>

## When the paper leaves a choice

Not every action translates so smoothly. When a priest has enough answers, he starts to collect votes. In the paper, he
does this for "a majority set *Q*", and if nobody has voted yet, his decree "can equal any decree". Which majority, and
which decree? The paper does not say, and rightly so, since the protocol must be safe whatever he picks. But `Step` must
give exactly one result for each event.

The way out is to let the event make the choice. `StartPolling` carries a majority `q` and a decree `d`:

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

`Senders(s)` are the priests who have answered, and `MaxVoteDec(s)` is the decree of the latest vote they reported. So
the last two lines of the record are your rule *Adopt*: if nobody has voted, take the decree that the event offers, and
otherwise the reported one.

Nothing is lost by this trick. There is one event for every majority and every decree, and `Next` offers all of them. The
model checker therefore tries every choice that the paper leaves open.

## Admit where you depart from the paper

Sometimes you cannot follow the paper at all. Its ballot numbers are unbounded, for example, but a Rust type needs a
finite set. Such a difference is no mistake, but a hidden one is dangerous: someone will trust your specification
because they trust the paper. So write each difference down and give your reason. If you cannot find a good reason, you
have found a mistake.

Three entries from the
[list for this example](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/paper/README.md#departures-from-the-paper)
show what they look like:

| The paper | The specification | The reason |
|---|---|---|
| Ballot numbers have no limit | The model has ballots 0 and 1 | Every field needs a finite set |
| A priest collects the reported votes in a set | He has one slot for each priest | However often a priest answers for a ballot, he reports the same vote |
| Messages can get lost and duplicated while they travel | `net` keeps every message | A message that stays can arrive late, twice or never, as in your election |

Say also what you leave out. This example leaves out the advice in Section 2.4 on when a priest should start a ballot,
because it affects only how soon a decision comes, and not whether two decisions can differ.

## Decide what to claim

Now for the fourth question: what does the paper promise? In the theater, the seat must never be sold twice. In the
paper, no two ledgers may hold different decrees:

```tla
Consistent == \A p, q \in Priest :
                (nodes[p].outcome # NoDecree /\ nodes[q].outcome # NoDecree)
                  => nodes[p].outcome = nodes[q].outcome
```

You could stop here. But think about when this claim would notice a broken promise. At the moment a priest votes against
his promise, no ledger is wrong yet. The contradiction appears only when both ballots have been counted and written
down, many steps later. The claim tells you that something went wrong, but not where, and if the model is too small to
reach the contradiction, it tells you nothing at all.

It would be better to have a referee who watches every single vote. Lamport has written one: a short module named
`Voting`. It knows neither messages nor crashes nor slips of paper. All it knows is who has voted for what and who has
promised what, and it allows just two moves: to promise a later ballot, and to cast a vote that is safe. If every move
of our priests is a legal move in this simpler game, then they cannot do any harm that `Voting` rules out.

To let the referee watch, we tell him where to look:

```tla
V == INSTANCE Voting WITH Value <- Decree, Acceptor <- Priest,
       Quorum <- {Q \in SUBSET Priest : IsMajority(Q)},
       votes <- votes, maxBal <- [p \in Priest |-> nodes[p].nextBal]

VotingSpec == V!Spec
```

`INSTANCE` imports the module and says what each of its names stands for in our cluster. What `Voting` calls a value is
our decree, and what it calls `maxBal` is our `nextBal`, the promise. For `votes`, the cluster keeps a record of all
votes ever cast. The priests never read it; it exists only for the referee.

`V!Spec` is then the `Spec` of `Voting`, seen through these names. The claim `VotingSpec` says that every step of our
cluster is either a legal step of `Voting` or changes nothing that `Voting` can see. We say that the cluster *refines*
`Voting`. Remember this technique: whenever a simpler algorithm makes the same promise as yours, it can be your referee.

An invariant talks about one state, but this claim talks about steps, so the model lists it as a `PROPERTY`:

```text
INVARIANT TypeOK Consistent OutcomeChosen
PROPERTY VotingSpec
```

`OutcomeChosen` connects the two views: every decree in a ledger has received the votes of a majority in one ballot.

## Check every order of events

The model has three priests, two ballots and two decrees: three servers, two rounds, Ann and Ben. That looks tiny. But
recall that all our trouble in the last chapter needed just two rounds and two names. One ballot would be too few,
since neither rule has anything to do before there is a second one.

The check takes every order of events in this model, every loss, every repetition and every crash, and finds no
mistake:

```text
15662382 states generated, 3085868 distinct states found, 0 states left on queue.
```

Your election had 16,415 states. Here there are three million, and you worked through three stories. That is the
difference between a convincing idea and a checked one.

The check took 7 min 37 s on 8 threads. If you want to repeat it, `--library` tells `tla-rs` where the imported modules
are:

```sh
cd examples/paxos/paxos_single/spec/config
tla-rs MCSynodCluster.tla -config MCSynodCluster.cfg --library .. --library ../lib -workers 8
```

## Break the promise

A check that passes is reassuring only if you know that it could have failed. So let us take the rule *Promise* away, by
setting `Buggy = TRUE`. You know what must happen, because you have seen it in the theater: a slow request from round 0
arrives, server 2 votes although it has promised not to, and the seat is sold twice. Which of the two claims will notice
first, `Consistent` or the referee?

```text
Error: Action property line 174, col 17 to line 174, col 42 of module Voting is violated.
```

The referee does. Line 174 of `Voting` is its `Spec`, and the counterexample ends after 15 steps, at the very moment a
priest votes in ballot 0 after he has promised to join ballot 1. No ledger holds a decree yet. If you let the story from
the theater run to its end, it takes 38 steps until two ledgers contradict each other. The claim `Consistent` would have
shown you the damage, but the referee shows you the step that caused it.

## Trust the Rust

From here on, you are on familiar ground. The generator turns each arm of `Step` into a Rust function. This is the one
by which a priest votes:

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

Put it beside the quotation from the paper, and you can follow the condition from Lamport's text through the
specification into the code. `Buggy` has disappeared on the way, because the model sets it to `FALSE`.

The five checks are those of your election, and their results are recorded in the
[receipt](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/out/paxos_single.receipt.md):
from each of the 3,085,868 states, the Rust reaches the same next states as the specification. The first of the checks
explores the Rust alone, and you can run it yourself. It takes about a second on 16 threads:

```sh
cargo run --release -p paxos_single_check -- plain
```

One check matters more here than it did in Part 1. A priest has so many fields that `Node` contains 419,904,000
different priests. With 235 possible events, that makes more than 98 billion pairs, far too many to try. But recall how
`obligation_steps` works: each arm reads only a few fields, so it is enough to vary those. That leaves 666,838 pairs, and
they take less than a second.

## Ask whether it is still Paxos

All these checks compare the specification with its own claims, or the Rust with the specification. None of them has
read the paper. If you misunderstood Lamport, you now have a flawless implementation of your misunderstanding.

No tool can close this gap, but you can make it easy for a reader to judge. The list of departures helps, and so does a
[table](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_single/paper/TRACEABILITY.md) that
leads from each section of the paper to the lines of the specification and the Rust. The most convincing evidence is to
replay the paper's own scenarios. The example does this in a small handwritten crate,
[`scripted`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_single/scripted). In this scene,
priest 2 has voted for decree 1 in a ballot that was never finished, and priest 1 starts the next ballot and would
like decree 0:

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

Be as honest about the result as about the departures:

- You have not shown that the priests ever decide. They can keep outdoing each other with new ballots, as the
  servers could.
- You have not shown anything about a third ballot or a fourth priest. The model stops before them. For Paxos, there is
  also a proof that covers every number of both, and [a later chapter](beyond-the-bounds.md) explains what it adds.

## Check your understanding

<details>
<summary>Why does <code>nextBal</code> belong in the ledger, but <code>voters</code> on the slip of paper?</summary>

`nextBal` is a promise that others rely on, so forgetting it can lead to two decisions. `voters` only helps a priest to
finish his own ballot. If he forgets it, the ballot fails and someone starts another.

</details>

<details>
<summary>The paper lets a priest choose any decree. How does the model checker try them all, if <code>Step</code> has
only one result?</summary>

The event carries the choice. There is one `StartPolling` event for each majority and each decree, and `Next` offers
every one of them.

</details>

<details>
<summary>Why claim <code>VotingSpec</code>, if <code>Consistent</code> is what you care about?</summary>

`Consistent` fails only when the contradiction stands in the ledgers. `VotingSpec` fails at the first wrong step, so it
finds mistakes earlier, in smaller models, and shows where they happen.

</details>

## Take a paper of your own

You can now do the same with a paper you care about. Start with the problem, as in the last chapter, until you could
explain to a colleague why each rule is there. Then ask the four questions: what a node remembers, which messages it
sends, what else can happen to it, and what the paper promises. Translate action by action, let events carry the
choices, and write down every departure. Look for a simpler algorithm to serve as a referee. Finally, take away a rule
whose purpose you understand, and make sure that the check misses it.

## What comes next

Three servers can now agree on who gets seat 12. But the theater has more than one seat, and deciding each one from
scratch would cost two rounds of messages every time. The next chapter asks how much of this work can be done once and
for all, and the answer leads to Multi-Paxos.
