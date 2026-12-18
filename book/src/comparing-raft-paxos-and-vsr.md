# Comparing Raft, Paxos, and VSR

The theater has to decide. You have kept its list in three ways, and in the end each of them sold seat 12 only once. The
director does not want to hear about rounds and majorities. She asks one question: "Which of the three do we take?"

You could compare how fast they are, or how long it takes to explain them. But on a good day they hardly differ. One
server leads, it sends each request to the others, and once a majority has confirmed it, the sale is final. Only whether
a confirmation waits for the disk sets them apart, and we will come back to that. The other differences show on the bad
days. So let us first recall what each protocol is made of, and then send all three through the same bad year.

## One idea, paid for in three places

Multi-Paxos lets everyone lead, and pays for it with questions about every line. Raft lets only the well informed lead.
It is easier to explain, and it pays with a rule that surprises almost everyone, and with a no-op. Viewstamped
Replication, or VSR for short, has no candidates and no votes. The servers take turns, and the new leader gets the list
by letter. It does not even wait for the disk when it sells a ticket, and it pays for that when a server comes back.

| | Multi-Paxos | Raft | VSR |
|---|---|---|---|
| Who may lead? | anyone | anyone with a good enough list | whoever's turn it is |
| How does a new leader get the list? | it asks about every line it lacks | it already has it | by letter, as a whole |
| What carries a round number? | every vote | every line | the list |
| What goes to the disk? | promise, votes and decisions | round, vote and list | the round and the nonce |

Keep an eye on the last row. Most of what happens in the bad year depends on it.

## The leader falls silent

This is the bad day for which all three were made. The old leader may have crashed, or may only be slow. Nobody can
tell, so the others must replace it in a way that is safe in both cases. A later round does that in all three.

How do the servers agree on who comes next?

- **Multi-Paxos** does not say. Any server may start a round at any time, and that is where it can get stuck. Server 1
  asks with round 4. Before its proposal arrives, server 2 asks with round 5, and everyone now ignores round 4. So
  server 1 tries round 7, the next number of its own, and so on. Nobody has crashed, and nothing is ever decided. The
  paper wants a single president, and reports a long debate about how to choose one: "Unfortunately, the outcome of
  this debate is not known".
- **Raft** rolls the dice. Each server waits for a random time before it stands, and usually one is first. If not, the
  votes are split, and everyone waits again.
- **VSR** has the order fixed in advance, so nobody competes. But the next in turn may be down as well. Then the others
  have to lose patience a second time.

None of this is dangerous, only slow. And here all three examples have the same gap: none of them claims that a leader
is ever found.

## You want to hand over the lead

This is a good day. Server 0 gets a new version tonight, and you would like server 1 to lead while it restarts. May you
simply tell server 1 to take over?

In all three, yes. Any server may start a new round at any time, so it may also start one because you asked it to. But
the three need different preparations:

- **Raft** has to prepare the new leader. The others refuse to vote for a list that is worse than theirs. So server 0
  first brings server 1 up to date. This is the handover from the [Raft chapter](raft.md).
- **Multi-Paxos** can take any server, because a new leader asks for what it lacks. But ask yourself how much that is.
  The paper tells of a legislator who came back from a vacation and was made president at once: "Parliamentary activity
  came to a halt while Ωκι, who was a slow writer, laboriously copied six months worth of decrees to bring his ledger up
  to date." So you had better wait for server 1 here too, not to be safe, but to be quick.
- **VSR** brings the list to the new leader by letter, so server 1 may be behind. Instead, you cannot choose. After
  server 0 it is server 1's turn. If you prefer server 2, a whole round has to be skipped.

Neither Lamport's paper nor the one on VSR describes such a planned change. If you build it yourself, remember the trap.
While server 0 hands over, it refuses new requests, and the note that tells it to do so must not outlive its round.

## A server crashes and comes back

Server 2 stops, and starts again a minute later. What does it have to do before it may take part?

In **Multi-Paxos** and **Raft**, hardly anything. It reads its disk, and it knows again everything that it has ever
promised or confirmed. In Raft, it has forgotten how far the list is decided, but the next message from the leader tells
it.

In **VSR**, it knows its round and nothing else. It has to ask, and it needs the answers of a majority of other servers,
among them the leader of the latest round. Until it has them, it may not confirm anything. For the group, a server that
is recovering is as good as a server that is down.

