# Deciding Again and Again: Multi-Paxos

The theater's three servers can now agree on who gets seat 12. But a theater has hundreds of seats, and its servers
hear more than purchases. Ann returns seat 12 because she is ill. Ben has been waiting for it and buys it a minute
later. The director blocks the front row for the press.

What exactly should the servers agree on now? Deciding each seat separately, as we did with seat 12, is not enough.
Suppose one server hears of Ann's return first, and another hears of Ben's purchase first. The one sells Ben the seat,
and the other turns him away because the seat is still taken. Both know the same two requests, and yet they disagree,
because they do not know them in the same *order*.

So let the servers agree on a list. The first request stands on line 0, the second on line 1, and so on. If all three
hold the same list and work through it from top to bottom, they arrive at the same result, whatever the requests
mean. Many replicated databases work this way, and they call the list a *log*.

That turns our new problem into one you have already solved. "What stands on line 0?" is a single decision, and so is
"What stands on line 1?".

## First attempt: Paxos for every line

Take the protocol from the last chapter and run it once for each line. Every line has its own rounds, its own promises
and its own votes. No two servers can disagree about a line, because the lines know nothing of each other, and you have
checked what happens on one of them.

It is only slow. Count the messages that have to travel one after the other before a line is finished: the question,
the answer, the proposal, the vote, and the news of the decision. That makes five. Before the answer and again before
the vote, a server also has to wait for its disk. Everyone who buys a ticket waits for all of this.

Now look over server 0's shoulder while it takes care of one request after another, undisturbed by the others:

> "I start a round on line 5. What was your latest vote there?" – "I have none."\
> "Vote for Ann's request on line 5." – "Done."\
> "I start a round on line 6. What was your latest vote there?" – "I have none."\
> "Vote for Ben's request on line 6." – "Done."

Before you read on: which part of this conversation could you do without? And what would server 0 have to say at the
beginning, so that it can leave this part out?

## Ask once, for every line

Server 0 asks the same question again and again and gets the same answer. It can ask once, for all lines together, and
even for those that nobody has used yet:

> "I start round 0, on every line. Where have you voted, and for what?"

This works because the question does not mention a request. Paxos asks first and chooses afterwards, so server 0 need
not know what it will write on line 600 when it asks about line 600. The answer stays short enough, since a server can
only have voted on finitely many lines. And a single promise covers them all: never again to vote in an earlier round,
on any line.

Once a majority has answered, server 0 is the *leader*. Each new request now costs only the second half: the proposal,
the vote and the news. Three messages instead of five, and only one wait for the disk. The two rules still protect
every line, because nothing has changed for the single line. It merely got its question answered in advance.

If the leader falls silent, another server asks the question with a higher round number. As soon as a majority has
promised, that server leads.

This is the whole idea of *Multi-Paxos*, and many explanations stop here. But they stop too early, because a change of
leader hides two traps. Both look harmless, so let us walk into them.

## The first trap: an answer that leaves something out

After a year, the list has a million lines. A new leader knows nearly all of them, and it would be a waste to send them
again. So the leader says how far its own list is complete: "I know everything up to line 4. What do you have after
that?"

Suppose server 0 receives this question from server 1. Server 0 knows that line 5 is decided: servers 0 and 2 have
voted for Ann. On line 6 it has voted for Ben, but does not know the outcome. The programmer of server 0 thinks: "Line
5 is finished, so nobody needs to vote on it any more. I will report my vote on line 6."

Put yourself in the place of server 1, which receives this answer. What does it conclude about line 5?

It concludes that nobody has voted there. The news about Ann's line has not reached it yet, server 2 is down, and
server 0 does not mention it. So line 5 looks free, and the rule *Adopt* allows server 1 to write whatever it likes
there. Ann's purchase disappears.

The programmer confused two lists. What matters is not what server 0 has finished, but what server 1 does not know. So
the answer must cover every line after line 4: for a decided line the decision, and for any other line the latest vote.

## The second trap: a gap in the list

