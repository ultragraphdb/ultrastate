# When the Paper Is Wrong: Viewstamped Replication

Raft became simpler than Paxos because it left something out: the gaps, and the leaders who know too little. How much
further can we go? Two things are still left to question. Do the servers need elections, with candidates and votes? And
do they need a disk?

The disk is the more pressing question. Tonight the theater sells the tickets for its most popular show, and thousands
of people are waiting. Once a server leads, each sale needs only three messages, in Multi-Paxos as in Raft. But before a
server confirms a line, it writes it to the disk, and everyone in the queue waits until the disk is done.

Why did we want that disk in the first place? Because a crash empties a server's memory, and a server that forgets what
it confirmed is dangerous. Yet look at what the group holds together. The same list is in the memory of three servers.
When one of them crashes, the other two still have it. So could the servers leave out the disk, and could a server that
comes back simply ask the others for what it lost?

This is a tempting idea, because no sale would ever wait for a disk again. In this chapter we follow it through, first on
our own and then with a well-known paper that promises exactly this. And this time, the paper is wrong.

## First attempt: come back and carry on

Take away the disks, and see what happens to Ann:

- Server 0 leads. It puts Ann's purchase on line 1, and server 2 confirms it. That makes a majority, so the seat is hers.
- Server 2 crashes and comes back a second later. Its memory is empty.
- Server 1 has heard nothing from server 0 for a while and wants to lead. It asks for the lists of a majority. Server 2
  answers promptly: "My list is empty."

Server 1 now holds two empty lists, its own and that of server 2, and starts to sell. Ann's purchase is gone, although
nobody lied and only one server crashed.

We counted on server 2 to remember, because any two majorities share a server. But a shared server only helps if it still
knows what it did. So a server that comes back must not join in right away. It first has to learn at least as much as it
knew before:

> **Recover.** After a crash, take part in nothing until the others have told you what you may have forgotten.

Before you read on, think about how the server should ask. Whose answer does it need? And when has it heard enough?

## Ask the right servers

The best list is the leader's, because every request goes through the leader. But the server that comes back does not
know who leads. If it asks only one server, it may reach an old leader that has been replaced without noticing, like the
president in the chapter on [Multi-Paxos](multi-paxos.md).

So it asks everyone, and every server that works normally says which round it is in. The leader of a round adds its list.
The server that comes back waits for the answers of a majority, looks for the latest round among them, and takes the list
from the leader of that round. The majority has to consist of *other* servers, since it knows nothing itself. With
three servers, both of the others must answer.

One detail is left. Suppose a server crashes, asks, crashes again, and asks again. Now an answer to its first question
arrives, and it is out of date. So each question carries a number that was never used before, and the answers repeat it.
Such a number is called a *nonce*.

## Take turns at leading

Now for the other question. In Paxos, anyone can start a round and lead it. In Raft, anyone can stand, and the servers
vote. *Viewstamped Replication* has neither candidates nor votes. The servers take turns. Server 0 leads round 0, server
1 leads round 1, server 2 leads round 2, and then it is server 0's turn again. Nobody has to find out who leads: whoever
knows the round knows the leader.

When the leader falls silent, the others move on to the next round in three steps:

1. **Call.** A server that has waited too long enters the next round and calls on the others to follow. Whoever hears
   the call enters the round too and passes the call on.
2. **Letter.** Once a server has also heard the call from another server, it sends its whole list to the new leader. We
   will call this message its letter.
3. **Start.** Once the new leader has letters from a majority, its own included, it picks the best list and sends it to
   everyone.

Which list is the best? The one from the latest round in which its sender still worked normally, and among those the
longest. This is your rule *Adopt*, only that a server now reports its entire list instead of a vote for each line.

Compare this with Raft. There, a server may only lead if its list is good enough. Here, the leader is whoever's turn it
is, and the best list comes to it by letter. And the trap with the four rounds is gone. In Raft, every line has a round
of its own, so a line that a majority had copied could still be too old to win. Here, the list as a whole has a single
round: the latest one in which its owner worked normally. Whoever takes over the leader's list takes over its round as
well. So Ann's line is no longer old once a majority has it, and no extra rule is needed.

And where is the rule *Promise*? Look at step 1. A server that has entered round 1 ignores every message of round 0. So
by writing its letter it promises: "I will never again confirm a sale in round 0." The new leader relies on that. It
starts from the lists in the letters, and a sale that is confirmed in round 0 afterwards would be missing.

## Open the paper

Barbara Liskov and James Cowling describe this protocol in *Viewstamped Replication Revisited* (2012). The original is
from the 1980s, about as old as Paxos, and the authors call their new version simpler and faster. Here is the
dictionary:

