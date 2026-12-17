# Why Agreement Is Hard

Imagine a theater that sells its seats online. One server keeps the list of sold seats, and that works well until
the evening when the server breaks. Nobody can buy a ticket any more. If its disk is gone too, nobody even knows who
owns seat 12.

So the theater buys two more servers, and each of the three keeps a copy of the list. When one breaks, the other two
carry on. But the copies bring a problem that the single server never had. Ann and Ben both want seat 12, at the same
moment. Ann's request reaches server 0 first, Ben's reaches server 1 first. If each server writes down whatever it
hears first, the copies disagree, and two people will show up for the same seat.

The single server settled this without noticing: one request came first, and that was that. Three servers have to
settle it together. They must choose one of the two names, and all of them must stick to that choice.

This problem is called *consensus*. It looks small, because it decides only one question. But the whole list of sales
is nothing more than one such decision after another, so whoever can make one decision reliably can build the rest on
top.

Every protocol in this part of the book solves this problem, and at first sight they all look needlessly complicated.
So before you meet one, try to solve it yourself. We start with the obvious solution, find out where it breaks, repair
it, and look for the next weakness. After a few repairs, you will have arrived at the idea behind Paxos, and you will
know what each part of it is for.

## What makes it hard

Three people in a room would solve this in seconds. Servers have a harder time, for two reasons. Any of them can
crash at any moment, and if it comes back, it remembers only what it wrote to its disk. And they learn about each
other only through messages, which can be slow, get lost, or arrive twice.

Taken together, these two facts lead to the real difficulty. Suppose server 0 asks server 2 something and hears
nothing. Perhaps server 2 has crashed. Perhaps the question is still on its way. Or perhaps server 2 received it, acted
on it, and only its answer got lost. Server 0 cannot tell these cases apart, so whatever it does next must be right in
all of them. **Silence tells you nothing.** Keep this sentence in mind, because it is behind most
of the trouble below.

Before we try anything, let us agree on what a solution must achieve:

1. **It never contradicts itself.** Once Ann has been told that the seat is hers, no server may ever give it to Ben.
2. **It never gets stuck.** As long as two of the three servers are running, it must still be possible to decide.

Either one is easy alone. A group that never decides anything never contradicts itself, and a group in which every
server decides for itself never gets stuck. The difficulty is to have both.

## First attempt: one server decides

The simplest idea is to put server 0 in charge. Everyone sends their requests there, the first one wins, and server 0
tells the others.

There are never two decisions, so the first requirement holds. But what if server 0 crashes? The others cannot simply
take over, because server 0 may have promised Ann the seat just before it fell silent. All they can do is wait. We have
three servers now, and we still depend on one.

## Second attempt: a majority decides

Then no single server may be indispensable. Let the servers vote, each of them once, and let a name win when two of
the three have voted for it. One server can now be missing.

Can Ann and Ben both win? Ann would need two servers, and so would Ben. But there are only three, so at least one
server would have to be in both groups, and it would have voted twice. This observation will carry us through the whole
chapter: **any two majorities share a server.**

You have already built this solution. It is the election from Part 1, except that its nodes voted for a leader instead
of a ticket holder. The model checker confirmed that it never elects two leaders, so the first requirement holds. What
about the second? Try it. Let each node campaign while it is alone, so that it can only vote for itself:

```sh
mkdir -p target/split
cargo run -p election_node -- 0 target/split
```

Wait until the node has voted for itself, then stop it with <kbd>Ctrl</kbd>+<kbd>C</kbd>. Do the same with node 1 and
node 2. Now start all three, each in a terminal of its own, and wait for a leader:

```text
node 0: voted for 0, has the votes of 0
node 1: voted for 1, has the votes of 1
node 2: voted for 2, has the votes of 2
```

You can wait as long as you like. All three nodes are running and all messages arrive, yet nobody will ever lead,
because every node has given away its only vote.

Did the model checker miss this? No. Your specification claimed that there is never a *second* leader, and that is
still true. It never claimed that there would be a first.

## Third attempt: vote again

If the trouble is that a vote is gone once it is given, then let the servers vote again. We number the rounds, so that
nobody confuses an old vote with a new one. In each round, one server proposes a name and every server may vote for it
once. If a round leads nowhere, any server may start a higher one. So that two servers never start the same round,
each gets its own numbers: rounds 0, 3, 6 and so on belong to server 0, rounds 1, 4, 7 to server 1, and rounds
2, 5, 8 to server 2.

Now the group can always try again. But watch what happens:

- **Round 0.** Server 0 proposes Ann. Servers 0 and 2 vote for her, which is a majority. Server 0 tells Ann that the
  seat is hers, and then it crashes.
