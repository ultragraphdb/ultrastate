# Simple, but Not Too Simple: Raft

A new colleague joins the theater's team, and you explain how the three servers keep their list. Rounds and promises go
down well. Then you come to the change of leader. The new leader asks a majority where it has voted and for what. It
adopts the latest vote on this line, fills a gap on that one, and only then may it sell a ticket. Your colleague frowns:
"Why does it have to be so complicated?"

You could answer that the problem is hard. But the question deserves a better look. Which of these difficulties come
from the problem, and which come from our solution?

## Find the source of the trouble

Go back to the two traps of the last chapter. In the first, an answer left something out, and the new leader overwrote a
sale. This could only happen because the new leader knew less than the others and had to ask. In the second, a gap in
the list let Ben's purchase slip in before Ann's return. This could only happen because the servers may finish line 6
before line 5.

So both traps go back to a freedom that we gave the servers without thinking much about it. Let us take both away:

> **No gaps.** A list only grows at its end, one line after the other.
>
> **Only the well informed lead.** Whoever leads already has every decided line.

Now a new leader has nothing to ask and nothing to fill. The list flows in one direction, from the leader to the others,
and if a server's list differs from the leader's, the leader is right. That is a protocol you can explain over coffee.
We only have to find out how to keep the two rules.

## Elect a leader

You have already built an election, in the first part of this book. A node asks the others for their votes, every node
votes once, and whoever has a majority leads. There can never be two leaders, because two majorities share a node, and
that node has only one vote.

But your election could take place only once. If every node voted for itself, it was stuck, and nobody could ever
replace a leader that crashed. By now you know the remedy: number the rounds. Each server has one vote *per round*. If a
round ends without a leader, or if the leader falls silent, somebody stands for election in the next round. And whoever
hears of a later round enters it and gives up what it was doing, even a leader.

One nuisance is left. If all three servers stand at the same moment, each votes for itself, and the round is lost. So
each server waits for a random time before it stands, and usually one of them is first. Notice what depends on chance
here and what does not. With bad luck an election takes longer, but there are never two leaders in one round.

## Copy the list

The leader writes each new request at the end of its own list and sends it to the others. How does a server notice that
it has missed a line? The leader also tells it what comes before:

> "Line 7 is Ann's request. Before it, on line 6, I have a request from round 3."

A server whose line 6 comes from another round, or that has no line 6, refuses. The leader then goes back one line and
tries again, until it reaches a line on which both agree. From there on, the server takes over what the leader sends and
deletes whatever contradicts it.

Why is it enough to compare a single line, and of that line only the round? Each round has one leader, and the leader
writes each line once. So if two lists have a line 6 from round 3, the same leader wrote it, and it is the same request.
And when this line was copied, line 5 was compared in the same way, and before that line 4. One matching line vouches
for the whole list above it.

That takes care of the gaps.

## First attempt: whoever has a majority leads

Now for the second rule. Does our election make sure that only the well informed lead? Follow Ann once more. Raft counts
the lines from 1, and so do we in this chapter.

- Server 0 leads round 1. It writes Ann's purchase on line 1, and server 2 confirms it. That makes a majority, so the
  seat is hers.
- Server 1 has heard nothing of this, and its list is empty. It stands in round 2. Server 2 has not voted in round 2
  yet, so it votes for server 1.
- Server 1 leads and sells seat 12 to Ben, on line 1. The leader is right, so server 2 deletes Ann's purchase and writes
  down Ben's.

In Paxos, server 1 would have asked first and learned about Ann. We have taken that question away, so someone else has
to watch. Who could have? Server 2 knew about Ann. It should never have voted for an empty list:

> **Refuse.** Do not vote for anyone whose list is worse than yours.

The argument is the one you know. A decided line is on the lists of a majority, and a new leader needs the votes of a
majority. So at least one server has the line *and* has voted for the new leader. It votes only for a list at least as
good as its own. Hence the new leader has the line too.

Only one word in it is still vague. When is a list worse than another? Decide for yourself before you read on.

## Is a longer list a better list?

The obvious answer is to count the lines. A longer list contains more, so it should win. Try it:

- Server 0 leads round 1. Carl, Dora and Emil each buy a ticket, and server 0 writes them on lines 1 to 3. Then it is
  cut off, and nobody else hears of the three.
