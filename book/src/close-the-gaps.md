# Close the Gaps

In three months, tickets for the year's most popular show go on sale, and the new system is to sell them. The choice is
made: five servers in the cloud, running Viewstamped Replication (VSR). You show the director what exists: a
specification of the repaired protocol, a check that found no violation in any of its 18,182,118 states, and a crate
that does exactly what the specification says. "Good," she says. "Then we can start tomorrow?"

The natural answer is "almost": some network code, something that writes to disk, a few timers. This chapter shows that
far more is missing, and that most of it is not code around the crate. The point is to find the gaps before building
anything, while a change is still cheap.

Much of this chapter comes from the
[design note](https://github.com/ultragraphdb/ultrastate/blob/main/openspec/notes/2026-12-16-production-vsr-recovery.md)
for a production version of VSR. A theater that chose Raft or Multi-Paxos meets the same gaps, with a few exceptions.

The chapter goes from gap to gap and asks how each can be closed. It offers a design, nothing more. Apart from the
proof, which has a chapter of its own, none of these solutions has been specified or checked yet.

## Open the box office

Start with the crate as it is. Server 0 leads; Ann buys a ticket, then Ben:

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

Ann's purchase is on the list, and two messages carry it to the other servers. Ben's request changes nothing, with no
error and no reply. The box office has sold one ticket and must close.

The crate's `constants.rs` explains why:

```rust,ignore
pub const N: i32 = 3;
pub const MAX_VIEW: i32 = 1;
pub const MAX_LOG: i32 = 1;
pub const MAX_NONCE: i32 = 1;
```

Three servers instead of five, two rounds, a list of one line, and one crash for each server allowed to crash. Server
0 is not: send it `Crash`, and nothing happens.

These bounds are not a mistake. They are small so that the check can visit every state, all 18,182,118 of them. For
finding bugs, they were right. For selling tickets, they are useless.

## First attempt: a bigger crate

Raise the constants, five servers among them, and run `gen` again. Is that sound? Everything shown so far holds for
the small bounds. For larger ones, two questions reopen:

1. **Is the protocol still correct** with five servers, hundreds of rounds and thousands of lines?
2. **Does the bigger crate still do** what the specification says?

The first gap is the most serious in this chapter. If VSR lost a sale with five servers, everything built on it would
be worthless. No check can close it, because no check can try every combination of servers, rounds and lines. A proof
can cover all sizes at once. One exists for VSR, and the next chapter shows how it works.

The second gap remains even then, because the proof covers the *specification*. That the crate matches it is shown by
`obligation_steps`, for one crate, at that crate's bounds. A bigger crate must be compared again.

How far does that scale? For rounds, reasonably: a Paxos crate with 50 ballots was compared completely in about two
minutes. The list is the problem. The check tries every value of every field an arm reads, and the list is such a field.
With ten possible requests and ten lines, that is ten billion lists, and a real theater does not stop at ten lines.

There is a second obstacle. `step` takes a server by value and returns a new one, and the list is part of the server.
With a million lines, every ticket would copy a million lines.

Both obstacles have one cause: the list never shrinks. So the bigger crate is not the way, at least not yet. The list
must become short first.

## Shorten the list

The idea comes from the last chapter. Periodically, a server records the state, which seats are sold and to whom, and
discards the lines that led there. The paper calls this a *checkpoint* and suggests one every 100 or 1,000 operations.

This changes what the crate's bound means. Until now, `MAX_LOG` was the end of the theater's life. With checkpoints, it
is a *window*: how many lines may accumulate since the last checkpoint. A window of 1,000 lines serves a theater for a
hundred years.

It is not free. Line 1,001 is now the first on the list, so nearly every rule that counts lines changes, and the proof
with them. And it opens a new failure. Server 2 writes the state after line 1,000, and separately the number 1,000, and
crashes between the two writes. On restart, it has the new state with the old number, so it replays the lines since the
old checkpoint, and Ann pays twice. The state and its number belong together, in one atomic write.

And the comparison? A window of 1,000 lines is still far too long to enumerate. Moreover, line numbers grow for as long
as the theater is open, like rounds, so their bounds must be high enough that nobody reaches them, and then they are too
high to enumerate. This gap is *ours*, not the protocol's: the proof reaches every size, the comparison only small ones.
There is a way forward, because VSR never inspects what a line says. It counts lines and forwards them. If the requests
stayed outside the crate, the check would have far fewer cases. That remains untested; treat it as an idea.

## Restart one server

Server 2 gets a security update and restarts, as happens every week. Follow it back, and at each step ask how it
*knows*.

**"Which round was I in?"** This is the promise that must survive every crash. The repaired protocol writes it to disk,
and since the round rarely changes, no sale waits for that write. A colleague proposes an alternative: the theater
already runs a small configuration service that every server queries at startup. Why not store the round there too, and
fall back to the disk only when the service is down?

Try it:

1. The group enters round 5. Server 2 reports this to the service. Its own disk still says 4.
2. The service goes down.
3. Server 2 restarts. The service does not answer, so it reads its disk: round 4.

Server 2 has fallen behind its own promise, and you know where that leads. Two stores are one too many when nothing says
which is authoritative. So the server always writes to its own disk, before it sends anything in the new round. The
service may receive a copy, but nobody waits for it. If the servers did wait, the group could not change leaders while
the service is down.

**"Is this answer meant for me?"** The recovering server asks the others for the list, and an answer to its previous
restart may still be in transit. So each request carries a number never used before, the nonce. The specification has
the server count its crashes on disk. After a disk replacement, the count restarts at 1, and an old answer would match.
Here the service does help: it numbers the starts. Each server asks once at startup, and the service never issues the
same number twice.

**"Why is my disk empty?"** This question is easy to forget. Either the group is being founded today and nothing has
been sold, or the disk was replaced. In the first case, the server must start with an empty list, or the theater never
opens. In the second, it must not, under any circumstances.

No inspection of the disk can tell the two apart. Something outside the group must know whether the group exists: the
service's third and most important task. And if the service ever loses its own data, it must not declare a server new
merely because it does not recognize it.

The specification addresses none of these questions. It has one kind of crash, the disk always survives it, and every
group starts new.

## From three to five

The theater has three servers and wants five. In the crate, `N` is a constant, and the servers are 0, 1 and 2 forever.
A second crate for five is easy to generate. But how does the group move from one to the other while tickets are being
sold? The specification must learn that a group can change. Who decides the change?

The service is the obvious candidate, since all servers query it anyway. It records that the group is now servers 0 to
4. Servers 2, 3 and 4 hear of it. Servers 0 and 1 do not, because their connection to the service is down for a moment,
and they still believe in a group of three.

Count the majorities. Servers 0 and 1 are two of three, so they sell seat 12 to Ann. Servers 2, 3 and 4 are three of
five, so they sell seat 12 to Ben. **These two majorities share no server.** That is the property everything in this
book rests on, and it is gone.

So exactly one place may say who belongs to the group, and it already exists: the list. A change of membership is a line
on it, like a sale. The old group decides that line with its own majority, and it is the last line the old group
decides. The new group then takes over under a new number, the *epoch*, and everyone ignores messages from an older
epoch. Section 7 of the paper describes this. The service may *propose* a change and keep records. It must never decide
one.

This also solves a problem from the comparison chapter. A server that has lost its disk must not return as server 2,
and now it need not: the group removes it and admits a new server, number 5, say. In the cloud this happens more often
than in the basement, because a failed machine is usually not repaired but replaced, with an empty disk.

One more prerequisite. New servers start with nothing and need the list. All of it, from the first day? With
checkpoints, only the latest one and the lines after it. So shortening the list must come before changing the group.

## Update all five

A new version of the program is ready. You restart the servers one after another, so that sales continue. When may the
next one restart? Not when the previous one's process is running, but when that server has the list again and takes
part. Of five servers, two may be missing. Rush, and a third joins them; too few remain to answer, and the group stops
for good. Something must enforce the order. The service can, because if it fails midway, the update merely pauses.

Note what else happens that night: for a few hours, **two versions run in one group.**

If only the code around the crate changed, little harm follows, as long as both versions understand each other's
messages, because all servers still follow the same `step`. But if a rule changed and the crate was regenerated, server
0 follows the old rule and server 1 the new one. The proof does not cover that. It speaks of a group in which every
server follows the *same* specification. The old one may be proved and the new one too, and the mixture can still sell a
seat twice.

No specification here contains two versions. A simple way out is to change rules only at an epoch boundary, so that each
group follows one specification. That too must be specified first.

## When all five fail

When is Ann's ticket sold? When the protocol says so, with or without a disk: once a majority has her line. In VSR, that
majority holds it in memory, and that suffices. If two servers fail, the other three still have every sale. If more
fail, the group stops and sells nothing. Either way, no seat is sold twice, which is what the proof shows.

Five servers in different data centers share no power cut. Can anything else stop all five? Yes. All five run the same
program. If the new version crashes on a certain request, it crashes everywhere, and the request reaches every server
within moments. Or an operator types the wrong command and stops them all. Then the group sells nothing twice, but it
never sells anything again either, because the list is gone.

So each server also writes the list to disk, asynchronously. No sale waits for it, and a confirmation remains what it
was: the answer of a majority. The disk serves another purpose: restarting after the whole group has failed.

Such a restart is not a step of the protocol. A person performs it, from the surviving disks, and the last few lines may
be missing from them even though they were confirmed. So it needs its own rule: the new group sells nothing until the
last confirmations have been reconciled against another source, such as the payments. Skip this, and a seat can be sold
a second time, and no proof about the protocol will prevent it.

The list on disk also helps a far more frequent case, the restart of one server. It reads most of the list from its own
disk and asks the others only for the rest. But it must ask. Its disk may lack the last lines, and it may have
*confirmed* exactly those. Trusting its disk would mean forgetting a promise once more. So it stays silent until it has
everything it ever confirmed.

The specification has none of this. A server loses its whole list in every crash. That is safe, but slow on every
restart, and after all five fail, nobody has the list.

## How the gaps were found

None of these gaps took imagination. Three questions to the specification found them:

1. **What is constant here?** The number of servers, the length of the list, the number of rounds and crashes. Each
   constant asserts that something never changes. Ask whether that holds in production.
2. **What never happens here?** No disk is lost, no list is shortened, no server joins or leaves, no two versions meet.
   The specification is silent on all of it, and nothing warns you, because a check cannot miss what nobody told it.
3. **What does the crate leave to others?** It sends nothing, stores nothing, and has no clock.

Put these questions to every specification, your own first. The answers differ in one important respect: who can close
the gap.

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

Most belong in the specification, which is good news. Closing such a gap is familiar work: write the rule, state what
must never become false, plant a bug, and redo the proof.

## What only your program can do

The last row is different. The crate returns a new server and a few messages, and trusts you with the rest. The
[complete rules](https://github.com/ultragraphdb/ultrastate/blob/main/docs/PROOF_TRANSFER.md#what-the-calling-program-must-do)
are short, and two are familiar: one event at a time, and store first, then send. In production, three more become
hard:

- **Each server runs only once.** On a laptop, that is obvious. In the cloud, a scheduler loses contact with a machine,
  declares it dead, and starts the server elsewhere. Now there are two of server 1, and both vote.
- **Only messages of this group count.** A message may be corrupted in transit, or come from yesterday's test group,
  which used the same addresses. The specification assumes every message was really sent in this group.
- **What is stored can be read back.** A disk can report a write it never made, or return something other than what was
  written. Leave this to the file system: one that checksums every block, such as ZFS, across more than one disk, detects
  the damage and repairs it. But it cannot know that a message must wait for the disk. That remains your job.

No check of the crate can see whether the program keeps these rules. How do you make sure?

First, **put each rule in one place.** TigerBeetle does this: every message passes through one function, which drops any
message whose round is not yet on disk. The rest of the program cannot forget the rule, because it never has to
consider it.

Then **break it on purpose**, as with every specification. Kill the program between any two writes and restart it. Let
a write fail. Run the same server twice. Deliver a message from yesterday. After each, ask the question the models ask:
has a seat been sold twice? You did this once by hand, when you
[deleted a vote](running-the-protocol.md#lose-a-vote) and got two leaders. In production, a program must do it
thousands of times a night.

## Put them in order

Not everything at once, and not in any order. Some gaps depend on others:

1. **Shorten the list.** The window makes larger crates possible at all, and a new server needs the checkpoint.
2. **Write the list to disk as well,** asynchronously, without a sale waiting for it. A restarting server then fetches
   only the rest, and the group can restart even after all five have failed.
3. **Change the group.** This needs the first step. It turns three servers into five, and it is the only answer to a
   lost disk.
4. **Change the version.** This needs the third step if rules change at epoch boundaries.

Repeated requests and reads need not wait, because they do not touch the list. Remember only that the table of
customers belongs in every checkpoint. And the comparison must grow with the crate, starting with the first step.

Each step starts the same way. Do not start with the rule. Start with the sentence that must never become false, and
the bug your check must catch:

| Step | What must never become false | The bug to plant |
|---|---|---|
| Shorten the list | the state contains every line up to its number, each exactly once | store the number apart from the state |
| List on the disk | no server takes part again before it has everything that it ever confirmed | let a server trust its disk without asking |
| Change the group | each epoch begins with everything that the one before it decided | let the server with the new disk return under its old number |
| Change the version | within one epoch, all servers follow the same rules | let one server change its rules early |

VSR taught one more lesson. The flaw in the paper needed *two* crashes in sequence. A nightly update performs five
restarts in a row, and over the years there will be hundreds. No model explores that many. So each of these steps needs
a proof as well as a model.

## Know what stays open even then

Suppose every row is closed. What remains unknown?

- **That the theater ever sells a ticket.** Every claim says that nothing wrong happens. How long a server waits before
  it gives up on the leader is up to the program, and whether that works well can only be measured.
- **That the specification says what you want.** The paper's version showed this: the Rust would have followed it
  faithfully and sold the seat twice.
- **That all gaps have been found.** The three questions help, but guarantee nothing. Whenever production surprises
  you, first ask whether the specification contains what happened.
- **That the tools are correct.** The next chapter says whom you have to trust.

So the answer to the director is not "tomorrow". It is a list, which is more than most projects have three months before
launch: what is proved, what is missing, in which order it comes, and how each step will demonstrate that it is right.

## Check your understanding

<details>
<summary>A colleague sets `MaxLog` to 1,000,000 and generates the crate. The comparison would never finish, so they
skip it: "The proof holds for every length anyway." What do you answer?</summary>

The proof holds for the specification. Nobody has checked that this crate does what the specification says. The
comparison is the only link between the two. Without it, you have a proved protocol and an unchecked program.

</details>

<details>
<summary>The service has lost its data and starts empty. Server 2, with a new disk, asks it whether its group is new.
The service has never heard of this group. What should it answer?</summary>

Nothing that lets server 2 start. "I do not know this group" is not "this group is new". If the service conflates the
two, server 2 starts with an empty list, and a sale can be lost. Only a person may found a group, and the service must
refuse everything it does not know.

</details>

<details>
<summary>Server 2 restarts. Its disk says round 5, and the service's copy says round 7. What has happened, and what
should server 2 do?</summary>

The disk is stale, perhaps restored from a backup. Server 2 always writes its own disk first, so the copy can lag the
disk but never lead it. Server 2 must treat the disk as lost and rejoin as a new server. The converse proves nothing: if
both say 5, the copy may simply be late.

</details>

<details>
<summary>Why can a change of the group not simply be a setting that all servers read from the same file?</summary>

Because they do not read it at the same moment. In between, some count majorities of the old group and others of the
new one, and the two may share no server. As a line on the list, the change reaches every server at the same position,
between the same two sales.

</details>

## What comes next

One gap was deferred, and it is the most serious: is VSR still correct for five servers, when only three were ever
checked? The next chapter closes it without trying every combination.
