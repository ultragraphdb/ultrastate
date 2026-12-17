## Context

`step` takes a node and an event and returns the next node and the messages to send. It does no I/O. A program has to
store the node, send the messages and start again after a crash. [`PROOF_TRANSFER.md`](../../../docs/PROOF_TRANSFER.md)
proves that a group of such programs is safe if each keeps six rules.

Two facts make a check of one machine possible:

- **The theorem holds for any number of machines that keep the rules.** So each rule can be checked on one machine.
- **Longshore's simulator asks every random decision of a chooser.** `longshore_explore` answers each in every way and
  merges worlds that are the same.

The crate used is `paxos_single`: 3 nodes, 2 ballots, 2 decrees. A node takes 30 local events, the restart not counted,
and 68 messages can be addressed to it.

At the pinned commit, Longshore's explorer walks one world on one thread and goes back by copying it. The speeds its
documents record, 10,000 to 19,000 different states a second, come from an earlier explorer that replayed every run on
16 threads, and say nothing about this one. Level 0 gives a first figure (D7).

## Goals / Non-Goals

**Goals:**
- The number of states of one machine, and what drives it.
- A program simple enough for `gen` to write.
- A first list of what the I/O trait needs.
- A clear recommendation at the end.

**Non-Goals:**
- Simulated sockets, several machines, clocks, or progress.
- Rule 6, and two threads.
- A program fast enough for production: a store takes two writes, two syncs and two reads, one after the other.
- Moving code out of Longshore, or changing it.

## Decisions

### D1. A workspace of its own

`trials/synod_node` has its own `[workspace]` and lock file. It takes the core by path, and `longshore_common` with the
feature `sim` and `longshore_explore` from Longshore's repository at `8ea679a8`.

*Alternative:* a member of UltraState's workspace. Longshore and the fork of `stateright` behind its explorer would then
enter the lock file of every crate here.

*Alternative:* `ultrastate_sweep` as the explorer. Its `Chooser` is a type of its own, and the simulator takes
Longshore's. Joining the two is part of the move.

### D2. The network is the explorer

No sockets are simulated. At each quiet point the explorer picks what arrives next:

- one of the events that happen somewhere in the cluster to a node in this state: every local event, and the messages
  that can reach it there
- one of four kinds of bad bytes: altered, from an older group, for another node, too short

The committed cluster gives the list: 3,085,868 states, in which a node and an event meet in 86,256 different pairs. The
receipt names the same number.

**Why these pairs are enough.** Take the first moment at which some machine of a group breaks a rule. Until then every
machine has kept the rules, so the group has done only what the cluster can do, as `PROOF_TRANSFER.md` proves. The
machine is then in a state of the cluster, and what arrives is an event of the cluster. The exploration has tried this
pair. If the program is ever in a state that the cluster does not have, this is itself a violation (D5).

A message can arrive twice, late, or never: the network of the cluster keeps every message it was given.

*Rejected after level 0:* every message addressed to the node, whether or not a node could have sent it. This was the
first plan. One node then has 956,286 states and 93.7 million pairs, almost all of them from votes that no node casts.

*In reserve:* every message that some node sends in some state, at any time. It needs no argument about the first
violation, and has up to 1.6 million pairs for a node.

Messages that leave are handed to the checker. They need not arrive anywhere.

### D3. Two copies of one record

The store is one file with two copies, each a block of 4,096 bytes: a checksum over the whole block, the number of the
group, the node's number, the copy's place, and the five stored fields. Each field begins a sector of its own. Otherwise
the whole record would fit one sector, no block could mix old fields with new ones, and levels 2 and 3 would test
nothing.

**One copy is whole on the disk itself before the other is touched.** All orders below follow from this.

- **To store:** write the first copy, sync, read it back. Then write the second, sync, read it back, and read the first
  once more. Only then may anything leave.
- **To start:** sync, then read both copies. Take the first if it is valid, otherwise the second. Store what was taken
  again in *both* copies, before the first step. Begin with the second copy; with the first if it is not valid, or if
  both are valid and differ.