| You called it | The paper calls it | Often called |
|---|---|---|
| server | replica | node |
| leader | primary | leader |
| round | view, with a view-number | term, epoch, ballot |
| confirm | `PrepareOk` | acknowledge |
| call | `StartViewChange` | |
| letter | `DoViewChange` | |
| start | `StartView` | |

On its first page, the paper lists what is new. One item is our idea:

> The protocol does not require any use of disk; instead it uses replicated state to provide persistence.

*Replicated state* means that the others still know it. Section 4.3 then describes the recovery much as we worked it out,
and Section 8.2 explains why it is safe. The authors saw the dangerous spot clearly: what if a replica has already sent
its letter, crashes, and forgets that it did? It might come back in the old view and confirm sales there. They even play
through the scenario, and call the result erroneous. Their protection is the round of calls that comes before the
letters:

> These ensure that when a view change happens, at least *f* + 1 replicas already know that the view change is in
> progress. Therefore if a view change was in progress when the replica failed, it is certain to recover in that view or a
> later one.

Here *f* is the number of replicas that may fail. With three replicas, *f* is 1, and *f* + 1 is a majority.

Follow the argument. A replica writes its letter only after it has heard the call from someone else. So a majority has
entered the new view. If the replica crashes now, it asks a majority, and any two majorities share a replica. So someone
will tell it about the new view.

Every step sounds right, and each uses something you have learned yourself. Do you believe it? Take a few minutes with
pen and paper, and try to sell seat 12 twice. You may crash as many servers as you like, but only one at a time.

## Sell the seat twice

Here is how it goes. Server 0 leads view 0, and nothing has been sold yet.

1. Server 1 loses patience and calls for view 1. The call to server 0 gets lost, and the one to server 2 is slow. Then
   server 1 crashes and comes back with an empty memory. It asks the others, and both answer: "We are in view 0, and the
   list is empty." These answers are slow too.
2. The call reaches server 2. It enters view 1, passes the call on, and writes its letter to server 1, the leader of
   view 1: "My list is empty." The call and the letter are on their way.
3. Now the answers reach server 1. It has recovered, in view 0. It no longer knows that it ever called for view 1.
4. Server 2 crashes, comes back, and asks. Servers 0 and 1 both answer: "View 0, empty list." Both tell the truth.
5. The slow messages from step 2 reach server 1. Because of the call, it enters view 1 and writes a letter to itself.
   Together with the letter from server 2, that makes a majority. Server 1 leads view 1, with an empty list.
6. The answers from step 4 reach server 2. It has recovered, in view 0. Server 0, which no message about view 1 has
   reached yet, now sells seat 12 to Ann, server 2 confirms, and that is a majority. **Ann has the seat.**
7. Server 1 sells seat 12 to Ben. Server 2 hears of view 1, enters it, and confirms. That is a majority too. **Ben has
   the seat.**

At no moment was more than one server down. Every server asked as it should, and every answer was true. Look at server
2, though. In step 2 it promised to confirm nothing more in view 0, and in step 6 it confirmed Ann's purchase there. It
broke the rule *Promise*, because it had forgotten the promise.

So where is the hole in the argument? Try to point at the sentence before you read on.

The argument says that a majority already *knows* of the new view when a letter is written. Count them in step 2. Server
2 knows. Server 1 knew when it called, but it crashed before its call arrived. A call proves only that its sender knew
once. Then the two help each other to forget: server 1 recovers with an answer from server 2 that is older than the call,
and server 2 recovers with an answer from server 1, which has already forgotten it. Both have known of view 1, but never
at the same time. **A majority that knew something once is not a majority that still knows it.** With a disk, the two are
the same. Without a disk, the difference costs Ann her seat.

## Let the check find it

You found this story with a hint: you knew that there was a mistake. Normally nobody tells you. You read a convincing
argument by experts and implement it. How would the mistake have come to light?

Open the specification in [`examples/vsr`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/vsr). As always,
begin with what a replica remembers and what of it survives a crash. In Paxos, that was the whole ledger, and in Raft
the round, the vote and the list. Here, the answer is in the arm for `Crash`:

```tla
         THEN [node |-> [Settled(s) EXCEPT !.nonce = @ + 1,
                                           !.view = IF DiskView THEN @ ELSE 0,
                                           !.status = "recovering", !.log = <<>>,
                                           !.commit = 0, !.lastNormal = 0],
```

The log is gone, and so is everything else except the replica's own number and the nonce: `Settled(s)` empties what the
replica had collected, the confirmations, calls, letters and answers, and the other lines clear the rest. The paper
allows a clock as the source of the nonce, and a clock survives a crash as well. Ignore the line with `DiskView` for a
moment. With `DiskView = FALSE` it sets the view to 0, and you have the paper's protocol.

