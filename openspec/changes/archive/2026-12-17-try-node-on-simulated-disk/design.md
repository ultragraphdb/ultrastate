## Context

`step` takes a node and an event and returns the next node and the messages to send. It does no I/O. A program has to
store the node, send the messages and start again after a crash. [`PROOF_TRANSFER.md`](../../../../docs/PROOF_TRANSFER.md)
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
- A program fast enough for production: each store writes a new file, and waits for two syncs.
- A disk that loses or changes what it has confirmed. Where the data matter, that is the task of a file system that
  checks its blocks, such as ZFS, on redundant disks. `PROOF_TRANSFER.md` says so.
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

### D3. A new record replaces the old one

The store is one file, the record: the number of the group, the node's number, and the five stored fields.

- **To store:** write the new record to a second file, sync it, give it the name of the first, sync the directory. Only
  then may anything leave.
- **To start:** read the record and store it again, before the first step. If there is none, or it is another node's,
  refuse. The node then leaves the group.
- **To create:** a run of its own, which takes no step. It stores `init_node(p)` and reports the record as made. A
  record that is there already stays. The caller may repeat this until then, and never afterwards. Every start, the
  first one too, reads the record.

A rename takes effect whole or not at all. So under the record's name there is always a whole one, of any length, and
the program needs neither a checksum nor a second copy.

| Choice | Without it |
|---|---|
| Syncing the new record before the rename | after a power failure the name may stand for an empty file |
| Syncing the directory | the old record may come back after a message has left |
| Storing again at a start | the process ended, or a sync failed, after the rename. The system shows a record that the disk may never hold. Whoever trusts it sends what the disk does not know |
| Leaving a record that is there | to create once too often makes the node forget what it promised |

The tests of the store fail without any one of these.

*Written first, and dropped:* two copies with checksums, overwritten in turn and read back. This also survives one lost
or damaged block. But that is the file system's task, it took twice the code, and two faults still defeated it. Its
first order of writes was wrong as well: the process ended in a store, the power failed during the next start, and both
copies were torn.

*Alternative:* Longshore's `Files`, or the record area of UltraGraphDB's log. Both do more, and their states would be
counted too. The trial is to measure the rules, not these crates.

### D4. Started and finished are two calls

The program is written against a small trait: start one operation of the disk, ask whether it has finished, send bytes,
tell the outcome. The operations are those of D3: read, write, sync, rename, and sync the directory. The program decides
nothing while a store is under way. The only implementation is on the simulator, where an operation takes up to four
calls to the system, and a crash can fall between any two.

The trait is a proposal. What it lacked, or had too much of, belongs in the result.

### D5. What is checked

The checker runs beside the program and knows more than it does. It calls `step` itself, knows which records may be
there after a crash, and reads the disk whenever the machine is cut off.

| Rule | Check |
|---|---|
| 1 | before the first step, the disk holds `init_node(p)` whatever a power loss takes |
| 2 | at each quiet point, the program's node is the one `step` gives the checker for the same events |
| 3 | at each quiet point, bad bytes change nothing: no step, no message. Tried with every message there is |
| 4 | after every crash, the disk holds the record from before the step under way or the one after it; only the latter once a message or an outcome has left, or the program waits again. And while the program stores, it takes nothing |
| 5 | after every restart, the program's node is what `step` gives for the restored node and `Event::forget()` |

Besides, the program's node is always a node of the cluster. Outside it, D2 would offer no messages, and the check would
be blind.

Rule 4 is checked more strictly than it is written: a program may also store later, as long as nothing leaves before.
This one does not.

Once the record was made, no start may be refused, and what `step` gives has to leave. A program that always refuses, or
never sends, would otherwise pass.

Rule 4 needs no separate check at the moment of sending. The explorer lets the power fail after every step, so it also
does so directly after a message has left.

### D6. Which faults the program must survive

| What happens | The program |
|---|---|
| Power fails. Each write and each rename not yet synced is kept or lost | goes on from a node that rule 4 allows |
| The process ends and the machine goes on | the same |
| A call to the system fails, whether it did its work or not | stops, and starts again from the disk |
| There is no record, or it is another node's | refuses to start |

Power loss and the end of the process are not limited in number, with one exception: the process ends at most twice in a
row at level 1 and once at level 2, without a power loss or a quiet point between. One call may fail in a run. What more
ends in a row or two failures do is not explored, and the result says so.

### D7. Three levels

| Level | Added |
|---|---|
| 0 | the core alone, without program or disk: how many states a node has, and how many pairs of state and event |
| 1 | the program on a disk that works, with crashes |
| 2 | one call to the system fails |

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

**Cut into pieces.** Between two events, when no store is under way, a machine is nothing but its node and its disk.
After a power loss, it is its disk alone. Each such point is a *root*. A piece of the exploration begins at a root and
ends at the next ones. The explorer takes all new roots at once as a layer: its first decision picks one, and then every
core works. The layer's results are the next layer. Nothing has to fit into one long run, so any number of events, power
losses and starts is covered.