A leader need not finish one line before it starts the next. Suppose server 0 proposes two requests at once: Dora buys
seat 3 on line 5, and Ann returns seat 12 on line 6. The messages about line 5 get lost, those about line 6 arrive,
and server 0 crashes. Server 1 takes over and learns of a vote on line 6, but of none on line 5.

Line 6 is clear: server 1 must adopt Ann's return. Line 5 is free. At this moment Ben, who has heard that Ann is ill,
asks for seat 12. May server 1 put his purchase on line 5?

As far as agreement goes, it may, since nobody has voted there. But read the list from top to bottom, as the servers
will. Ben's purchase now stands *before* Ann's return. Every server will turn him away, because the seat is still taken
at that point, although he asked for it afterwards. The servers agree perfectly, and they agree on a history that never
happened.

Leaving line 5 empty does not help either. The servers would have to stop there, because someone might still fill it.
So the leader fills the gap itself, with an entry that does nothing, usually called a *no-op*. Ben's purchase goes on
line 7.

For every line, then, the leader follows three rules, in this order:

1. If someone has voted on this line, propose the latest vote.
2. If not, but a later line is already in use, propose a no-op.
3. If no later line is in use either, the line can take a new request.

## Open the paper

You already have the right paper. Multi-Paxos is Section 3.1 of *The Part-Time Parliament*, little more than a page
long. The priests have become legislators, and the dictionary gets a few more words:

| You called it | The paper calls it | Often called |
|---|---|---|
| server | legislator | node, replica |
| line of the list | decree number | slot, index, instance |
| leader | president | leader |
| request | decree | command, value |
| no-op | olive-day decree | no-op |

The last one deserves a smile. To fill a gap, the president passes the decree "The ides of February is national olive
day", which "made absolutely no difference to anyone in Paxos".

Look for your traps while you read. The gap has a story of its own, about two decrees on a late Friday afternoon. The
first trap is easy to miss, since the paper spends only one sentence on it: the legislator tells the president about the
decrees "that already appear in *q*'s ledger (in addition to sending the usual LastVote information for decrees not in
his ledger)".

You will also notice what is missing. For the single decision, an appendix listed every action. Here the paper says that
the Paxons "never bothered writing a precise description of the parliamentary protocol because it was so easily derived
from the Synod protocol". You have just seen two places where it is not so easy. This time, the specification has to
provide the precision that the paper leaves out.

You find it in [`examples/paxos/paxos_multi`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/paxos/paxos_multi).

## Sort the memory

The specification starts where the last one ended. The ledger of a priest had five fields: `outcome`, its decision;
`lastTried`, the last ballot it started; `nextBal`, its promise; and `prevBal` with `prevDec`, its latest vote. Now
there are many lines. Which of these fields does a legislator need once, and which does it need for every line? Decide
before you open the solution.

<details>
<summary>Solution</summary>

```tla
         \* the ledger, kept across a crash
         outcome : [Number -> OptDecree], lastTried : OptBallot,
         nextBal : OptBallot, prevBal : [Number -> OptBallot],
         prevDec : [Number -> OptDecree],
```

`[Number -> OptDecree]` holds one decree for each line. Decisions and votes belong to a line, so there is one for each.
The ballot and the promise exist only once.

This one promise is the entire saving. With a promise for each line, you would be back at the first attempt.

</details>

## Translate the leader's rules

When the president proposes something, the event `Propose` names the line `num` and the request `d`. The arm first works
out which decree belongs there:

```tla
         LET dec == IF s.maxVote[e.num].dec # NoDecree
                    THEN s.maxVote[e.num].dec
                    ELSE IF \E k \in Number : k > e.num /\ Taken(s, k)
                    THEN OliveDay
                    ELSE IF /\ e.d # OliveDay
                            /\ \A k \in Number : k < e.num => Taken(s, k)
                    THEN e.d
                    ELSE NoDecree
```

Here `maxVote` holds the latest vote reported for each line, and `Taken(s, k)` says that line `k` is in use. Read the
three branches from top to bottom, and you will find your three rules. The third is a little stricter than ours: a new
request goes on a line only if all lines before it are in use, so that a president never creates a gap by skipping one.