Now we need a claim. "No purchase that was decided ever disappears" sounds simple, but who can say what was decided?
Here the servers forget, and after a few crashes perhaps none of them remembers the sale. We need a witness who never
crashes. So the cluster keeps a record for the claim, as it did for Raft. In `committed`, every decided request is noted
together with its view, and no replica can read it:

```tla
CommittedSurvives ==
  \A i \in Replica : \A n \in 1..Len(committed) :
    (nodes[i].status = "normal" /\ committed[n].view < nodes[i].view)
      => n <= Len(nodes[i].log) /\ nodes[i].log[n] = committed[n].op
```

In words: whoever works normally in a later view has every request that was decided in an earlier view, on the same line.

The model `MCVsrClusterPaper` has three replicas, two views and a list with one line, and replicas 1 and 2 may each crash
once. This command generates the Rust for it, explores every state, and writes the result to
`examples/vsr/out/vsr_paper.exploration.md`:

```sh
make check-vsr-paper
```

Why not `tla-rs`? We tried it. After three minutes it had seen 1.2 million states and not yet come across the mistake,
and we stopped it. The generated Rust went through all 60,273,512 states in 1 min 12 s. At the end stands the result
that nobody wants to see about a published protocol: `CommittedSurvives` is violated, and so is the claim that two
replicas never decide different requests on the same line.