The simulator alone could not do this. Its digest holds a clock and counters that only grow, so no loop of crashes ever
closes. A piece therefore begins at a machine built anew from its root.

Within a layer, Longshore's explorer merges machines with the same digest. Its own audit follows both lists of answers
from there on, and fails if they differ. It does fail when the digest leaves out the simulator's state, the checker or
the phase.

A piece is right only if nothing else is left over at a root. Two checks speak for it. The machine comes to rest in as
many states as level 0 has counted. And a machine that goes on for a second event, instead of being built anew, comes to
the same roots.

**Levels 1 and 2, measured** on 16 cores. Both find every state.

| Level | Node | Roots at rest | Roots switched off | States | Time |
|---|:-:|---:|---:|---:|---:|
| 1, the process ends at most twice in a row | 0 | 761 | 177 | 2,927,902 | 34 s |
| | 1 | 1,375 | 177 | 2,789,579 | 32 s |
| | 2 | 25 | 126 | 848,643 | 10 s |
| 2, at most once in a row | 0 | 1,522 | 354 | 8,304,320 | 90 s |
| | 1 | 2,750 | 354 | 7,952,906 | 94 s |
| | 2 | 50 | 252 | 2,595,947 | 31 s |

Both levels stay below 2 GB of memory.

At level 2, each root occurs twice: before the failure and after it. Each call to the system has failed in each store,
in each start and in the making of the record, once with its work done and once without. `SendNextBallot`,
`SendBeginBallot`, `SendSuccess`, `StartPolling`, `SendLastVote`, `SendVoted`, `LastVote` and `Voted` store nothing, so
no call can fail during them.

**If a level is too large,** in this order:

1. Split the check: the store alone with arbitrary records, then the program with a store that keeps its promise.
2. Limit the number of events in a run.

### D8. Fourteen planted bugs

Each is compiled in by `--cfg ultrastate_mutant="<name>"`, and the exploration has to fail on it, naming the rule.
`scripts/trial-planted.sh` runs them all. Each is found.

| Name | Bug | Rule | Level |
|---|---|:-:|:-:|
| `node_made_early` | reports the record as made before the directory is synced | 1 | 1 |
| `node_drops_node` | keeps the old node after a step that stores nothing | 2 | 1 |
| `node_no_checksum` | takes a message without comparing its checksum | 3 | 1 |
| `node_old_group` | takes a message of an older group | 3 | 1 |
| `node_wrong_address` | takes a message for another node | 3 | 1 |
| `node_sends_early` | takes the next event and sends its message before the store has finished | 4 | 1 |
| `node_tells_early` | tells an outcome before the store has finished | 4 | 1 |
| `node_no_sync` | renames the new record without syncing it | 4 | 1 |
| `node_directory_unsynced` | goes on after the rename without syncing the directory | 4 | 1 |
| `node_two_writes` | stores `prev_bal` and `prev_dec` one after the other | 4 | 1 |
| `node_trusts_read` | after a start, acts on what it read without storing it again | 4 | 1 |
| `node_only_syncs` | after a start, syncs the directory again and stores nothing | 4 | 2 |
| `node_after_failed_sync` | goes on after a failed sync | 4 | 2 |
| `node_starts_anew` | begins at `init_node(p)` when there is no record | 5 | 1 |

In the Synod, no step both stores and sends; a test of level 0 shows it for every pair. So a message never waits for the
store of its own step, and `node_sends_early` is a bug about the next one. The program can hold a message back, as the
steps of other protocols need, but this trial does not exercise it.

`node_no_sync`, `node_directory_unsynced` and `node_after_failed_sync` also spoil the making of the record, and so break
rule 1 first. To see rule 4 broken, every bug under this rule is looked for after the first step.

`node_starts_anew` needs a start before the record was made. No caller may do this, and the exploration tries it once.

A bug that the exploration misses is a result too. Either the check has a hole, which is closed first, or the bug does
no harm, which is then shown.

### D9. The result

`openspec/notes/` gets a note with, for each level: states, time, machine, and which fault struck during which event of
the core. Pairs of fault and event that never occurred are named. It closes with one of these recommendations:

| Result | Recommendation |
|---|---|
| Level 2 closes within ten minutes | move the simulator, as planned |
| It closes after reduction 1 | move it; the stage checks in that form |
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
| A disk returns what it has confirmed | trusted; the task of the file system |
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
| Breadth | Crashes, failed calls, bad bytes; what is left out is named | D6, Non-Goals |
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
- **The exploration in pieces is new.** Longshore's explorer was not built for it, and it is right only if nothing but
  the root matters. → The two checks of D7.
- **Ends of the process in a row are limited.** → At level 1, two in a row reach the same roots as one; a test holds it.
  Level 2 is explored with one.
- **The program is written for the check.** → It is meant as the generator's template, so it must stay plain: no
  shortcut that `gen` could not write for another protocol.
- **Longshore moves on.** → The commit is pinned; the trial does not follow.
- **A mistake in the checker hides a violation.** → The planted bugs, at least one for each rule.