- Server 1 leads round 2, with the vote of server 2. It sells seat 12 to Ann, on line 1, and server 2 confirms. The seat
  is hers.
- Server 0 is back and stands in round 3. Its list has three lines, and the list of server 2 has only one. Server 2
  votes for it, and has to delete Ann's purchase.

Server 0 had written a lot, but long ago. What matters is how recent a list is. So compare the rounds of the two last
lines first, and the later round wins. Only if they are equal does the longer list win. Server 2 now refuses, because
its last line is from round 2, and the last line of server 0 is from round 1.

This is the word *latest* from your rule *Adopt*, in a new place.

## Is a majority enough?

Look at what we have. One server leads, and its list is right. The others copy it line by line. They vote only for a
list at least as good as their own. Nobody collects votes line by line, and there are no gaps, so the no-op has gone
too. Once a majority has a line, it is decided.

Your colleague has understood all of it. Would you build it like this?

You should not, because one of these sentences is false. If you want to find out which, take pen and paper. You need
four rounds, and leaders that crash at an awkward moment.

1. Server 0 leads round 1. It writes Ann's purchase on line 1 and crashes before anyone hears of it.
2. Server 1 leads round 2, with the vote of server 2, whose list is still empty. It writes Ben's purchase on line 1 and
   crashes as well, before anyone hears of it.
3. Server 0 is back and leads round 3, again with the vote of server 2. It sends its list, and server 2 writes Ann's
   purchase on line 1. Now two of the three servers have it, and that is a majority. **Ann has the seat.** Then server 0
   crashes again.
4. Server 1 is back and stands in round 4. Server 2 compares the lists. Its own last line, Ann's, is from round 1. The
   last line of server 1, Ben's, is from round 2. The later round wins, so server 2 votes for server 1, deletes Ann's
   purchase, and writes down Ben's. **Ben has the seat.**

Every server kept every rule. The false sentence is the last one: "Once a majority has a line, it is decided." Server 2
copied Ann's line in round 3, but the line still says round 1. An old line stays old, no matter how many servers copy it
later, and a server with a younger line can still win.

In Paxos, the leader of round 3 would have proposed Ann's request again, with the number 3. Raft leaves a line as it is.
That was exactly what made copying so easy: a line looks the same on every server, forever. Here we pay for it, with one
more rule:

> **Count only your own.** A leader counts copies only for lines of its own round. Once a majority has such a line,
> every line before it is decided as well.

So in step 3, server 0 must not promise Ann anything yet. It first needs a line from round 3 behind hers. Once server 2
has that line, its list ends with round 3, and server 1 cannot win any more. But what if no customer comes along? Then
server 0 writes a line that does nothing. You have met it before: the no-op, which we were so glad to be rid of.

## Open the paper

Diego Ongaro and John Ousterhout published Raft in 2014, and their title is your colleague's question: *In Search of an
Understandable Consensus Algorithm*. They had struggled with Paxos themselves and understood it only after "a process
that took almost a year". So they set themselves an unusual goal:

> It was important not just for the algorithm to work, but for it to be obvious why it works.

They also tested whether they had reached it. Of 43 students who learned both protocols, 33 answered the questions about
Raft better than those about Paxos. Here is the dictionary:

| You called it | The paper calls it | Often called |
|---|---|---|
| round | term | view, epoch, ballot |
| list | log | log |
| line | entry, at an index | slot |
| stand for election | become a candidate, send `RequestVote` | |
| copy a line | `AppendEntries` | replicate |
| message without a line | heartbeat | heartbeat |
| decided | committed | chosen |

Figure 2 fits the core of the protocol on a single page. The story of the four rounds is in Section 5.4.2 and Figure 8,
told with five servers. The authors do not hide that their simplification has a price: "Raft incurs this extra
complexity in the commitment rules because log entries retain their original term numbers".

Read Section 5.2 to its end, too. At first, the authors wanted to rank the servers, so that a candidate gives way to
one of higher rank. That sounds even simpler than waiting for a random time. But it did not work well: "We made
adjustments to the algorithm several times, but after each adjustment new corner cases appeared." Simplicity is where
they arrived, and not where they started.

## Sort the memory