With three servers, that is a difference you will feel, because every new version of the program restarts each of them
once. Suppose a second server crashes in the meantime. In Multi-Paxos and Raft, the group waits until one of the two is
back, and carries on. In VSR, two servers now ask for the list, and only one is left to answer. Neither ever hears from
a majority, and the group has stopped for good.

## The power fails in the whole building

All three servers stand in the theater's basement. Now they stop in the same second, and half an hour later the light
comes back.

**Multi-Paxos** and **Raft** read their disks and carry on. Nothing is lost, because no server ever confirmed anything
that was not on its disk.

In **VSR**, all three come back and ask the others for the list. But a server that is recovering does not answer,
because it has nothing to say. Each waits for the other two, forever. The list is gone.

The paper does not hide this: "If all replicas were to fail simultaneously, state will be lost if the information on
disk isn't up to date". Its advice is to make sure that this does not happen, with batteries, or with servers in
different places. So the question behind the missing disk is not how fast your disk is. It is **whether your servers can
fail together.**

Do not blame the turns or the letters for this. It is the price of not waiting for the disk, and Raft or Multi-Paxos
would pay it too if you took their disks away. The other way round, the paper says that a replica which records its
state on the disk before it sends anything can rejoin as soon as it has read it. TigerBeetle does this, and keeps its
list on the disk.

## A server loses its disk

Server 2's disk breaks. You put in a new one, start the server, and it comes up with an empty list. The others still
have everything, so they can send it what it lacks. Where is the problem?

Play it through in Raft:

1. Ann's purchase is on line 1, on servers 0 and 2. That is a majority, so the seat is hers.
2. Server 2 comes back with its new disk. Its list is empty, and it does not remember that it ever had another one.
3. Before server 0 gets to send it anything, server 0 falls silent. Server 1 stands for election. It has never heard of
   Ann.
4. Server 2 compares the lists. Both are empty, so it votes for server 1. Now server 1 leads, sells seat 12 to Ben, and
   has the others delete whatever contradicts its list. **Ann's purchase is gone.**

You have seen this story before. It is the first attempt from the [chapter on VSR](viewstamped-replication.md), where a
server came back and carried on as if nothing had happened. A disk protects a server from forgetting only as long as you
do not replace the disk.

Multi-Paxos falls into the same trap, because server 2 would truthfully report that it knows of no vote. And VSR? Losing
the list does no harm there, as the server asks for it anyway. But the round was on that disk as well, and without it
you are back at the mistake in the paper.