- **If no copy is valid, or the file is missing:** refuse to start. Another start does no harm and helps if only a read
  went wrong. To make the store anew is forbidden: if no start helps, the node leaves the group.
- **To create:** a run of its own, which takes no step. It writes both copies of `init_node(p)`, syncs the file and its
  directory, reads both back, and reports the store as made. The caller may repeat it until then, and never afterwards.
  Every start, the first one too, reads the store.

| Choice | Without it |
|---|---|
| Two copies | a block torn by a power failure destroys the node |
| Reading the first back before writing the second | the first is silently torn; then a power failure tears the second |
| Reading the second back | its write is silently lost and messages leave. Later a power failure tears the first copy, and the old second copy is all that is left |
| Reading the first once more | at a start, the write of one copy hits the other. Both hold the same, so only this read shows it |
| The sync of a start | the process ended between a write and its sync. The start takes a copy that only the system's memory holds, and overwrites the one on the disk |
| Storing both again at a start | after a failed sync, the system may still show a copy that will never reach the disk, even if a later sync succeeds. Whoever trusts it sends what the disk does not hold |
| Beginning with the first if they differ | a failed sync wrote the first in part. The second is the only copy on the disk |
| The copy's place in the block | a copy written or read in the wrong place passes for the right one |

The tests of the store fail without each of these, except for beginning with the first: the simulator's failed sync
writes nothing, so this choice rests on the argument alone.

The first copy is always written first in a store. So if both are valid and differ, nothing has left since the older
one, and either will do. No counter is needed, and nothing in the store grows.

*The first draft* wrote both copies before it read either back, and started without a sync. Its own tests refuted it:
the process ended after a store's first write, the power failed during the next start, and both copies were torn.

*Alternative:* Longshore's `Files`, or the record area of UltraGraphDB's log. Both do more, and their states would be
counted too. The trial is to measure the rules, not these crates.

### D4. Started and finished are two calls

The program is written against a small trait: start one operation of the disk, ask whether it has finished, send bytes,
tell the outcome. The operations are to create and open the file, to read and write a copy, and to sync the file and its
directory. One aligned block, which the I/O owns, holds what is read and written. The program decides nothing while a
store is under way. The only implementation is on the simulator.

**Reads must reach the disk itself**, by direct I/O. A read that the system answers from its memory shows what was
written even if the disk has lost it, and the reading back of D3 would prove nothing.

The trait is a proposal. What it lacked, or had too much of, belongs in the result.

### D5. What is checked

The checker runs beside the program and knows more than it does. It calls `step` itself, keeps the nodes since the last
one from which anything left, and reads what the program cannot see.

| Rule | Check |
|---|---|
| 1 | before the first step, the disk holds `init_node(p)` whatever a power loss takes |
| 2 | at each quiet point, the program's node is the one `step` gives the checker for the same events |
| 3 | bad bytes change nothing: no step, no message |
| 4 | after every crash, the node restored is the last one from which a message or an outcome left, or a later one |
| 5 | after every restart, the program's node is what `step` gives for the restored node and `Event::forget()` |

Besides, the program's node is always a node of the cluster. Outside it, D2 would offer no messages, and the check would
be blind.

After the store was made, a start may be refused only if both copies on the disk are gone, and only in the two cases
that D6 names. Anything else is a failure: a program that always refuses would otherwise pass.

Rule 4 needs no separate check at the moment of sending. The explorer lets the power fail after every step, so it also
does so directly after a message has left.

### D6. Which faults the program must survive

| What happens | The program |
|---|---|
| Power fails. Of an unsynced block, each sector of 512 bytes is kept or lost | goes on from a node that rule 4 allows |
| The process ends and the machine goes on | the same |
| A write is short, or fails, or a sync fails | stops, and starts again from the disk |
| One write is silently lost, torn or put in the wrong place | notices when it reads back, stops, and starts again from the disk |
| One copy cannot be read, or a bit in it has changed | starts from the other and stores both again |
| A read fails, or shows another place, and the other copy is not valid | refuses, and starts the next time |
| Both copies are gone | refuses to start |