The first trap is just as easy to find. This is what a legislator reports about line `k` when the president knows
everything up to line `n`:

```tla
Reported(s, n, k) ==
  IF k <= n \/ s.outcome[k] # NoDecree THEN NoVote
  ELSE [bal |-> s.prevBal[k], dec |-> s.prevDec[k]]
Known(s, n, k) == IF Buggy \/ k <= n THEN NoDecree ELSE s.outcome[k]
```

`Reported` is the vote, and it stays silent about a line that is already decided. That is safe only because `Known`
passes on the decision instead. With `Buggy = TRUE`, `Known` is silent as well, and you get the programmer who confused
the two lists.

## Make the model small enough

With every field that exists once for each line, the number of states multiplies. Translated action by action, as in
the last chapter, this protocol would have more states than you could wait for. So the specification merges steps that
belong together. A legislator who receives `NextBallot` notes its promise and answers in a single step, where the priest
took two.

Is that still honest? Merging two steps hides every order of events in which something happens in between. So ask what
could happen there, and whether anyone could tell the difference. Between the promise and the answer, the legislator
might crash. Then the promise is in its ledger, and no answer arrives. For everyone else this looks exactly like an
answer that got lost, and the network already covers that case. Or it might hear of a decision in between, which its
answer would then include. But the same news is on its way to the president anyway. So this merge costs nothing.

