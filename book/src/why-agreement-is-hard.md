# Why Agreement Is Hard

A theater sells its seats online. One server keeps the list of sold seats, which works until the evening the server
breaks. Nobody can buy a ticket, and if the disk is gone too, nobody knows who owns seat 12.

So the theater adds two servers, and each of the three keeps a copy of the list. When one breaks, the other two carry
on. But the copies bring a problem the single server never had. Ann and Ben want seat 12 at the same moment. Ann's
request reaches server 0 first, Ben's reaches server 1 first. If each server records whatever it hears first, the
copies disagree, and two people show up for one seat.

The single server settled this implicitly: one request came first. Three servers must settle it together. They must
choose one of the two names, and every server must stick to that choice.

This is *consensus*. It decides a single question, but a list of sales is just one such decision after another, so a
group that can make one decision reliably can build the rest on top.

Every protocol in this part of the book solves this problem, and each looks needlessly complicated at first sight. This
chapter therefore derives the solution: start with the obvious design, find where it breaks, repair it, and repeat. A
few repairs lead to the idea behind Paxos, and to the reason for each of its parts.

## The constraints

Two facts make the problem hard. A server can crash at any moment, and when it comes back, it remembers only what it
wrote to its disk. And servers learn about each other only through messages, which can be delayed, lost or duplicated.

Together they produce the central difficulty. Server 0 asks server 2 something and hears nothing. Server 2 may have
crashed, the question may still be in transit, or server 2 may have acted on it and only its answer was lost. Server 0
cannot tell these cases apart, so whatever it does next must be correct in all of them. **Silence carries no
information.** Most of the failures below follow from this.

A solution must satisfy two requirements:

1. **Safety: it never contradicts itself.** Once Ann has been told that the seat is hers, no server may give it to Ben.
2. **Liveness: it does not get stuck.** While any two of the three servers run and can talk, a decision must remain
   possible.

Either one alone is trivial. A group that never decides is safe, and a group in which every server decides alone is
live. The difficulty is to have both.

## First attempt: one server decides

Put server 0 in charge. All requests go there, the first one wins, and server 0 informs the others.

There is only ever one decision, so the design is safe. But if server 0 crashes, the others cannot take over: server 0
may have promised Ann the seat just before it fell silent, and silence carries no information. All they can do is wait.
Three servers, and the group still depends on one.

## Second attempt: a majority decides

So no single server may be indispensable. Let each server vote once, and let a name win when two of the three have
voted for it. One server can now be missing.

Can Ann and Ben both win? Each would need two votes, and with three servers, at least one server would be in both
groups and have voted twice. This observation carries the rest of the chapter: **any two majorities share a server.**

You have built this design already. It is the election from Part 1, with a ticket holder instead of a leader. The model
checker confirmed that it never elects two leaders, so it is safe. Is it live? Let each node campaign while it is
alone, so that it can vote only for itself:

```sh
mkdir -p target/split
cargo run -p election_node -- 0 target/split
```

Wait until the node has voted for itself, then stop it with <kbd>Ctrl</kbd>+<kbd>C</kbd>. Do the same with nodes 1 and
2. Now start all three, each in its own terminal:

```text
node 0: voted for 0, has the votes of 0
node 1: voted for 1, has the votes of 1
node 2: voted for 2, has the votes of 2
```

No node will ever lead. All three run and every message arrives, but each node has spent its only vote.

The model checker did not miss this. The specification claimed that there is never a *second* leader, which is still
true. It never claimed that there would be a first: `OneLeader` is a safety property, and this is a liveness failure.

## Third attempt: vote again

If the trouble is that a vote, once given, is gone, let the servers vote again. Number the rounds, so that nobody
confuses an old vote with a new one. In each round, one server proposes a name and every server may vote for it once.
If a round leads nowhere, any server may start a higher one. To keep two servers from starting the same round, each
owns its numbers: rounds 0, 3, 6, … belong to server 0, rounds 1, 4, 7, … to server 1, and rounds 2, 5, 8, … to
server 2.

The group can now always try again. But consider this run:

- **Round 0.** Server 0 proposes Ann. Servers 0 and 2 vote for her, a majority. Server 0 tells Ann the seat is hers,
  then crashes.
- **Round 1.** Server 1 has heard none of this. It notices the silence, starts a round and proposes Ben. Servers 1 and
  2 vote for him, also a majority.

Seat 12 is sold twice. The design has gained liveness and lost safety.