**One fault can cost the node its record if a power failure tears the other copy.** Two copies cannot prevent this. It
happens in two cases: one copy is damaged while the other is written and not yet synced; or the start that repairs a
torn copy writes in the wrong place and hits the good one. The program then refuses to start, as after the loss of a
disk, and the group goes on without it.

Power loss and the end of the process are not limited in number. Of the other faults, one may occur in a run. What two
of them do is not explored, and the result says so.

### D7. Five levels

| Level | Added |
|---|---|
| 0 | the core alone, without program or disk: how many states a node has, and how many pairs of state and event |
| 1 | the program on a disk that keeps or loses whole blocks |
| 2 | blocks cut at a sector |
| 3 | each sector kept or lost on its own |
| 4 | one further fault from D6 |

Each level runs for nodes 0, 1 and 2. It ends when every state is found, or after ten minutes. The next level starts
only if this one found every state. The explorer's own limit on states counts those it merges away too, so it is not
used.

**Level 0, measured** on 16 cores. Pairs leave the restart out; a store is a record, the node to store and the message
that waits for it.

| What may arrive | Node | States | Pairs | Different stores |
|---|:-:|---:|---:|---:|
| any message | 0, 1 | 956,286 each | 93,716,028 each | 2,018,853 each |
| | 2 | 27 | 2,646 | 57 |
| any message that some node sends | 0 | 3,294 | 144,936 | 6,981 |
| | 1 | 32,454 | 1,622,700 | 68,541 |
| | 2 | 27 | 1,026 | 57 |
| what arrives in the cluster | 0 | 761 | 29,542 | 978 |
| | 1 | 1,375 | 53,677 | 1,194 |
| | 2 | 25 | 876 | 45 |

Node 2 owns neither ballot and never leads. Longshore's explorer finds the same states as UltraState's. On one thread it
goes through about a million states a second, those merged away included; a world with a disk is larger, and slower.

**Every core works.** One exploration has one thread, so the work is split. Between two events, when no store is under
way and both copies are the same, a machine is nothing but its node and its disk. From each such *resting point* one
exploration runs a single event until the machine rests again, crashes and restarts included. The cores take resting
points from one list and add the new ones they reach.

This is right only if nothing else is left over at a resting point. So the digest of each one reached is compared with
that of a machine built afresh from its node and its disk.

**The aim is an exploration that closes:** any number of events and any number of crashes. Nothing in the program or its
store grows without bound, so this is possible. Whether it is affordable is the question.

**If a level is too large,** in this order:

1. Treat all unreadable copies as the same. The program only learns that a copy is not valid, and overwrites all of it.
2. Split the check: the store alone with arbitrary records, then the program with a store that keeps its promise.
3. Limit the number of events in a run.

### D8. Seventeen planted bugs

Each is compiled in by `--cfg ultrastate_mutant="<name>"`, and the exploration has to fail on it, naming the rule.

| Name | Bug | Rule |
|---|---|:-:|
| `node_first_step_unstored` | reports the store as made before the sync, and takes its first step | 1 |
| `node_directory_unsynced` | creates the file without syncing its directory | 1 |
| `node_back_after_failure` | goes on from the node before the step when a store fails | 2 |
| `node_no_checksum` | takes a message without comparing its checksum | 3 |
| `node_old_group` | takes a message of an older group | 3 |
| `node_wrong_address` | takes a message for another node | 3 |
| `node_sends_early` | takes the next event and sends its message before the sync has finished | 4 |
| `node_tells_early` | tells an outcome before the sync has finished | 4 |
| `node_one_copy` | sends once the first copy is synced; needs a damaged sector | 4 |
| `node_not_read_back` | sends without reading back; needs a write silently lost | 4 |
| `node_two_writes` | stores `prev_bal` and `prev_dec` one after the other | 4 |
| `node_after_failed_sync` | goes on after a failed sync | 4 |
| `node_trusts_read` | after a start, acts on what it read without storing it again | 4 |
| `node_half_repair` | after a start, stores only the other copy again; needs a failed sync | 4 |
| `node_second_early` | writes the second copy before it has read the first back; needs a torn write | 4 |
| `node_start_unsynced` | starts without the sync, and always writes the second copy first | 4 |
| `node_starts_anew` | begins at `init_node(p)` when both copies are damaged | 5 |