Not every merge is free. In this model, the first majority that answers also becomes the quorum that votes.
A real president could wait for a third answer, and the model does not cover that. Such a loss belongs in the
[list of departures](https://github.com/ultragraphdb/ultrastate/blob/main/examples/paxos/paxos_multi/paper/README.md#departures-from-the-paper),
together with the reason why you accept it.

## Claim what the paper promises

The most important claim is the old one, now made for every line: no two ledgers hold different decrees under the same
number. The referee `Voting` is back too, with one copy for each line.

The paper promises one thing more. It concerns the order of the list, which we worried about in the second trap:

> If decrees A and B are important and decree A was passed before decree B was proposed, then A has a lower decree
> number than B.

"Important" means: not a no-op. The sentence sounds obvious, and the paper gives a short argument for it. A new
president asks a majority before proposing anything, so it must have learned about every decree that was passed
before. Do you agree?

The specification states this sentence, read literally, as `OrderingAsStated`, and the check finds that it is false:

1. Legislator 0 starts ballot 0 and gets its answers from a majority. It is president, and line 0 is free.
2. Legislator 1 starts ballot 1 and gets its answers too. Now it is president, and it passes Ann's request on line 0.
3. Legislator 0 has heard nothing of this. It still believes that it is president, and it proposes Ben's request on
   line 0.

Ann's request was passed before Ben's was proposed, but it does not have a lower number. Both have number 0. The paper's
argument has a hole: the answers that legislator 0 received were correct when it got them, and out of date when it used
them.

Does Ann lose her seat? No. Any majority that could vote for Ben contains someone who has promised ballot 1 and will
refuse. The sentence is false, but the protocol is safe. What really holds is a more careful version, and the
specification claims it as `Ordering`: a new request gets a higher number than every important decree that was decided
in an *earlier ballot*.

It is worth remembering why the sentence fails, because the reason has nothing to do with paper or priests. **A leader
cannot know whether it still leads.** Suppose a customer asks server 0 whether seat 12 is free. If it answers from its
own list, the answer may be hours old, because server 1 has been selling seats in the meantime. It has to ask a
majority first. Real databases have been caught making exactly this mistake.

## Check, and ask what the check cannot see

The model has three legislators, two ballots and two lines. All claims hold, except of course `OrderingAsStated`, which
has a run of its own:

```text
21995972 states generated, 3058495 distinct states found, 0 states left on queue.
```

This took 5 min 7 s on 8 workers; the refinement of `Voting` takes a run of its own for each line, of about 20 minutes.
But before you trust the result, go through the leader's rules once more. One word in them is never put to the test by
a model with only two ballots. Can you find it?

It is the word *latest*. The president of ballot 1 can only hear of votes from ballot 0, because there is no other
earlier ballot. It never has to choose between an older and a newer vote. If you replaced "the latest vote" with "any
vote", this model would still pass, and so would the model of the last chapter.

So there is a second model, with three ballots and, to keep it small, only one line. It has 12,122,963 states and passes
as well, after 15 minutes on 16 workers. And when the rule is replaced by "whichever vote arrives last", it fails, as it
should.

Make this a habit. For every rule of your protocol, ask whether your model contains a situation in which the rule makes
a difference. If it does not, a passing check says nothing about that rule.

## Walk into the first trap

Now set `Buggy = TRUE`, so that legislators keep silent about decided lines. After 12 seconds, the check reports:

```text
Error: Invariant Ordering is violated.
```

The counterexample has 16 steps. At its end, legislator 1 treats line 0 as free, although ballot 0 has decided it.

The careful version of the paper's sentence has caught the bug early. With `Consistent` as the only claim, the check
needs 2 min 38 s, and the counterexample has 22 steps. It is a story you could tell at the box office, because both
traps meet in it. Legislator 0 passes Ann's request on line 0 and starts on line 1. Then legislator 1 takes over. It
is told about line 1, but not about line 0, so it sees a gap, and it fills it with the olive-day decree. One list says
that Ann has bought a ticket, and the other says that nothing happened.

## Trust the Rust

The generated crate looks familiar, with one difference. A president sends its proposal to all legislators in one
step, so `step` can now return up to three messages. They come in an array of fixed size, and the core still allocates
nothing.

The five checks pass, and you can run the first one yourself:

```sh
cargo run --release -p paxos_multi_check -- plain
```

The check `obligation_steps` is worth a second look. For the single decision, 666,838 pairs of a node and an event
were enough, and they took less than a second. Here the check needs 1,408,735,906 pairs and more than seven minutes.
The reason is the arm `LastVote`. It reads a message full of votes and decisions, one of each for every line, and
compares them with what the president has gathered so far, again line by line. The check must try every combination.
If a check of yours becomes slow, look for the arm that reads the most.

## Know what you have not shown

- Nothing here says who should lead, or that anyone ever succeeds. The model lets each legislator start a ballot it
  owns whenever it likes. That is enough to show that no harm is done, however badly the leader is chosen.
- No model lets the same legislator start two ballots, since that would take too many states. If it forgot to clear its
  slip of paper in between, no check would notice. The specification does clear it, and here again a proof covers what the
  models leave out.
- A real list grows forever, and real groups replace their servers. The paper discusses both in Section 3.3, and this
  specification leaves them out.

## Check your understanding

<details>
<summary>Why can a leader ask about lines that nobody has used yet?</summary>

Because the question does not contain a request. A server only promises to ignore earlier rounds and reports its votes,
and for an unused line there is nothing to report. The leader chooses the request later.

</details>

<details>
<summary>A new leader knows lines 0 to 4. It learns of a vote on line 7 and of nothing else. What does it propose on
lines 5 to 8?</summary>

On line 7, it adopts the reported vote. Lines 5 and 6 are gaps before a line in use, so they get a no-op. Line 8 is the
first that can take a new request.

</details>

<details>
<summary>A leader was cut off from the network for an hour. A customer asks it whether seat 12 is free, and its list says
yes. May it say so?</summary>

No. Another server may lead by now and may have sold the seat. The leader must first hear from a majority that it still
leads, and after an hour without a network it probably does not.

</details>

## What comes next

Asking once for all lines was a simple idea. Yet look at what a new leader has to do by now: ask for the votes on every
line it does not know, adopt the latest ones, and fill the gaps. Each of these steps held a trap, and after all of them
it still cannot be sure that it leads.

You are not alone if you find this hard to keep in your head. Two researchers struggled so much with Paxos that they
designed a protocol of their own, with one goal above all others: that people can understand it. The next chapter turns
to Raft, and asks how simple a protocol can become.
