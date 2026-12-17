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

Longshore's explorations with a disk reached between 10,000 and 19,000 states a second on 16 threads. Ten minutes are
then 6 to 12 million states.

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

- one of the 30 local events
- one of the 68 messages for this node, whether or not any node could have sent it
- one of four kinds of bad bytes: altered, from an older group, for another node, too short

This covers more than any real group can send, so a rule that holds here holds in every group with these constants. A
violation may then come from a message that no group sends. The rules do not speak of a message's meaning, so this
should not happen; if it does, the result says so.

Messages that leave are handed to the checker. They need not arrive anywhere.

### D3. Two copies of one record

The store is one file with two copies, each a block of 4,096 bytes: the number of the group, the node's number, the five
stored fields, the copy's place, and a checksum over the whole block.

- **To store:** write the first copy, sync, write the second, sync, read both back. Only then may anything leave.
- **To start:** read both copies. Take the first if it is valid, otherwise the second. Store what was taken again in
  *both* copies, the other one first, before the first step.
- **If no copy is valid, or the file is missing:** refuse to start.
- **To create:** write both copies of `init_node(p)`, sync the file and its directory, read both back. The caller may
  ask for this until the program has reported the store as made, and never afterwards.

| Choice | Without it |
|---|---|
| Two copies | a block torn by a power failure destroys the node |
| Reading back | the second copy's write is silently lost and messages leave. Later a power failure tears the first copy, and the old second copy is all that is left |
| Storing both again at a start | after a failed sync, the system may still show a copy that will never reach the disk, even if a later sync succeeds. Whoever trusts it sends what the disk does not hold |
| The copy's place in the block | a copy written or read in the wrong place passes for the right one |

The first copy is always written first in a store. So if both are valid and differ, nothing has left since the older
one, and either will do. No counter is needed, and nothing in the store grows.

*Alternative:* Longshore's `Files`, or the record area of UltraGraphDB's log. Both do more, and their states would be
counted too. The trial is to measure the rules, not these crates.

### D4. Started and finished are two calls

The program is written against a small trait: read a copy, start a write or a sync, ask whether it has finished, send
bytes. It decides nothing while a store is under way. The only implementation is on the simulator.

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
| Both copies are damaged | refuses to start |

Power loss and the end of the process are not limited in number. Of the other faults, one may occur in a run. What two
of them do is not explored, and the result says so.

### D7. Five levels

| Level | Added |
|---|---|
| 0 | the core alone, without program or disk: how many nodes and pairs of node and event any message can reach |
| 1 | the program on a disk that keeps or loses whole blocks |
| 2 | blocks cut at a sector |
| 3 | each sector kept or lost on its own |
| 4 | one further fault from D6 |

Each level runs for nodes 0, 1 and 2. It ends when every state is found, after ten minutes, or after 20 million states.
The next level starts only if this one found every state.

**The aim is an exploration that closes:** any number of events and any number of crashes. Nothing in the program or its
store grows without bound, so this is possible. Whether it is affordable is the question.

**If a level is too large,** in this order:

1. Treat all unreadable copies as the same. The program only learns that a copy is not valid, and overwrites all of it.
2. Split the check: the store alone with arbitrary records, then the program with a store that keeps its promise.
3. Limit the number of events in a run.

### D8. Fifteen planted bugs

Each is compiled in by `--cfg ultrastate_mutant="<name>"`, and the exploration has to fail on it, naming the rule.

| Name | Bug | Rule |
|---|---|:-:|
| `node_first_step_unstored` | takes its first step before `init_node(p)` is stored | 1 |
| `node_directory_unsynced` | creates the file without syncing its directory | 1 |
| `node_back_after_failure` | goes on from the node before the step when a store fails | 2 |
| `node_no_checksum` | takes a message without comparing its checksum | 3 |
| `node_old_group` | takes a message of an older group | 3 |
| `node_wrong_address` | takes a message for another node | 3 |
| `node_sends_early` | sends before the sync has finished | 4 |
| `node_tells_early` | tells an outcome before the sync has finished | 4 |
| `node_one_copy` | sends once the first copy is synced; needs a damaged sector | 4 |
| `node_not_read_back` | sends without reading back; needs a write silently lost | 4 |
| `node_two_writes` | stores `prev_bal` and `prev_dec` one after the other | 4 |
| `node_after_failed_sync` | goes on after a failed sync | 4 |
| `node_trusts_read` | after a start, acts on what it read without storing it again | 4 |
| `node_half_repair` | after a start, stores only the other copy again; needs a failed sync | 4 |
| `node_starts_anew` | begins at `init_node(p)` when both copies are damaged | 5 |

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
| Precision | Levels with fixed limits, and a table of results | D7, D9 |
| Depth | Process end, power loss and failed sync differ in what a later read shows | D3 |
| Breadth | Damaged and lost writes, bad bytes; what is left out is named | D6, Non-Goals |
| Logic | More messages than a group can send: what holds here holds there | D2 |
| Significance | The number of states comes before everything else | D7 |
| Fairness | A missed bug counts against the plan | D9 |

## Risks / Trade-offs

- **The Synod is the easiest case.** It stores five small fields and no log. If it closes, Raft's log may still not. →
  The note estimates the other protocols from the measured parts. The stage itself measures them.
- **The program is written for the check.** → It is meant as the generator's template, so it must stay plain: no
  shortcut that `gen` could not write for another protocol.
- **Longshore moves on.** → The commit is pinned; the trial does not follow.
- **A mistake in the checker hides a violation.** → The planted bugs, at least one for each rule.
