# One node on a simulated disk: what the trial has shown

The result of the change [`try-node-on-simulated-disk`](../changes/archive/2026-12-17-try-node-on-simulated-disk/proposal.md), which is
step 0 of the plan for [simulated disks and networks](2026-12-17-simulated-disk-and-network.md). Everything under
"Measured" was run on 2026-12-17 on an Apple M3 Max with 16 cores. The estimate is marked as one.

## In short

- **The number of states stays small enough.** One node of single-decree Paxos, with its program and its disk, is
  explored completely: in a minute and a half with crashes, in three to four minutes if one call to the system fails as
  well.
- **The program keeps rules 1 to 5** of [`PROOF_TRANSFER.md`](../../docs/PROOF_TRANSFER.md) within these bounds.
- **The check finds what it should.** Each of fourteen planted bugs breaks the rule it was meant to break.
- **Recommendation: move the simulator, as planned.** Both conditions set beforehand are met: level 2 closes within ten
  minutes, and no planted bug is missed. The move was approved on 2026-12-17. The trial tested the moved
  simulator, and was retired on 2026-12-18.
- **The Synod is the easiest case.** Two things that the other protocols need have not been tried: a message that waits
  for the store of its own step, and a log.

## Measured

| Level | Node | States | Time |
|---|:-:|---:|---:|
| 1: the power fails or the process ends, at any moment | 0 | 2,927,902 | 34 s |
| | 1 | 2,789,579 | 32 s |
| | 2 | 848,643 | 10 s |
| 2: besides, one call to the system fails | 0 | 8,304,320 | 90 s |
| | 1 | 7,952,906 | 94 s |
| | 2 | 2,595,947 | 31 s |

Times vary by a third from run to run. The peak of memory was 1.7 GB.

**The bounds:** 3 nodes, 2 ballots, 2 decrees. Any number of events, power failures and starts. At most one failed call
in a run. Without a power failure or a quiet point between, the process ends at most twice in a row at level 1 and once
at level 2. At level 1, two in a row lead to the same starting points as one.

### Which failure struck during what

Each call failed in two ways: with its work done, and without.

| While the program | Calls that failed | Nodes |
|---|---:|---|
| makes its record | all 10 | all |
| starts | all 10 | all |
| stores after `NextBallot`, `BeginBallot` or `Success` | all 6 | all |
| stores after `TryNewBallot` or `Succeed` | all 6 | 0 and 1; node 2 owns no ballot |

**Never struck:** `SendNextBallot`, `LastVote`, `StartPolling`, `SendBeginBallot`, `Voted`, `SendSuccess`,
`SendLastVote` and `SendVoted`. They store nothing, so there is no call that could fail.

## Why it stays small

1. **One machine.** The proof covers the group, so the states of three machines are never multiplied.
2. **Pieces instead of long runs.** When the program waits for an event, nothing of the past matters but its node and
   its disk. After a power failure, only the disk does. Each piece of the exploration runs from one such point to the
   next. There are 2,641 of them for the three nodes, so the pieces add up and do not multiply.
3. **Little is stored.** Of 84,095 pairs of node and event, 2,323 change a stored field. The others never touch the
   disk.
4. **One operation at a time.** Nothing can be reordered.
5. **Damaged blocks are left to the file system.**

## What the trial changed

- **The store.** The first one kept two copies with checksums. Its own tests refuted it before the exploration ran: the
  process ended in a store, the power failed during the next start, and both copies were torn. The new one writes a
  second file and renames it. It is shorter and has no such case.
- **Who handles damaged blocks.** A file system that checks its blocks, on redundant disks. `PROOF_TRANSFER.md` and the
  book say so.
- **Which messages are tried.** Only those that can reach a node in its state. With any message at all, one node alone
  has 93.7 million pairs.

## What the move has to take into account

- **States without a clock.** The simulator's digest holds a clock and counters that only grow, so a machine that
  crashes and starts again never looks the same twice. The trial reads the files and builds a new simulator from them.
  `ultrastate_sim` should offer this itself: give me the content of the disk, and start from this content.
- **The exploration in pieces** belongs in the library, not in each check. Today it is part of the trial's tests.
- **The audit of merged states** is needed as before. `ultrastate_sweep` has one too.
- **Effort.** The trial has 950 lines of program and 2,986 lines of tests and checks. The plan said 1,500 to 2,000 for
  both. The estimates of the later steps are probably too low as well.

### The trait for I/O

For the Synod it was sufficient, and nothing in it went unused. Other protocols and production need more:

| Missing | Needed for |
|---|---|
| Several operations under way | a log |
| Operations on blocks; now they are the steps of this one store, such as "rename" | direct I/O |
| A network that takes no more for the moment | production |
| The time | timers, outside the protocol |

## Estimate for the other protocols

**This is a calculation, not a measurement.** At level 2, the Synod took 8,116 states for each pair that changes a
stored field, starts included, and went through 108,000 states a second. How many pairs of the other protocols change a
stored field has not been counted. So the table gives two cases: the Synod's share of 2.8%, and every pair.

