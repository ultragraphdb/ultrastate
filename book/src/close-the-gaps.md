# Close the Gaps

In three months, tickets for the most popular show of the year go on sale, and your new system is to sell them. The
choice has been made: five servers in the cloud, and Viewstamped Replication, or VSR for short. You show the director
what you have: a specification of the repaired protocol, a check that found no mistake in any of its 18,182,118 states,
and a crate that does exactly what the specification says. "Good," she says. "Then we can start tomorrow?"

Your first answer is probably: almost. Some network code is missing, something that writes to the disk, and a few
timers. This chapter shows that more is missing, and that most of it is not code around the crate at all. You will look
for the gaps before you build anything, while a change still costs little.

We are planning a production version of VSR ourselves, and much of this chapter comes from our [design
note](https://github.com/ultragraphdb/ultrastate/blob/main/openspec/notes/2026-12-16-production-vsr-recovery.md). If
your theater has chosen Raft or Multi-Paxos, you will meet the same gaps, with a few exceptions.

So this chapter goes from gap to gap and asks each time how it can be closed. Do not expect more than a design. Apart
from the proof, which gets a chapter of its own, nobody has specified or checked these solutions yet.

## Open the box office

Let us do what the director wants, and start with the crate as it is. Server 0 leads. Ann buys a ticket, then Ben does:

```rust,ignore
let ann = step(init_node(0), Event::client_request(1).unwrap());
println!("Ann: {} line, {} messages", ann.node().log().len(), ann.out().len());

let ben = step(ann.node(), Event::client_request(1).unwrap());
println!("Ben: {} line, {} messages", ben.node().log().len(), ben.out().len());
```

```text
Ann: 1 line, 2 messages
Ben: 1 line, 0 messages
```

Ann's purchase is on the list, and two messages tell the other servers about it. Ben's request changes nothing. There is
no error, and nobody is told. The box office has sold one ticket and has to close.

The reason is in the crate's `constants.rs`:

```rust,ignore
pub const N: i32 = 3;
pub const MAX_VIEW: i32 = 1;
pub const MAX_LOG: i32 = 1;
pub const MAX_NONCE: i32 = 1;
```

Three servers instead of five, two rounds, a list of one line, and one crash for each server that may crash at all.
Server 0 may not. If you send it the event `Crash`, nothing happens.

Nobody made a mistake here. The numbers are this small so that the check can visit every state, all 18,182,118 of them.
For finding errors, they were right. For selling tickets, they are useless.

## First attempt: a bigger crate

So write larger numbers into the configuration, five servers among them, and run `gen` again. Is that allowed? What you
have shown so far, you have shown for the small numbers. For the large ones, two questions are open again:

1. **Is the protocol still right** with five servers, hundreds of rounds and thousands of lines?
2. **Does the bigger crate still do** what the specification says?

The first gap is the most serious one of this whole chapter. If VSR lost a sale with five servers, then everything you
build on it would be in vain. And you cannot close it by checking, because you will never be able to try every
combination of servers, rounds and lines. But you do not have to. There is a way to show it for *all* sizes at once, a
proof. For VSR it exists, and the next chapter shows how it works. Until then, take it on trust.

The second gap remains even then, because the proof speaks about the *specification*. That your crate does the same is
shown by the check `obligation_steps`, and it shows this for one crate, at that crate's own numbers. A bigger crate has
to be compared again.

How long does that take? For the number of rounds, it works for a while. A Paxos crate with 50 ballots was compared
completely in about two minutes. The list is the trouble. The check tries every value of every field that a rule reads,
and a list is such a field. Suppose there are only ten different requests and a list has ten lines. That makes ten
billion lists. And a real theater does not stop at ten lines.

There is a second obstacle. `step` takes a server and returns a new one, and the list is part of the server. With a
million lines, every ticket would copy a million lines.

Both obstacles have the same cause: the list never gets shorter. So the bigger crate is not the way, at least not yet.
First the list must become short.

## Shorten the list

You know the idea from the last chapter. Every now and then, a server writes down the state, which seats are sold and to
whom, and throws away the lines that led there. The paper calls this a *checkpoint*, and suggests one after every 100 or
1,000 operations.

This changes what the crate's number means. Until now, `MAX_LOG` was the end of the theater. With checkpoints, it is a
*window*: how many lines may have been added since the last checkpoint. A window of 1,000 lines can serve a theater for
a hundred years.

But it is not free. Line 1,001 is now the first one on the list, so nearly every rule that counts lines has to change,
and with them the proof. And a new danger appears. Server 2 writes down the state after line 1,000, and separately the
number 1,000. It crashes between the two. When it comes back, it has the new state with the old number, so it carries
out the lines since the old checkpoint once more. Ann pays twice. The state and its number belong together, in one
write.

And the comparison? A window of 1,000 lines is still far too long for trying every list. Besides, the lines keep their
numbers, and these grow for as long as the theater is open, just like the rounds. Their limits must be so high that
nobody ever reaches them, and then they are too high for trying every value. This gap is *ours*, not the protocol's: the
proof reaches every size, and the comparison reaches only small ones. There is hope, because VSR never asks what a line
says. It counts the lines and passes them on. If the requests themselves stayed outside the crate, the check would have
far fewer cases to try. But we have not tried that, so take it as an idea.

## Restart one server

Now something that happens every week. Server 2 gets a security update and restarts. Follow it on its way back, and ask
at each step: how does it *know* that?

**"Which round was I in?"** That is the promise that must survive every crash. The repaired version writes it to the
disk, and since the round rarely changes, no sale has to wait for that. A colleague has a different idea. The theater
already runs a small service that every server asks for its settings when it starts. Why not keep the round there as
well? The disk is then needed only when the service is down.

Try it:

1. The group enters round 5. Server 2 reports this to the service. Its own disk still says 4.
2. The service goes down.
3. Server 2 restarts. The service does not answer, so it reads its disk: round 4.

Server 2 has fallen back behind its own promise, and you know how that story ends. Two places to write to are one too
many if you cannot say which of them is right. So let the server always write to its own disk, before it sends anything
in the new round. The service may get a copy, but nobody waits for it. If the servers did wait, then the group could not
change its leader while the service is down.

**"Is this answer meant for me?"** The server asks the others for the list, and an old answer from its previous restart
may still be under way. So each question carries a number that was never used before, the nonce. In our specification,
the server counts its crashes on its disk. After a new disk, it would begin again at 1, and an old answer would fit.
Here the service does help: it numbers the starts. Each server asks once when it starts, and the service never gives out
the same number twice.

**"Why is my disk empty?"** This is the question that is easily forgotten. There are two possible reasons. Either the
group is being founded today and nobody has sold anything yet. Or the disk has been replaced. In the first case, the
server has to begin with an empty list, or the theater never opens. In the second, it must not do that under any
circumstances.

The server cannot tell the two apart, however carefully it looks at its disk. Something outside the group must know
whether the group already exists. This is the third and most important task of the service. And if the service ever
loses its own data, it must not call a server new only because it does not know it.

Our specification knows none of these questions. It has one kind of crash, the disk always survives it, and at the
beginning every group is new.

## From three to five

The theater has three servers today and wants five. In the crate, `N` is a constant, and the servers are 0, 1 and 2
forever. You can generate a second crate for five. But how do you get from the one to the other while tickets are being
sold? The specification has to learn that a group can change. Who decides that?

The service suggests itself again, since all servers ask it anyway. It writes down that from now on, the group consists
of servers 0 to 4. Servers 2, 3 and 4 hear of it. Servers 0 and 1 do not, because their connection to the service is
down for a moment. They still believe in a group of three.

Count the majorities. Servers 0 and 1 are two out of three, so they sell seat 12 to Ann. Servers 2, 3 and 4 are three
out of five, so they sell seat 12 to Ben. **These two majorities share no server.** That is the one thing on which
everything in this book rests, and it is gone.

So there can be only one place that says who belongs to the group, and you already have it: the list. A change of the
group is a line on it, like the sale of a ticket. The old group decides this line with its own majority, and it is the
last line that it decides. Then the new group takes over, under a new number, the *epoch*, and everyone ignores messages
from an older epoch. This is what the paper describes in Section 7. The service may *propose* a change and take notes.
It must never decide one.

This also solves a problem from the last chapter. When server 2 has lost its disk, it must not come back as server 2.
Now it does not have to. The group removes it and admits a new server, number 5 for example. In the cloud, you will need
this more often than in the basement, because a machine that fails there is usually not repaired. You get another one,
with an empty disk.

One more thing is needed. The new servers start with nothing, and they need the list. All of it, from the first day? If
there are checkpoints, they need only the latest one and the lines after it. So before you can change the group, you
must be able to shorten the list.

## Update all five

A new version of your program is ready. You restart one server after the other, so that the sale goes on. When may you
restart the next one? Not when the program on the previous one is running, but when that server has the list again and
takes part. Of five servers, two may be missing. If you are in a hurry, the third is quickly among them, and you
remember what happens then: too few are left to answer, and the group has stopped for good. Somebody has to keep watch
over this order. That may again be the service, because if it fails in the middle, the update only pauses.

Have you noticed what else happens in that night? For a few hours, **two versions are running in one group.**

If only the code around the crate has changed, this does little harm, as long as both versions understand each other's
messages. All servers still follow the same `step`. But suppose you have changed a rule and generated the crate again.
Then server 0 follows the old rule and server 1 the new one. The proof does not cover that. It speaks of a group in
which everybody follows the *same* specification. The old one may be proved, and the new one too, and the mixture can
still sell a seat twice.

None of our specifications contains two versions. A simple way out is to change the rules only between two epochs, so
that each group follows one specification. That too has to be written down first.

## When all five fail

When is Ann's ticket sold? When the protocol says so, with or without a disk: a majority has her line. In VSR, that
majority has it in memory, and that is enough. If two servers fail, the other three still have every sale. If more fail,
the group stops and sells nothing at all. Either way, no seat is sold twice, and that is what the proof shows.

With five servers in different data centers, no power cut reaches them all. But is there nothing else that does? There
is. All five run the same program. If the new version crashes on a certain request, it crashes everywhere, and the
request reaches every server within a moment. Or somebody types the wrong command and stops them all. Then the group
sells nothing twice, but it never sells anything again either, because the list is gone.

So let each server write the list to its disk as well, on the side. The sale does not wait for it, and the confirmation
remains what it was, the answer of a majority. The disk has a different task: it lets you start again after the whole
group has failed.

Such a start is not a step of the protocol. A person does it, from the disks that are left, and the last few lines may
be missing on them, although they were confirmed. So it needs a rule of its own: the new group sells nothing until the
last confirmations have been compared with another source, such as the payments. Whoever skips this can sell a seat for
the second time, and no proof about the protocol will stop them.

The list on the disk also helps in a much more frequent case, the restart of a single server. It reads most of the list
from its own disk, and asks the others only for the rest. But it does have to ask. Its disk may lack the last lines, and
it may have *confirmed* exactly those. If it took its disk for the truth, it would have forgotten a promise once more.
So it stays silent until it has everything that it ever confirmed.

Our specification knows nothing of this. In it, a server loses its whole list in every crash. That is safe, but slow in
every restart, and after the failure of all five, nobody has the list any more.

## How we found them

Look back at how we came across these gaps. We did not need much imagination, only three questions to the specification:

1. **What is a constant here?** The number of servers, the length of the list, the number of rounds and crashes. Every
   constant says: this never changes. Ask whether that is also true in the theater.
2. **What never happens here?** No disk is lost, no list is shortened, no server joins or leaves, and no two versions
   ever meet. The specification does not mention any of it. Nothing warns you either, because a check cannot miss what
   nobody told it.
3. **What does the crate leave to others?** It sends nothing, stores nothing, and has no clock.

You can put these questions to any specification, and your own should come first. The answers differ in one important
point, namely in who can close the gap:

| The gap | What happens if it stays open | Where it has to be closed |
|---|---|---|
| Only small groups have been checked | VSR may be wrong for five servers, and nobody knows | the proof, in the next chapter |
| The list never gets shorter | the crate is full, and the sale stops | specification |
| The list is not on the disk | every restart is slow, and a fault that hits all five ends the group | specification, and a rule for starting again |
| Nobody knows why a disk is empty | a server with a lost disk starts as new, and a sale is lost | specification, and the service |
| The group cannot change | three never become five, and a lost machine is never replaced | specification |
| Two versions in one group | each is proved, the mixture is not | specification |
| A request comes twice, or only asks | Ann pays twice, Ben gets an old answer | beside the core, as with Raft |
| Only small crates can be compared | nobody has checked the crate that you use | UltraState |
| Sending, storing, waiting | every guarantee is lost, and no check notices | your program |

Most of them belong in the specification. That is good news. You know how to close such a gap: write down the rule, say
what must never become false, plant a bug, and repeat the proof.

## What only your program can do

The last row of the table is different. The crate hands you a new server and a few messages, and it trusts you with the
rest. The [complete
rules](https://github.com/ultragraphdb/ultrastate/blob/main/docs/PROOF_TRANSFER.md#what-the-calling-program-must-do) are
short, and you know two of them already: one thing after the other, and store first, then send. In production, three
more become difficult:

- **Each server runs only once.** On your desk, that is obvious. In the cloud, a scheduler loses contact with a machine,
  believes it dead, and starts the server elsewhere. Now there are two of server 1, and both vote.
- **Only messages of this group count.** A message may be damaged on the way. Or it comes from yesterday's test group,
  which had the same addresses. The specification assumes that every message was really sent in this group.
- **What is stored can be read again.** A disk can report that it has written something although it has not, and it can
  return something else than what you wrote. Leave this to the file system: one that checks every block, such as ZFS, on
  more than one disk. It finds the damage and repairs it. But it cannot know that a message has to wait for the disk.
  That stays your job.

No check of the crate can see whether you keep these rules. So how do you make sure?

First, **put each rule in one place.** You saw this in TigerBeetle: every message passes through one function, and that
function drops a message whose round is not on the disk yet. The rest of the program cannot forget the rule, because it
never has to think of it.

Then **break it on purpose,** as you have done with every specification. Stop the program between any two writes and
start it again. Let a write fail. Run the same server twice. Deliver a message from yesterday. After each of
these, ask the same question as in the models: has a seat been sold twice? You have done this once already, by hand,
when you [deleted a vote](running-the-protocol.md#lose-a-vote) and got two leaders. In production, a program has to do
it, thousands of times a night.

## Put them in order

You cannot do everything at once, and you do not have to. Some gaps need others to be closed first:

1. **Shorten the list.** The window makes larger crates possible at all, and a new server needs the checkpoint.
2. **Write the list to the disk as well,** on the side, without a sale waiting for it. Then a server fetches only the
   rest after a restart, and you can start again even if all five have failed.
3. **Change the group.** This needs the first step. It makes five servers out of three, and it is the only answer to a
   lost disk.
4. **Change the version.** This needs the third step if the rules change between two epochs.

The additions for repeated requests and reads do not have to wait, because they do not touch the list. Just remember
that the table of customers belongs in every checkpoint. And the comparison has to grow along with the crate, starting
with the first step.

For each step, you already know how to begin. Do not start with the rule. Start with the sentence that must never become
false, and with the bug that your check has to find:

| Step | What must never become false | The bug to plant |
|---|---|---|
| Shorten the list | the state contains every line up to its number, each exactly once | store the number apart from the state |
| List on the disk | no server takes part again before it has everything that it ever confirmed | let a server trust its disk without asking |
| Change the group | each epoch begins with everything that the one before it decided | let the server with the new disk return under its old number |
| Change the version | within one epoch, all servers follow the same rules | let one server change its rules early |

And one more thing you have learned from VSR. The mistake in the paper needed *two* crashes, one after the other. A
nightly update has five restarts in a row, and over the years there will be hundreds. No model explores that many. So
each of these steps needs a proof as well, not just a model.

## Know what stays open even then

Suppose all rows of the table are closed. What do you still not know?

- **That the theater ever sells a ticket.** All our claims say that nothing false happens. How long a server waits
  before it loses patience is up to your program, and you can only measure whether that works well.
- **That the specification says what you want.** You have seen this with the version of the paper: the Rust would have
  followed it faithfully, and sold the seat twice.
- **That you have found all gaps.** The three questions help, but they give no guarantee. Whenever something happens in
  production that surprises you, ask first whether the specification contains it.
- **That the tools are right.** The next chapter says whom you have to trust.

So what do you tell the director? Not "tomorrow". But you can show her a list, and that is more than most projects have
three months before the sale: what is proved, what is missing, in which order it comes, and how each step will show that
it is right.

## Check your understanding

<details>
<summary>A colleague sets `MaxLog` to 1,000,000 and generates the crate. The comparison would never finish, so they
leave it out: "The proof holds for every length anyway." What do you answer?</summary>

The proof holds for the specification. That this crate does what the specification says, nobody has checked. The
comparison is the only link between the two. Without it, you have a proven protocol and an unchecked program.

</details>

<details>
<summary>The service has lost its data and starts with none. Server 2, with a new disk, asks it whether its group is
new. The service has never heard of this group. What should it answer?</summary>

Nothing that lets server 2 start. "I do not know this group" is not the same as "this group is new". If the service
mixes up the two, server 2 begins with an empty list, and a sale can be lost. Only a person may found a group, and the
service has to refuse everything that it does not know.

</details>

<details>
<summary>Server 2 restarts. Its disk says round 5, and the copy at the service says round 7. What has happened, and what
should server 2 do?</summary>

The disk is an old one, perhaps restored from a backup. Server 2 always writes to its own disk first, so the copy can be
behind the disk, but never ahead of it. It has to treat the disk as lost, and join the group as a new server. Note that
the reverse proves nothing: if both say 5, the copy may simply be late.

</details>

<details>
<summary>Why can a change of the group not simply be a setting that all servers read from the same file?</summary>

Because they do not read it at the same moment. In between, some count the majority of the old group and others that of
the new one, and the two may share no server. If the change is a line on the list, all servers come across it at the
same place, between the same two sales.

</details>

## What comes next

One gap has been put off, and it is the most serious: is VSR still right for five servers, when all you have ever
checked is three? The next chapter closes it, without trying every combination.