- **Round 1.** Server 1 has heard nothing of all this. It notices the silence, starts a round of its own and proposes
  Ben. Servers 1 and 2 vote for him, which is a majority as well.

Seat 12 is sold twice. We have gained the second requirement and lost the first.

Server 1 did nothing careless. It could not know better, but it could have asked. Before you read on, think about it
for a moment: what should server 1 have asked, and whom, now that server 0 no longer answers?

## The first rule: ask before you propose

Server 1 should have asked whether anyone has already voted. It need not reach all servers for that, and it must not
depend on all of them, since one may be down. A majority is enough, because any two majorities share a server. If some
majority has voted for Ann, then whichever majority server 1 asks, at least one server in it voted for her. Here it is
server 2, and it answers: "I voted for Ann in round 0."

What should server 1 make of this answer? It still does not know whether Ann has won. Server 2 knows only its own vote,
and server 0 is silent. Perhaps Ann has the seat, perhaps she was one vote short. Only one response is right in both
cases: to propose Ann as well. If she has won, the new round confirms it. If she has not, no harm is done, because the
servers do not care who gets the seat. They only care that they all say the same.

If the answers name votes from several rounds, the latest one counts. The server that started that round followed the
same rule, so its proposal already takes the earlier rounds into account.

> **Adopt.** Before you propose, ask a majority for their latest vote. Propose the name in the latest of these votes.
> Only if nobody has voted may you choose freely.

## The second rule: make the answer last

One hole remains, and again silence is behind it. This time, server 0 is not down, only slow:

- **Round 0.** Server 0 proposes Ann and votes for her. Its request to server 2 is still on the way.
- **Round 1.** Server 1 asks servers 1 and 2. Both say truthfully that they have never voted. So server 1 may choose
  freely, and it decides to propose Ben.
- **Round 0 again.** The slow request reaches server 2, which votes for Ann. With server 0, that makes a majority.
- **Round 1 again.** Servers 1 and 2 vote for Ben, which makes another majority.

Everyone followed the first rule, and the seat is sold twice all the same. Server 2 told the truth, but its answer did
not stay true. Think again before you read on: server 2 is the only one that sees both rounds. What should it have done
differently?

It should have turned the late request away. When it answered server 1, round 1 had begun, and round 0 should have been
over for it:

> **Promise.** When you answer the question for a round, promise never again to vote in an earlier one.

With this promise, the answer stays true. Server 2 refuses to vote in round 0, Ann is one vote short, and Ben gets the
seat.

A promise is worth nothing if a crash erases it. So a server writes it to its disk before it answers, just as your
election stored the vote before it sent the message.

## This is Paxos

Put the two rules together, and each round has two halves:

1. **Ask.** A server starts a round and asks the others to take part. Each of them promises to vote in no earlier
   round, and reports its latest vote.
2. **Propose.** Once a majority has answered, the server proposes a name, chosen by the rule *Adopt*. The others
   vote for it, unless they have promised to take part in a later round. When a majority has voted, the name is
   decided.

Let us send Ann and Ben through it one last time. In round 0, servers 0 and 2 vote for Ann, server 0 tells her, and it
crashes. Server 1 wants the seat for Ben and starts round 1. It asks servers 1 and 2, learns of the vote for Ann, and
must propose her. Servers 1 and 2 vote, and Ann is decided once more. Ben is told that the seat is taken, although the
only server that knew of the decision is gone.

Does the group ever get stuck? Not the way your election did, because any server can always start a higher round. But
two servers can keep getting in each other's way: each new round makes the other one's round worthless before it
finishes. In practice, servers wait for a random time before they try again, and one of them gets through. No protocol
can rule this out completely, as long as messages may take arbitrarily long. This was proved in 1985. That is why the
second requirement says that a decision must stay *possible*, and not that it will come by tonight.

## Check your understanding

Try to answer each question before you open it.

<details>
<summary>Why is it enough to ask a majority, and not everyone?</summary>

A decision needs the votes of a majority, and any two majorities share a server. So if a decision has been made, at least
one of the servers asked voted for it and reports it.

</details>

<details>
<summary>Server 1 learns of a vote for Ann but cannot tell whether she has won. Why does it propose her anyway?</summary>

Because it is right in both cases. If she has won, any other name would contradict the decision. If she has not, she is
as good a choice as Ben.

</details>

<details>
<summary>What goes wrong if a server forgets its promise in a crash?</summary>

The same as if it had never promised. A late request from an earlier round arrives, the server votes, and that round can
still succeed with a different name.

</details>

## What comes next

You now have an idea that convinces you. But a convincing idea is where many protocols went wrong, because the
trouble hides in the order of events that nobody thought of. You have seen three such orders in this chapter, and you
know from Part 1 how to look for the rest.

The next chapter opens the paper that introduced Paxos, turns it into a specification, and checks every order of events.