| Protocol | Pairs | If 2.8% store | If every pair stores |
|---|---:|---:|---:|
| Multi-Paxos | 134,869 | 5 min | 2.8 h |
| Raft's core | 2,826 | seconds | 4 min |
| Viewstamped Replication | 10,150 | 21 s | 13 min |
| Viewstamped Replication, with a log | 27,651 | 1 min | 35 min |

**What can make this wrong:**

- **The number of pairs is a weak guide.** Node 1 of the Synod has 1.8 times as many pairs as node 0, and fewer states.
- **Their steps store and send at once.** A vote in Raft, a `LastVote` in Multi-Paxos and a change of view in
  Viewstamped Replication do both. The program then holds the message back, which adds moments for a crash. This path is
  written, and no exploration has run it.
- **Raft stores its log.** Writing all of it at each step fits the trial's store, but is too slow for production. A log
  that grows, with several writes under way, is a different store. This estimate says nothing about it.
- **Viewstamped Replication limits crashes.** In its committed model, a replica crashes once, only some replicas do, and
  any further crash does nothing. A program that crashes more often would be reported although it is right. Its check
  has to keep to the same limit, so "any number of crashes" does not carry over.

**So each protocol begins with level 0:** count the pairs that store. For the Synod this took seconds, once the cluster
was explored. Raft's core comes first: it is the smallest, and its votes store and send at once.

## After the move

The change [`move-the-simulator`](../changes/archive/2026-12-18-move-the-simulator/design.md) repeats levels 1 and 2 at each of its steps
(D8). Measured on 2026-12-18 on the same machine, which another exploration shared, so the times are rough.

**Step 4a, Longshore without its feature `sim`** (commit `38ea7ff9`, the simulator in the crate `longshore_sim`): the
same six counts, the same roots, and all fourteen planted bugs found.

| Level | Node | States | Roots | Time |
|---|:-:|---:|---:|---:|
| 1 | 0 | 2,927,902 | 938 | 27 s |
| | 1 | 2,789,579 | 1,552 | 27 s |
| | 2 | 848,643 | 151 | 8 s |
| 2 | 0 | 8,304,320 | 1,876 | 72 s |
| | 1 | 7,952,906 | 3,104 | 69 s |
| | 2 | 2,595,947 | 302 | 23 s |

**Step 4b, the disk of `ultrastate_sim` by plain calls** (Longshore at `19e8eb8f`, whose simulator and explorer take
their disk and chooser from `ultrastate_sim`; this working copy's `ultrastate_sim` takes the place of the one they
name): the trial calls the disk itself, without `SimIo`, Longshore's engine or its buffers. A root's disk is built from
its contents, and what a crash leaves is read from `contents()`. The roots are the same, 2,641 at level 1 and 5,282 at
level 2, as are the calls that failed; rules 1 to 5 hold, and all fourteen planted bugs are found. No run made a change
durable for want of room. The exploration now fails if one does: a disk with room for one unsynced write, or for one
change to the directory, shows it. The levels ran at `ab2093be`, which differs from `19e8eb8f` only in Longshore's
notes.

| Level | Node | States before | States now | Roots | Time |
|---|:-:|---:|---:|---:|---:|
| 1 | 0 | 2,927,902 | 1,029,715 | 938 | 9 s |
| | 1 | 2,789,579 | 996,930 | 1,552 | 10 s |
| | 2 | 848,643 | 249,715 | 151 | 3 s |
| 2 | 0 | 8,304,320 | 6,365,062 | 1,876 | 49 s |
| | 1 | 7,952,906 | 6,096,576 | 3,104 | 50 s |
| | 2 | 2,595,947 | 1,805,650 | 302 | 14 s |

**Why fewer states.** The digest now holds the disk, the chooser, the record's bytes and the call under way. Longshore's
engine held more of the past: how many calls were made, in the token of the call under way and in its count of file
operations; the order in which a root's files were made, which numbers their inodes; and its own clock, step counter
and table of open files. Each kept apart states that go on alike. Put back one after another, at level 1:

| Put back | Node 0 | Node 1 | Node 2 |
|---|---:|---:|---:|
| nothing | 1,029,715 | 996,930 | 249,715 |
| the number of calls | 2,693,164 | 2,559,293 | 718,658 |
| and the calls with which the trial read the disk after a crash | 2,785,640 | 2,648,075 | 752,017 |
| and the root's files made by calls, not from contents | 2,884,644 | 2,747,019 | 825,735 |
| before the move | 2,927,902 | 2,789,579 | 848,643 |

The last 1.5% to 2.7% were not traced to a single field.

The number of calls still counts while a call may fail: a fault is placed on a call by its number, and the disk's digest
holds that number. So the digest holds it until a call has failed. Without it, the explorer's audit of merged states
refused level 2: two runs reached one digest, and parted after the next fault was placed.

## What is not shown

- more than one failed call in a run, or more ends of the process in a row
- rule 6, two threads, progress
- that the simulated disk behaves like a real one
- larger numbers of ballots and decrees. The proof covers them for the core; for the program around it, the check speaks
  only of these

## To repeat it

The trial was retired on 2026-12-18. Commit `04c783f` holds it: there, `make trial-synod-node` runs every level, and
`scripts/trial-planted.sh` plants the bugs one by one, in about seven minutes. Both need Longshore at the commit named in
`trials/synod_node/Cargo.toml`.