The specification is in
[`examples/raft/raft_core`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/raft/raft_core). As always,
begin with what a server remembers: its round, its vote, its list, its role, how far the list is decided, and the votes
it has received. What has to survive a crash? Decide before you open the solution.

<details>
<summary>Solution</summary>

```tla
Node == [me : Server,
         \* persistent state, kept across a crash
         currentTerm : Term, votedFor : OptServer, log : BSeq(Entry, MaxLog),
         \* volatile state, lost in a crash
         state : Role, commitIndex : Index, votesGranted : SUBSET Server,
```

The round, the vote in this round, and the list, which `BSeq(Entry, MaxLog)` bounds at `MaxLog` lines. A server that
forgets its vote could vote twice, and a server that forgets a line breaks the argument for *Refuse*.

Were you surprised that `commitIndex` is not among them? A server may forget *that* a line is decided, as long as it
keeps the line. The next leader will tell it again.

</details>

Our two rules about old and new lines are short. This is how a voter compares two lists:

```tla
UpToDate(lastTerm, lastIndex, log) ==
  \/ lastTerm > LastTerm(log)
  \/ lastTerm = LastTerm(log) /\ lastIndex >= Len(log)
```

And this is how a leader decides whether line `i` is finished, where `matchIndex[q]` is the last line that server `q`
has confirmed to it:

```tla
CanCommit(s, i) ==
  /\ i > s.commitIndex
  /\ i <= Len(s.log)
  /\ s.log[i].term = s.currentTerm
  /\ IsMajority({s.me} \cup {q \in Server : s.matchIndex[q] >= i})
```

The third condition is the rule *Count only your own*. It looks harmless, and a tidy programmer might take it for
superfluous. Four rounds of trouble are in this one line.

## Claim what is true early

The paper makes it easy to find the claims, because Figure 3 lists five. There is at most one leader per round. A leader
only adds to its list. Two lists that share a line are the same up to that line. Every later leader has every decided
line. And no two servers carry out different requests on the same line.

Some of this no single server can know, for example whether a line is decided. So the cluster keeps records for the
claims alone, which no server can read: who was elected, what stood in each leader's list while it led, and what the
servers have carried out. Whether a line is decided follows from the leaders' lists and from the answers that the network
carries, so nobody has to write it down.

Now apply the habit from the last chapter, and ask for each rule whether the model contains a situation in which it
makes a difference. For *Count only your own*, the answer is sobering. Ann loses her seat in round 4, and four rounds
lie past what we can explore: already a model with two rounds and two lines reached 45 GB of memory before it was done, when we visited every state.
If someone deleted that third condition, all five claims would still hold in every model we can explore to the end.

What can you do when you cannot make the model any larger? Look at the story again. The *damage* is done in round 4,
when Ann's line disappears. The *mistake* happens in round 3, when server 0 tells her that the seat is hers. Nothing has
gone wrong at that point, and yet the sentence is already false. So claim that this sentence is true. In words: a server
carries out only what is really decided.

```tla
AppliedCommitted ==
  \A a \in applied : \E c \in leaderLog :
    c[2] = a[1] /\ c[3] = a[2] /\ c[4] = a[3] /\ IsCommitted(leaderLog, net, c[1], c[2])
```

An element of `applied` holds a line's number, its round and its request. An element of `leaderLog` holds the same three,
and before them the round of the leader whose list contained the line. `IsCommitted` asks whether that leader's round
decided it. So the claim says: some leader held exactly this line, and a majority confirmed it to that leader.

This claim is not among the paper's five. Without the third condition, it fails in a model with just two rounds and a
single line, because one returning leader with one old line is all it takes. None of the five claims from Figure 3
notices anything there.

Remember this for your own protocols. **If you cannot make the model larger, move the claim closer to the mistake.**

## Check

The main model has three servers, one round and two lines. `tla-rs` finds 403,101 states in 1 min 22 s, and all claims
hold. But with only one round there is never a second leader, and then most of our rules have nothing to do. So there is
another model, with two rounds and one line. Its 48,278,483 states are too many for `tla-rs`, but the generated Rust
explores them in 14 seconds, on 16 threads, once this command has generated and built it:

```sh
make check-raft-terms
```