We were not the first to find this. Ellis Michael, Dan Ports, Naveen Kr. Sharma and Adriana Szekeres described the
mistake in 2017, five years after the paper appeared, in
[*Recovering Shared Objects Without Stable Storage*](https://doi.org/10.4230/LIPIcs.DISC.2017.36). Both papers are in
`examples/vsr/paper`. The four examined three protocols that recover without a disk, and found the same kind of mistake in
all three. So this is not a story about
careless authors. The mistake is hard to see, because you have to think of two crashes, a recovery in between, and
messages that arrive much later than expected, all at once. People are bad at this. A model checker is not.

## Repair as little as possible

We could now bring back the disk for everything, and the queue at the box office would be as slow as before. But look
again at what server 2 forgot. It was not the list, because the others still had that. What did it forget that nobody
else could tell it?

Its promise. And the promise is a single number, the view it has entered. If a server writes this number to its disk
before it sends anything in the new view, it can never fall back behind it. That is what `DiskView = TRUE` does. The line
you skipped keeps the view in a crash, and a second line makes use of it, where the recovering replica reads an answer:

```tla
         IF s.status = "recovering" /\ e.x = s.nonce /\ e.v >= s.view
```

The replica is still recovering, and the answer repeats the nonce of its current question (`e.x = s.nonce`): you know
these two conditions. The third is the repair. An answer from a view before my own does not count.

Go back to step 3 of the story with this. Server 1 comes back and knows that it has entered view 1. The two answers come
from view 0, so it ignores them and keeps waiting. The story ends there, and nobody sells the seat twice.

What does the repair cost? The view changes only when the leader does, and that is rare. No sale waits for the disk, so
the idea we started with survives almost completely. The authors knew this solution, by the way. Section 8.2 mentions
that the original protocol needed no round of calls, "by having replicas write the new view number to disk before sending
the DoViewChange messages". The new version replaced the one write that mattered.

## Check, and ask what the check cannot see

With `DiskView = TRUE`, the same model has 18,182,118 states, and every claim holds. The bug you met first has a switch
of its own. With `Buggy = TRUE`, a replica joins in before it has recovered, and after 37 seconds `tla-rs` reports:

```text
Error: Invariant CommittedSurvives is violated.
```

The counterexample has 11 steps, and it is the story of Ann and the empty list from the beginning of this chapter.

You have made it a habit to ask whether a model contains a situation in which a rule makes a difference. Here is how
much depends on that question. There is another model, `MCVsrClusterViews`. It is larger in one respect, because it has
three views instead of two, and it has 115,291,260 states. But only one replica may crash. If you switch off the repair
there, **every claim still holds**.

Imagine you had started with that model and the paper's protocol: a check that takes every state into account, no mistake,
and a paper that explains why there is none. You would have built it. The mistake needs two replicas that crash, and no
number of other states makes up for that.

So be careful about what you leave out of a model. You have to limit it, or the check never ends. But write each limit
down as a sentence that you could say to a colleague: "We have checked what happens if a single server crashes, and only
once." Said like this, it is easy to hear what is missing.

## Trust the Rust

The generated crate passes its five checks. You can run the first one yourself:

```sh
cargo run --release -p vsr_check -- plain
```

This chapter shows what these checks are for, and what they are not for. Suppose you had generated the crate with
`DiskView = FALSE`. Its Rust would do exactly what the specification says, on every state, and it would sell the seat
twice. Comparing the Rust with the specification finds mistakes in the Rust. Only the claims find mistakes in the
protocol. You need both.

And one duty remains with your program. The crate writes nothing to the disk, so the repair is only as good as the code
that calls it:

1. Call `step`.
2. Compare `view()` and `nonce()` of the new node with those of the old one. If either has grown, write it to the disk
   and wait until it is safely there.
3. Only then send the messages.

If you swap the last two, a crash in between brings the paper's mistake back. No check of the crate would notice, because
for the model a step and its messages are one. You have seen this before: it is the order in which your election stored
its vote.

## See how a real database does it

TigerBeetle is a database for financial transactions, and it keeps its replicas in step with Viewstamped Replication. Its
developers worked from the same paper, and they left out its recovery. Their
[notes](https://github.com/tigerbeetle/tigerbeetle/blob/d5d023ae2604145ce32c869dcae6915f3bbe32ec/docs/internals/vsr.md#recovery)
say what they do instead:

> Instead, replicas persist their VSR state to the superblock. This ensures that a recovering replica never backtracks to
> an older view (from the point of view of the cluster).

The *superblock* is a small area on the disk, stored in several copies. It holds what no other replica could give back,
and the view is part of it. TigerBeetle keeps its log on the disk as well, so after a crash it has much less to ask for.

In the [source code](https://github.com/tigerbeetle/tigerbeetle/blob/d5d023ae2604145ce32c869dcae6915f3bbe32ec/src/vsr/replica.zig#L9437),
a comment explains why the view has to be there. You will recognize the story:

> The advertised `view` must never backtrack after a crash. This ensures the old primary is isolated — if a backup's view
> backtracks, it could ack a prepare to the old primary, forking the log.

This is our step 6. Server 2 is the backup whose view goes back, server 0 is the old primary, and the fork consists of
two lists, one with Ann and one with Ben.

Look also at how TigerBeetle makes sure that nobody sends too early. The check is in the one function that every message
to another replica passes through. If a message would announce a view that is not on the disk yet, the function drops
the message. That sounds drastic, but the network may lose messages anyway, so the protocol can cope with it. No other
part of the program has to remember the rule. You can build the program around your own crate in the same way.

Could you really do without any disk? The authors of the 2017 paper show a way. Each replica keeps track of how often
the others have restarted, and messages carry these numbers along. In step 4, server 1 learns that server 2 has
restarted. So when the old letter arrives in step 5, server 1 can tell that it was written before the restart, and it
throws the letter away. This is a different protocol, though. Our specification does not contain it, and nothing in this
chapter has checked it.

## Know what you have not shown

- If two of the three servers are down at the same time, neither can recover, because each needs the answers of two
  others. The group then stops for good, and the list survives only in the memory of the third. This is the price of a
  list without a disk. The paper discusses the danger and advises you to place the servers so that they do not fail
  together.
- No model combines two crashing replicas with three views. We tried, and after 70 seconds the exploration had used 34 GB
  of memory and was not finished. Here too, a proof covers what the models leave out. It holds for every number of views,
  crashes and lines, and for every odd number of replicas, but only with the repair.
- The paper has more to offer: clients that repeat their requests, shorter messages, and replicas that are replaced. The
  specification leaves this out, and the
  [list of departures](https://github.com/ultragraphdb/ultrastate/blob/main/examples/vsr/paper/README.md#departures-from-the-paper)
  says so.

## Check your understanding

<details>
<summary>Server 2 has crashed and is still recovering. Server 1 asks it for its list, because it wants to lead. Why must
server 2 stay silent, even though it could truthfully say "my list is empty"?</summary>

Because server 1 would take the answer to mean that server 2 has confirmed nothing. In fact, server 2 only does not
remember. A true sentence about its memory would be a false sentence about its past.

</details>

<details>
<summary>Why is it enough to store the view number? Why not also the list?</summary>

The others can tell a server what is on the list, because a majority has confirmed every decided request. But what a
server has promised, only the server itself knows for certain. Its message about the promise may still be on the way, and
whoever received it may have crashed since.

</details>

<details>
<summary>With the repair, server 1 crashes in view 1, the view it would lead itself. Servers 0 and 2 are fine. Can it
recover in view 1?</summary>

No. It needs the list from the leader of the latest view, and in view 1 that is server 1 itself. It has to wait until
the others give up on view 1 and move on to view 2. Then server 2 leads, and it can answer.

</details>

<details>
<summary>A colleague shows you a protocol. Its model has ten million states, and all claims hold. What do you ask
first?</summary>

What the model leaves out. How many servers may crash, and how often? How many leaders follow one another? The number of
states tells you how long the computer worked, and not which situations it has seen.

</details>

## What comes next

You have now met three ways to keep a list on several servers, and each left out something that the one before still
needed. The next chapter puts them side by side, and asks what each of them does when things go wrong in the theater.