So all three need the same rule. Diego Ongaro states it, not in the Raft paper, but in the
[dissertation](https://github.com/ongardie/dissertation) that followed it:

> If a server loses any of its persistent state, it cannot safely rejoin the cluster with its prior identity.

A server without its disk is a *new* server, even if it stands in the same place and has the same name. The group has to
remove the old one and admit the new one. If a majority has lost its disks, not even that is possible, and an
administrator has to "admit the possibility of data loss".

## A single line is damaged

A disk rarely breaks as a whole. More often, server 2 starts, reads its list of 100 lines, and finds that line 40 makes
no sense. What would you do?

It is tempting to cut the list off before line 40 and let the leader send the rest again. After all, that is what
happens when a server has missed something. But this server has not missed anything. It has *confirmed* lines 40 to 100,
and now it forgets them. This is the lost disk once more, only smaller.

In 2018, a group of researchers damaged the disks of two widely known systems, [ZooKeeper and
LogCabin](https://www.usenix.org/conference/fast18/presentation/alagappan), and found that both could lose data or stop
working. LogCabin is the Raft program of Raft's own author.

So the damage must be detected, and a server must never treat a line it cannot read as a line it never had. Detection
and repair belong to a file system that checksums every block, such as ZFS on redundant disks; the chapter
[Close the Gaps](close-the-gaps.md#what-only-your-program-can-do) returns to this. If the file system cannot repair the
line, it reports the failure, and the server stops instead of carrying on with a shorter list.

**None of our models contains a broken disk.** Whatever the specification keeps in a crash, it keeps forever. Each proof
therefore begins with a silent condition: what was written to the disk can be read again.

## Ann asks twice, and Ben only wants to look

These two come from the [Raft chapter](raft.md), but they happen in every theater.

**Ann's app sends her request again** because the answer got lost. The paper on VSR builds this in from the start. Each
replica keeps a table with the last request of every customer. Raft's paper describes the same idea in a paragraph, and
Lamport's does not mention the problem. The solution is the same everywhere, since it needs only one thing: that all
servers carry out the same lines in the same order. Beyond that, nothing in our `raft_sessions` depends on Raft.

**Ben wants to know whether seat 12 is free,** and the leader may have been replaced without noticing. Here the three
take different ways:

- **Multi-Paxos** puts the question on the list, like any other request: parliament passes a decree that a citizen "is
  reading the law". This is always right, and always slow. The paper goes on to faster ways that promise less.
- **Raft** asks a majority whether the leader still leads.
- **VSR** uses a clock. The others promise the leader not to start a new round for a while, and for that long it may
  answer alone. This is the fastest way, and it relies on the clocks. Raft's paper names it as an alternative.

## The years go by

Two things do not happen in a single day. The list grows until no disk can hold it, and one server after another wears
out and has to be replaced.

All three papers have an answer to the **long list**, and it is always the same: keep the state and throw away the lines
that led to it. Lamport calls it a law book. It holds "only the current state of the law and the number of the last
decree whose passage was reflected in that state". Raft calls it a snapshot, and VSR a checkpoint.

**Replacing a server** is the most dangerous change of all, because everything you have learned rests on majorities that
share a server. If some servers count the majority of the old group and others that of the new one, two majorities may
have no server in common. Each paper solves this in its own way. In Multi-Paxos, the group itself stands on the list,
and a change takes effect three lines later. In Raft, both groups have to agree for a while, each with its own majority.
In VSR, the old group stops, and the new one starts with a higher number, the epoch.

Lamport tells how it can end. Because of a scribe's error, a decree declared a crew of drowned sailors to be the only
members of parliament. From then on, no decree could be passed, not even the one to correct the mistake.

None of our examples contains either of the two. And now you can see how much hangs on the second one. Without a way to
replace a server, there is no answer to a lost disk either.

## What each of them is missing

Here is the year at a glance. The table shows what the authors of each protocol give you:

| | Multi-Paxos | Raft | VSR |
|---|---|---|---|
| Choosing a new leader | left open | random waiting and votes | a fixed order |
| A server that comes back | reads its disk | reads its disk | asks the others; needs our repair |
| A handover on purpose | not described, but safe | in the dissertation | not described, but safe |
| A request sent twice | not mentioned | a table of customers | a table of customers |
| Safe reads | on the list, or faster and weaker | ask a majority, or a clock | a clock |
| A list that grows | a law book | a snapshot | a checkpoint |
| Replacing a server | on the list, three lines later | both groups agree | a new epoch |
| A lost disk | mentioned, not solved | in the dissertation: replace the server | replace the server |

The papers leave out different things, and for different reasons:

- **Lamport's paper is missing a building plan.** It explains why the protocol is right, and leaves open almost
  everything that does not matter for that: how to choose a president, when to give up, what to say to a customer. This
  makes Paxos flexible, and it means that hardly two programs built from it are alike.
- **Raft's paper is missing what its authors took for granted.** It *is* a building plan, and a good one. That is why
  its gaps are easy to overlook: that a server does one thing after the other, or what a lost disk means.
- **The paper on VSR is missing the check.** It covers more than the other two, from repeated requests to new servers.
  But it argues its case in what it calls "an informal discussion", and at one point the discussion was wrong.

## What we have checked is another matter

Do not confuse that table with the state of our examples. For all three protocols, we have specified and proved the same
core: a new leader takes over, servers crash and come back, and no decided line is ever lost or changed.

For Raft, we went on and added repeated requests, safe reads and the handover. Not because Raft is better suited to it,
and not because the others need it less. The report we followed was about programs built on Raft, and we wanted to show
how a specification catches such bugs. The same three additions can be written for Multi-Paxos and VSR. One of them
hardly needs any change: the rules of `raft_sessions` would hold for any protocol that gives every server the same lines
in the same order. And for VSR, a fourth is waiting: the list on the disk, which our example does not have.

So if something is missing from an example, that tells you how far *we* have come, and nothing about the protocol.

Some gaps are the same in all three examples. None of them shortens its list or replaces a server, and none claims that
a leader is ever found. That is not because it is unimportant. Each addition multiplies the number of states, and you
have seen that the models are at their limit already. So we began with the part on which everything else rests. Where an
addition does not touch the list, it can stand beside the core, and the core stays as it was proved. Shorter lists and
new servers do touch it. They have to go inside, and the proof has to be done again.

## Which one do we take?

Back to the director. None of the three is the best one, it depends on the theater. So this time, you ask the questions.

**"Can all servers fail at the same time?"** "Not any more," she says. "After the power cut, we had enough of servers in
the basement. We have moved to the AWS cloud, and just now we decided to go from three servers to five." That is a good
answer, provided that the five are spread over AWS's Availability Zones, groups of data centers with power of their own,
and no zone holds more than two. Then no single power cut reaches them all, and of five servers, two may be missing at
any time. The strongest argument against a list without a disk has stayed behind in the basement.

**"Is every wait for the disk too long?"** "Yes. When a popular show goes on sale, everybody comes at once. And since we
have the mobile app, the load has gone up by 40 percent. It had better be fast." In Multi-Paxos and Raft, a majority has
to write to the disk before a ticket is sold. Do the two additional servers help with that? No. They do no harm either,
because nobody waits for all five, only for the third-fastest. But each server writes every line, so five of them sell
no faster than three, and every sale still waits for a disk. In the cloud, that wait tends to be longer, since the disk
inside a machine is gone with the machine, and one that outlives it is reached over the network. VSR confirms a sale
just as strictly, with the answers of a majority, but these answers come straight from memory.

**"Do you want to choose who leads?"** "No. As long as recovery just works, nobody cares." So the fixed order of VSR
does no harm here. But keep the first half of her sentence in mind.

**"Should one slow line hold up the others?"** "That is the wrong question," she says. "The right one is which of them
is reliable. We cannot sell any ticket twice." She is right. This question comes before all others, and a protocol that
fails here is out, however fast it may be. But it is also the question that this book has already answered. None of the
three ever sells a seat twice: that is what the proofs show, and for VSR they show it with the repair. All three have
passed, so now speed may decide.

**We take VSR.** It is the only one of the three that sells without waiting for the disk. It asks two things in return:
that the servers do not fail together, and that nobody minds whose turn it is. This theater can give it both. Another
one may come to a different answer. A year ago, in the basement, the first question alone would have put the list on the
disk.

And yet we cannot start tomorrow. *As long as recovery just works*, the director said, and recovery is the very part in
which the paper was wrong. The repair makes it safe. It does not make it good. A server that comes back still asks for
the whole list, even after ten years of sales. If three of the five ask at the same time, the group has stopped for
good. A server that has lost its disk has no way back at all. And our crate knows three servers, not five. So the answer
is: VSR, but it needs improvements.

What remains when you take away all the differences is little: a list, a round number, and majorities that share a
server. And one thing that no version could do without: **a server must remember what it has promised.** Look at the bad
year again. The paper's mistake, the new disk, the line cut off too early: each time, a server forgot a promise and
carried on as if it had never made one.

## Check your understanding

<details>
<summary>Server 2 gets a new disk, and a colleague restores last week's backup onto it. Is that better than an empty
disk?</summary>

No. It even looks healthier than it is. The server has forgotten everything that it promised and confirmed in the last
week, and nobody can see that. Treat it like a lost disk: the server has to join the group as a new one.

</details>

<details>
<summary>All three servers lose power. In Raft, none of them knows afterwards which lines are decided. Can a sale get
lost?</summary>

No. Every decided line is on the disks of a majority, so the next leader has it. It is only unknown for a while how far
the list is decided. As soon as the new leader has a line of its own round on a majority, everything before it is
decided as well.

</details>

<details>
<summary>In VSR, the new leader may be far behind. In Raft, it must not be. Why does the same gap do no harm in the one
and cost Ann her seat in the other?</summary>

Because the list travels in the opposite direction. In VSR, the new leader starts only after a majority has sent it
their lists, and it takes the best one. In Raft, the leader sends and never asks. What it does not know, nobody will
tell it, and the others even delete what contradicts it.

</details>

<details>
<summary>A colleague wants to use the crate `raft_sessions` together with VSR. Is that possible?</summary>

Yes, the rules in it only assume that all servers carry out the same requests in the same order, and VSR guarantees that
too. But the proof for Raft does not say so. You have to make sure that your program hands over the committed operations
in order, and that a server that recovers gets the table together with the state.

</details>

## What comes next

Which improvements, exactly? The next chapter takes VSR and goes looking for everything that still separates a proven
protocol from a theater that sells tickets every evening.