Again, every claim that the exploration evaluates holds; it leaves out `LeaderAppendOnly`, which speaks of steps
rather than states. The bug you met first has a switch. With `Buggy = TRUE`, servers vote without comparing the lists,
and in two rounds `tla-rs` needs 4 seconds to report:

```text
Error: Invariant LeaderCompleteness is violated.
```

The counterexample is our first story, up to the moment when server 1 is elected with an empty list. In the model with
one round, nobody would have noticed. With and without the bug, it reaches the very same 403,101 states.

## When simple becomes too simple

You now have a protocol that is simpler than the last one, and you know why it works. The paper reads almost like a
building plan. How well did the programs turn out that were built from it?

In July 2026, Antithesis, a company that sells a platform for testing, published a report:
[*Finding bugs in Raft implementations*](https://antithesis.com/blog/2026/finding-bugs-in-raft-implementations/).
Hundreds of groups have followed the paper, it says. Antithesis ran several of their programs while the network kept
failing:

> Despite the paper's famously accessible style, we've found bugs in every Raft implementation we've tested, including
> HashiCorp Raft, Aeron Cluster, OpenRaft, and MicroRaft

They describe one of them in detail, HashiCorp Raft, on which widely used tools such as Consul and Vault are built. In
the version they tested, two servers could carry out different requests on the same line. Even the very first thing you
ruled out in this book could happen: **two leaders in the same round.**

How is that possible? A leader that has nothing to copy sends a message without a line now and then, the heartbeat, so
that the others know it is alive. The heartbeat brings no request, so it does not seem to change anything. That makes it
tempting to have a second thread answer it at once, while the main thread takes care of everything else. Now suppose
that server 2 is in round 4:

1. A heartbeat from round 5 arrives. The second thread sees that 5 is more than 4, so the server has to enter round 5.
   At this very moment, it is interrupted.
2. Server 0 asks for a vote in round 6. The main thread enters round 6 and votes for server 0.
3. The second thread carries on and sets the round to 5.
4. Server 1 asks for a vote in round 6. Server 2 enters round 6, for the second time, and does not know of any vote in
   it. It votes for server 1.

Compare each thread with Figure 2, and you will find no mistake. What is missing is a sentence that the paper never
says, because it seems to go without saying: *a server does one thing after the other.* The report calls this an
implicit assumption, and it names three more:

- An answer has to be matched with its question. If it arrives late, it must not be taken for the answer to another one.
- The round and the vote belong together. Whoever stores one without the other may vote twice.
- Only the core was ever verified. Two of the three bugs in the report are in additions: one in shortening a list that
  has grown too long, the other in handing over the lead on purpose.

So is Raft too simple? Distinguish two ways to make something simpler. You can *remove* a difficulty, as we did at the
beginning. Without gaps, nobody has to fill one, and nobody will ever trip over one. Or you can *leave it out of the
description*. That reads just as well, but the difficulty is still there, and the next one to meet it is the person who
builds the program. A protocol can do the first and its description still fall into the second.

This is not a reproach to the authors or to the programmers, and the report says so itself. It is a warning to us as
readers. The easier an explanation is to follow, the less we ask what it does not say.

## Would this have spared you the bugs?

The report draws a conclusion that could stand at the beginning of this book: "errors continue to arise when translating
the formal specification to production code". Here, nobody translates by hand. The check `obligation_steps` compares the
generated `step` with the specification for 67,004,310 pairs of a server's state and an event, in 30 seconds. You can
run the first of the five checks yourself:

```sh
cargo run --release -p raft_check -- plain
```

But the report describes three bugs. Take the specification as it stands so far, and count honestly:

1. **The heartbeat in the second thread: yes, inside the crate.** There, a heartbeat is an event like any other. `step`
   takes a node and an event and returns the new node, so nobody ever sees a server that is halfway through.
2. **The handover of the lead: no.** Our specification has no handover.
3. **The shortened list: no.** Our specification has no shortened lists either.

One out of three, then, and the reason is the same for the other two: **what is not in the specification, nobody has
checked.** So let us write something down.

## Write down what is missing

You want to restart server 0 for a new version, and it happens to be the leader. If you simply switch it off, the group
stands still until somebody notices. It is better to hand over the lead first. Server 0 takes no new requests, waits
until server 1 has its whole list, and tells server 1: "Stand for election now." Is that safe? We get the answer for
free. A server may stand at any time, so it may also stand because somebody asked it to.

And yet this is where the second bug was. Server 0 makes a note, "I am handing over", and as long as the note is there,
it refuses every request. Then the network fails, and server 2 wins an election. The handover is off, but nobody removes
the note. All goes well for weeks, until server 0 is elected again. It leads, it is healthy, and it refuses every single
request.

Which of our claims is violated? None. Nobody says anything false, the group merely stops making progress, and about
progress we have claimed nothing. Is this bug out of reach, then?

Use what you learned from the four rounds: move the claim closer to the mistake. The *damage* is done weeks later. The
*mistake* happens at the moment when the round ends and the note stays. From then on, a sentence is false that ought to
be true all the time: whoever has such a note is the leader, and began the handover in this very round.

```tla
EndsWithItsTerm ==
  \A p \in Server : nodes[p].target # Nil =>
    nodes[p].leads /\ <<nodes[p].term, p, nodes[p].target>> \in begun
```

Here, `target` is the note, and `begun` is another record that no server can read. Now plant the bug from the report, a
note that outlives its round. `tla-rs` needs less than a second and 46 states:

```text
Error: Invariant EndsWithItsTerm is violated.
```

The counterexample has three steps: a server leads, begins a handover, and loses the lead. The weeks after that are not
needed. **A bug that stops the progress often begins with a sentence that is false. Look for that sentence.**

This does not show that a handover ever succeeds. If server 1 crashes in the middle of it, your program has to give up
after a while and tell server 0 to carry on. But no note outlives its round any more.

Notice also what we did *not* have to do. The handover never touches the list, so it got a small specification
of its own, beside the one you know. Nothing in the core changed.

## Two more gaps

While we are at it: two questions come up in every program that is built around Raft, and the paper answers both only
briefly, in its Section 8. Try to answer them yourself first.

**Ann asks twice.** Ann buys seat 12. The leader writes her request down, a majority has it, and then the leader crashes
before it can answer. Ann's app waits for a while and sends the request again, to the new leader. Now it is on the list
twice, both lines are decided, and Ann pays twice.

Could the leader remember whom it has already served? The old leader could have. The new one knows nothing about it. But
it has the list, as every server does, and they all carry out the same lines in the same order. So the customers number
their requests, and every server keeps a table with the number of the last request it carried out for each customer.
When the same number comes again, it skips the line and repeats the old answer. Nobody has to ask anybody, because all
servers come to the same decision.

There is one trap. The table belongs to the sales. If a server that has fallen far behind is given a copy of all sales
but not the table, it sells Ann's ticket once more. That is the deliberate bug in this specification, and the claim that
each request is carried out only once fails after 477 states.

**Ben only wants to look.** Is seat 12 still free? The leader could answer from its own list, as nothing changes. But
perhaps it was replaced a minute ago, like the president in the last chapter, and does not know that the seat is gone.

Ben's question could go on the list like any other request. That is always right, but then every glance at the seating
plan costs a line and a write to the disk. Instead, the leader asks the others: "Are we still in round 3?" If a majority
says yes *after* Ben asked, then at the moment of his question nobody can have sold anything in a later round, because
that takes a majority too. The leader may answer, as soon as it has carried out every line that was decided when he
asked. Only a new leader has to wait until a line of its own round is decided. Before that, it does not know how far the
list is decided. You know why: *Count only your own*.

Both are written down in the same way as the handover. The folder
[`examples/raft`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/raft) now holds four specifications: the
core, and `raft_transfer`, `raft_sessions` and `raft_reads` beside it. Each of them has its own claims, its own
deliberate bug and its own crate. The three small ones are proved for any number of servers; the core is not, at present. After each step, your program tells them
what has happened in the core. The README in each folder says exactly what to pass on, and when.

## What a production implementation still needs

That makes two bugs out of three. The third one stays open, and you should know about it before you build on this
example.

Our servers keep every line forever. That is enough to understand the protocol, but not to run it for years. In the
crate, the list has a fixed length, and when it is full, the leader refuses every further request. A production
implementation therefore shortens its list: from time to time, a server saves the state after line 1,000, say, and
throws away the lines before it. And if another server needs one of those lines, the leader sends it the saved state
instead, a *snapshot*.

The third bug happened right there. A server received a snapshot and kept old lines that contradicted it. The paper has
a rule for this case, discard the entire log, and the program had left it out. From then on, the server refused every
new line, the leader sent the snapshot again, and so it went on forever.

**We left out snapshots on purpose.** They cannot simply stand beside the core, because line 1,001 is suddenly the first
one on the list, and almost every rule that speaks of a line changes. If you want to use Raft in production, write them
into the specification of the core before you write them into your program. You already know how to look for the claim.
The damage is an endless repetition, but the mistake comes earlier, and this sentence would be a good start: *a list
never contradicts its own snapshot.* The same goes for replacing a server, which the example leaves out as well.

It also goes for every clever shortcut. Had somebody specified the heartbeat as it was built, with one step that reads
the round and a later one that writes it, a model with two rounds would have been enough to show two leaders.

## Know your part

Some of it is yours alone, because the crates cannot see what your program does:

- **One thing after the other.** If two threads call `step` with the same old node, and each stores its result, you are
  back in the story of the two threads. Each node needs a single queue for all its events, and the heartbeats belong in
  it too.
- **The round, the vote and the list in one write.** Compare `current_term()`, `voted_for()` and `log()` of the new node
  with those of the old one. Store everything that has changed together, and wait for the disk. Only then send the
  messages.

One assumption of the report is already taken care of: that an answer is matched with its question. Every answer names
its sender and its round, and an answer about the list also says how far it reaches. So an old answer does no harm when
it arrives late, and the models let it arrive at any time.

## Know what you have not shown

- Nothing here says that a leader is ever elected. In the specification, a server may stand at any time. The random
  waiting time belongs to your program.
- Two rounds *and* two lines are too much for a search that visits every state. `make check-raft-cover` explores them in
  seconds, because it leaves out each state for which another, equal but for a fuller network, can do all that it can do.
  So it does see an old line that is decided through a younger one. But `AppliedCommitted` cannot be checked in this
  way, since a fuller network can hide its violation. And the long old list of server 0 needs a third round as well, which
  no model here has.
- The core has no proof at present. What you have seen holds for three servers and the models explored, and says nothing
  of larger ones. The authors of the paper give an argument for every size, in Section 5.4.3, but no machine has checked
  that this specification follows it.
- Nothing here shortens a list or replaces a server. The paper discusses both, in Sections 7 and 6, and a production
  implementation needs both.
- The proof of each small specification holds for itself. That your program passes on what happens in the core, after
  every step and without leaving anything out, no check can see.

## Check your understanding

<details>
<summary>Server 2 has received line 1 with Ann's purchase and then line 2 with Ben's, and both are decided. Now the
first message arrives once more: "Line 1 is Ann's request, and nothing comes before it." A programmer makes the list
look exactly like the message and deletes everything after line 1. Is that a problem?</summary>

Yes. Ben's purchase is decided, and server 2 may be one of only two servers that have it. Without line 2, it would vote
for a server that has never heard of Ben. A server may delete only what *contradicts* the leader. Line 2 does not
contradict the message, it is merely younger.

</details>

<details>
<summary>Server 0 leads round 3 and has copied Ann's line from round 1 to a majority. Could it simply change the number
on this line to 3?</summary>

That is close to what Paxos does, and it would solve the problem of the four rounds. But the leader would have to send
every old line again, even to servers that already have it. And a line would no longer look the same on every server.
The authors preferred to keep the lines as they are and to accept one more rule.

</details>

<details>
<summary>The leader asks the others "Are we still in round 3?" for Ben. Before the answers arrive, Dora wants to look at
the plan as well. May the leader use the same answers for her?</summary>

No. A server may have said yes before Dora asked, and the leader may have been replaced since then. For Dora, only
answers to a question that was sent after hers count. But the leader can collect: everybody who asks while it is waiting
for Ben's answers shares the next round of messages.

</details>

<details>
<summary>A colleague suggests answering heartbeats in a separate thread, because they contain no request. What do you
say?</summary>

That a heartbeat does contain something: a round. When a server enters a later round, it gives up its role and its vote.
Few messages change a server more than that.

</details>