Server 1 acted on what it knew. It could not have known better, but it could have asked. Before reading on, consider
what it should have asked, and whom, given that server 0 no longer answers.

## The first rule: ask before you propose

Server 1 should have asked whether anyone has voted. It need not reach every server, and must not depend on all of
them, since one may be down. A majority suffices, because any two majorities share a server. If some majority voted for
Ann, every majority server 1 can ask contains at least one server that voted for her. Here that is server 2, and it
answers: "I voted for Ann in round 0."

That answer does not tell server 1 whether Ann won. Server 2 knows only its own vote, and server 0 is silent; Ann may
hold the seat or may have been one vote short. One response is correct in both cases: propose Ann as well. If she won,
the new round confirms it. If she did not, nothing is lost, because the protocol does not care who gets the seat, only
that every server says the same.

If the answers report votes from several rounds, the latest counts. The server that started that round followed the
same rule, so its proposal already accounts for the earlier rounds.

> **Adopt.** Before you propose, ask a majority for their latest vote. Propose the name in the latest of these votes.
> Only if nobody has voted may you choose freely.

## The second rule: make the answer last

One hole remains, and silence is again behind it. This time server 0 is not down, only slow:

- **Round 0.** Server 0 proposes Ann and votes for her. Its request to server 2 is still in transit.
- **Round 1.** Server 1 asks servers 1 and 2. Both truthfully report that they have never voted, so server 1 may choose
  freely, and proposes Ben.
- **Round 0, continued.** The slow request reaches server 2, which votes for Ann. With server 0, that is a majority.
- **Round 1, continued.** Servers 1 and 2 vote for Ben, another majority.

Every server followed *Adopt*, and the seat is sold twice. Server 2 answered truthfully, but its answer did not stay
true. Server 2 is the only one that sees both rounds. What should it have done differently?

It should have rejected the late request. Once it answered for round 1, round 0 should have been closed to it:

> **Promise.** When you answer the question for a round, promise never again to vote in an earlier one.

With the promise, the answer stays true. Server 2 refuses to vote in round 0, Ann is one vote short, and Ben gets the
seat.

A promise is worthless if a crash erases it, and so is a vote, since *Adopt* relies on the answer "I voted for Ann". So
a server writes each to disk before it tells anyone, just as the election stored its vote before sending the message.

## This is Paxos

Combined, the two rules give each round two phases:

1. **Prepare.** A server starts a round and asks the others to join. Each promises to vote in no earlier round, and
   reports its latest vote.
2. **Accept.** Once a majority has answered, the server proposes a name, chosen by *Adopt*. The others vote for it,
   unless they have promised to join a later round. When a majority has voted, the name is decided.

Run Ann and Ben through it once more. In round 0, servers 0 and 2 vote for Ann, server 0 tells her, and it crashes.
Server 1 wants the seat for Ben and starts round 1. It asks servers 1 and 2, learns of the vote for Ann, and must
propose her. Servers 1 and 2 vote, and Ann is decided again. Ben is told the seat is taken, although the only server
that knew of the decision is gone.

Is the protocol live? It cannot get stuck the way the election did, because any server can always start a higher round.
But two servers can keep preempting each other, each new round invalidating the other's before it finishes. In practice,
servers wait a random time before retrying, and one usually gets through. No protocol can rule this out entirely while
messages may take arbitrarily long: Fischer, Lynch and Paterson proved in 1985 that no deterministic protocol guarantees
both safety and termination in an asynchronous system where even one process may crash. That is why the liveness
requirement asks only that a decision stay *possible*.

## Check your understanding

<details>
<summary>Why is it enough to ask a majority, and not everyone?</summary>

A decision needs the votes of a majority, and any two majorities share a server. So if a decision has been made, at
least one server asked voted for it and reports it.

</details>

<details>
<summary>Server 1 learns of a vote for Ann but cannot tell whether she has won. Why does it propose her anyway?</summary>

Because that is correct in both cases. If she has won, any other name would contradict the decision. If she has not,
she is as good a choice as Ben.

</details>

<details>
<summary>What goes wrong if a server forgets its promise in a crash?</summary>

The same as if it had never promised. A late request from an earlier round arrives, the server votes, and that round
can still succeed with a different name.

</details>

## What comes next

You now have a design that convinces you. Convincing designs are where many protocols went wrong, because the failures
hide in orders of events nobody considered. This chapter examined three such orders; Part 1 showed how to examine all
of them.

The next chapter opens the paper that introduced Paxos, turns it into a specification, and checks every order of
events.