In the Synod, no step both stores and sends; a test of level 0 shows it for every pair. So a message never waits for the
store of its own step, and `node_sends_early` is a bug about the next one. The program can hold a message back, as the
steps of other protocols need, but this trial does not exercise it.

`node_starts_anew` needs two damaged copies. For this bug alone, two such faults may occur.

A bug that the exploration misses is a result too. Either the check has a hole, which is closed first, or the bug does
no harm, which is then shown.

### D9. The result

`openspec/notes/` gets a note with, for each level: states, time, machine, and which fault struck during which event of
the core. Pairs of fault and event that never occurred are named. It closes with one of these recommendations:

| Result | Recommendation |
|---|---|
| Level 4 closes within ten minutes | move the simulator, as planned |
| It closes after reduction 1 or 2 | move it; the stage checks in that form |
| It closes only with a limit on events | the user decides, knowing the limit |
| Not even that | do not move it for this purpose; rethink the check |
| A planted bug is missed for good | the same |

## What is shown, and how

| Statement | How |
|---|---|
| The Synod is safe at any size | proved, already |
| `step` is `Step` | compared, already |
| This program keeps rules 1 to 5 | explored, for these constants and the faults of D6 |
| The state changes only through `step` | explored here; by construction once the program is generated |
| The simulated disk behaves like a real one | trusted. Longshore runs the same tests on real kernels, without power cuts |
| Rule 6; two threads; progress | not shown |

## Critical review

Against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Finding | Met in |
|---|---|---|
| Purpose | Decide whether to move the simulator | D9 |
| Question | How many states has one machine with its disk? | D7 |
| Information | Longshore's recorded explorations; the counts of the committed crate | Context |
| Assumptions | The theorem reduces a group to one machine; merged worlds are the same, which the explorer audits | Context, D2 |
| Implications | A failure costs one small crate, not a move of thousands of lines | Proposal |
| Point of view | Whoever writes the generator's third crate; whoever relies on the check | D4, D6 |
| Clarity | Each rule has one check, each bug names its rule | D5, D8 |
| Accuracy | The checker computes `step` itself and does not ask the program | D5 |
| Precision | Levels with a fixed limit, and a table of results | D7, D9 |
| Depth | Process end, power loss and failed sync differ in what a later read shows | D3 |
| Breadth | Damaged and lost writes, bad bytes; what is left out is named | D6, Non-Goals |
| Logic | The first violation in a group meets a pair that the exploration has tried | D2 |
| Significance | The number of states comes before everything else | D7 |
| Fairness | A missed bug counts against the plan | D9 |

## Risks / Trade-offs

- **The Synod's store is the easiest case.** It holds five small fields and no log. If it closes, Raft's log may still
  not. Its events are not the easiest: the receipts name 86,256 pairs for it, 134,869 for Multi-Paxos, 2,826 for Raft,
  and 10,150 and 27,651 for Viewstamped Replication. → The note estimates the other protocols from the measured parts.
- **The Synod's messages never wait for the store of their own step.** The path that holds a message back is written but
  not explored. → The note says so; the next protocol with such a step covers it.
- **The pairs come from the cluster's specification.** Where a specification limits crashes, as that of Viewstamped
  Replication does, a program that crashes more often meets pairs that the list does not have. → The Synod's has no such
  limit. The note names this for the others.
- **The split at resting points is new.** Longshore's explorer was not built for it. → The digests are compared; if it
  does not work, the three nodes still run side by side.
- **The program is written for the check.** → It is meant as the generator's template, so it must stay plain: no
  shortcut that `gen` could not write for another protocol.
- **Longshore moves on.** → The commit is pinned; the trial does not follow.
- **A mistake in the checker hides a violation.** → The planted bugs, at least one for each rule.
