# Simulated disks and networks, and a check of the program around the core

A planning note. Steps 0 and 1 are built; the [result](2026-12-17-one-node-on-a-simulated-disk.md) of step 0 and the lines
of both are entered here. The
note rests on reading the code and the notes of Longshore (`8ea679a8`), UltraGraphDB (`a3cd96e9`) and this repository on
2026-12-17; nothing was run. Line counts of existing code are counted, those of new code are estimates.

## In short

- **The gap is real.** The proofs assume that the program around a core keeps [six
  rules](../../docs/PROOF_TRANSFER.md#what-the-calling-program-must-do), such as "store first, then send". Today these
  rules are text. Nothing checks them.
- **Longshore's simulator can close it.** It simulates sockets, files, a disk and time, and its every random decision
  can be answered by an explorer. Its disk and network can be lifted without its I/O interface.
- **The proofs make the check small.** They already say that a group is safe if each machine keeps the rules. So one
  machine, with its disk and an arbitrary network, is explored exhaustively. Whole groups run from seeds, for what the
  rules do not cover.
- **Most of the program can be generated,** into a third crate that ships and that the simulation runs unchanged. The
  client can follow once it has a specification.
- **The trial has closed.** One node of single-decree Paxos, with its program and its disk, is explored completely on
  Longshore's simulator as it is, in three to four minutes with one failed call. All fourteen planted bugs were found.
- **"Certain" means: certain for the simulated disk and network, within stated bounds.** It is not a statement about
  every real drive. Comparing the simulator with real hardware is a task of its own.

## Decided on 2026-12-17

1. **The simulator moves** from Longshore into UltraState. After the trial, this was approved as the next step. Its
   change is [`move-the-simulator`](../changes/archive/2026-12-18-move-the-simulator/proposal.md).
2. **UltraState simulates whole clusters** with their disks and networks.
3. **Longshore is specified and proved** as far as possible: the cache, files, the S3 client, TCP.
4. **A new key-value store is built in UltraGraphDB,** which runs on its own or as part of the database. It is the first
   real use of the generated replica and client, and shows whether they are pleasant to work with.
5. **UltraGraphDB gets its own VSR.** It starts as a copy of the specification and proof of the example and is then
   changed to fit. The example stays general and belongs to the theater of the book.
6. **VSR comes earlier in UltraGraphDB,** with the key-value store instead of in stage 8. Design errors then show while
   they are cheap to correct. The tile store and the query core can also be built on a replicated log from the start,
   one that may take uncommitted rounds back, instead of being adapted to it later. `ROADMAP.md` and the prerequisites
   of `stage-8-vsr` have to follow. Stage 6.4, the log on Longshore's I/O, still comes first.
7. **Damaged blocks are the file system's task.** Where the data matter, it checks its blocks, as ZFS does, and stands
   on redundant disks. A program around a core survives crashes and failed calls, not a disk that loses or changes what
   it has confirmed.
8. **`ultrastate_sim` is not published.** Only tests use it, so Longshore can be released without it. Longshore's
   feature `sim` goes, and with it the simulator in its published crates. Until UltraState has a public release,
   Longshore names the branch `main`, and its lock file holds the commit.
9. **UltraGraphDB no longer extends `SimStorage`.** The faults of stage 6.5 come from the shared disk.

## Why the program around the core needs a check

Antithesis [tested Raft implementations](https://antithesis.com/blog/2026/finding-bugs-in-raft-implementations/) in a
simulated environment and found bugs in every one. It describes three, all in HashiCorp Raft, found within one hour.
Network faults alone were enough to make replicas diverge.

| Bug | Where it lies | What would find it here |
|---|---|---|
| Heartbeats are handled on a second thread, which changes the term while the main thread works with it | concurrency around the core | rule 2, "change the state only through `step`", forbids it. A simulator with one thread does not show it; `loom` does |
| A transfer of leadership never ends if the leader steps down meanwhile | an extension that nobody had specified | [`raft_transfer`](../../examples/raft/raft_transfer) specifies it; a check of progress once the faults stop |
| A snapshot is installed without discarding the old log, and the follower never catches up | a rule of the paper that the specification leaves out | groups run from seeds, with a check that all replicas agree in the end |

The table also shows the limit: a simulator replaces neither the specification nor `loom`.

## What Longshore's simulator does today

`longshore_common::sim`, 7,832 lines without `unsafe`, with 11,456 lines of tests:

| Part | What it offers |
|---|---|
| **Chooser** | Every random decision goes through it: from a seed, or from a list of answers. An explorer thus tries every answer. `ultrastate_sweep` has the same chooser, ported from Longshore |
| **Network** | TCP and Unix-domain streams, UDP. Refused connects, resets, short sends, partial receives, flipped bits, delays, reordered reports, lost datagrams, a cut between sockets and an address |
| **Packet link** | Two ends, with loss, duplication, delay and reordering. Seeded only |
| **Disk** | Files and directories, each with what is durable and what is only written. Short, torn, lost and misdirected writes, silent or reported; read errors; flipped bits; failed syncs; refused reservations |
| **Power loss** | Every write that no sync covered is kept, dropped or cut at a sector, each on its own. Also the end of the process alone, which keeps what was written |
| **Placed faults** | A fault at exactly the n-th file operation |
| **Same checks on a real kernel** | The contract suites of the interface run on the simulator, on `epoll` and `kqueue`, and on `io_uring` |

**It has found bugs that matter.** In the log of Longshore's cache: a stop that never ended, a valid log that was
refused, an unfinished log renamed over the old one. In UltraGraphDB's write-ahead log, which runs on the same
simulator: two logs lost at the next opening, and a log that vanished without a report.

## What is missing

| Gap | Why it matters | Needed for |
|---|---|---|
| **Several machines.** One simulator is one machine with one disk. A power loss ends every node in it. Longshore's design excluded several machines on purpose | a group needs machines that fail one at a time | groups |
| **A machine that returns with an empty or an old disk** | the case the [production VSR note](2026-12-16-production-vsr-recovery.md) is about | groups |
| **Silent and one-way partitions.** A cut resets open connections at once, so both ends know | a real partition is silent, and that is what makes it dangerous | groups |
| **Distance.** Bytes arrive in the step in which they are sent; only operations are delayed | messages that overtake each other across machines | groups |
| **A clock for each machine.** There is one, and it advances evenly | leases and time-outs under clocks that drift, jump or stand still | groups |
| **Two processes under one number** | rule 6 | one machine |
| **A full or stalled disk.** Only a file's own limit can be reached | space runs out for all files at once | one machine |
| **Damage across files.** A misdirected write stays in its file | a superblock and a log can damage each other | one machine |
| **Coverage by fault.** Faults are counted, not matched with the step they hit | it answers "covered to which degree" | the new stage |
| **Comparison with real drives.** The contract suites compare behaviour without faults. I found no check of what a real drive keeps after a power cut | the simulator is a model, and a model can be wrong | trust in the result |

**Not a gap but a border:** two threads on one memory. That stays with `loom`.

UltraGraphDB plans almost exactly the missing part: a *stress simulator* with whole groups of replicas, journals on the
simulated disk and a simulated network, from one seed (`vsr-checking.md`). It is not built. A general simulator would
fill that place rather than compete with it.

## What to move, and what to leave

| Part | Lines | Where |
|---|---:|---|
| Chooser, random numbers, digest | 941 | one version for both, in the new crate; `ultrastate_sweep` uses it from there |
| Disk | 4,070 | the new crate. 16 of its 18 files do not mention Longshore's operations or limits; the other two take `Op` apart and become the adapter |
| Packet link | 549 | the new crate, extended from two ends to many machines |
| Sockets, receive area, ring | 2,272 | the connection logic moves; what mirrors `io_uring` stays |
| `Io`, `Op`, `Engine` and the contract suites | – | stay in Longshore |

**The new crate, `ultrastate_sim`,** has no dependencies and knows no `Io`. It offers machines, disks, links and clocks
through plain calls: write these bytes, sync, send to that machine, lose power. Two thin adapters use it: Longshore's
`World`, and the [trait](#the-io-trait) for programs around a generated core.

Rejected:

- **Moving `Io` and `Engine` as well.** UltraState would take on the operations of `io_uring`, which a protocol does not
  need.
- **Letting UltraState depend on Longshore for good.** Longshore's tests are to use UltraState, so each would depend on
  the other, and Cargo would see two versions of `longshore_common` with different types.

**When is the move right?** Longshore's tests compare trace hashes, and its explorations count states. After the move,
the same seeds must give the same hashes, the same bounds the same counts, and its 17 deliberate bugs must still be
found. That is a strict test and it already exists.

**To settle:**

- **Publishing,** settled: the new crate is not published, and Longshore's feature `sim` goes.
- **Licence.** Both are under Apache-2.0. Longshore's files name the Carver Automation Corporation, and its `NOTICE`
  credits UltraGraphDB and Apache Iggy for the rules of the disk. Both notices move along; this repository has no
  `NOTICE` yet.
- **The explorer.** `longshore_explore` can do four things that `ultrastate_sweep` cannot: replay a world that C code
  has allocated in (TLS), sample instead of exhausting, exempt a fault from the budget, and treat waiting times as a
  kind of their own. Longshore can keep its explorer until these are added.

## The new stage

After the proof and the comparison of `step` with `Step`, a third question remains: does the *program* keep the rules
under which the theorem holds?

### One machine, exhaustively

The program runs as it is, with the generated core, its storage and its sending. The explorer answers every decision:
which message arrives next, whether the disk fails, when the power goes. Everything outside the machine is arbitrary.

| Rule | What is checked |
|---|---|
| 1. Start at `init_node(p)`, stored before the first step | the disk after a power loss at any point of the first start |
| 2. Change the state only through `step` | between two quiet points, the node is what `step` gives for the event delivered |
| 3. Deliver only messages of this group, unaltered | the network damages messages and mixes in those of an older or another group; none may reach `step` |
| 4. Store first, and whole | whenever a message leaves the machine, **every** state in which a power loss could leave the disk now must hold a node that accounts for that message |
| 5. Restart from the last node stored | the node after each restart, compared with what was durable |
| 6. Run each node once | a second process on the same disk is refused. That no second process runs on *another* machine is not shown: that is the task of the service which hands out the numbers |

Rule 4 shows what a simulator can do that a test on a real machine cannot: it knows what is durable, so it need not wait
for a power loss to strike at the wrong moment.

**Why one machine is enough for safety:** the theorem speaks of any number of machines that keep the rules. This is what
UltraState can add to the usual simulation, which has to run the whole group and can only sample it.

### Whole groups, from seeds

For everything the rules do not name: progress once the faults stop, replicas that agree in the end, snapshots, changes
of the group, and what nobody thought of. Clients' histories are judged by the linearizability tester that
`ultrastate_sweep` already has. A seed that fails replays as an ordinary test.

### What the receipt says

- the bounds: faults, crashes, departures from the usual order, sizes
- **a table of faults against steps:** which fault struck during which step of the core, and which pairs never occurred.
  An empty field is named, not hidden
- the deliberate bugs found: sent before the sync; synced the file but not its directory; stored two fields in two
  writes; confirmed after a failed sync; took a message of an older group; started a second process
- what is not claimed: real drives, threads, progress beyond the seeds

## A third crate: what can be generated

Today `gen` writes two crates: the core and its check. A third, `<name>_node`, can hold the program around the core. It
is the crate that ships, and the simulation runs this same crate. Only the thin layer below it changes: the simulated
disk and network in the check, the real ones in production.

| Part | Source | Generated |
|---|---|---|
| **Bytes of a message and of a stored node,** with a checksum and the number of the group | the types, whose checked constructors refuse every value outside its set | all |
| **Which fields are stored** | the restart event: a field is stored if the node after a restart depends on it. One line must name that event: `Forget`, `Restart` or `Crash` | all but that line |
| **Start and restart** | `init_node`, the stored fields, the restart event | all |
| **Step, store, then send** | the same loop for every protocol | a library, written once by hand |
| **Delivery to the right node** | the field `to` | all |
| **The simulated group and its checks** | the generated cluster: its actions, `next`, and its claims | all |
| **When a timer fires, which ballot to try** | not in the specification, which allows each local event at any time | a hook. The check tries every moment; the program chooses one |
| **The client** | not in the specifications: they know a request only as an event | nothing yet, see below |
| **The commands themselves, connections, finding the other nodes** | outside the protocol | nothing |

**Measured by the six rules:** the crate keeps 1, 2, 4 and 5 by its construction, since the program no longer reaches
`step` or the store. It keeps 3 as far as a checksum and a group number can tell. Of 6 it keeps the half that a lock on
the disk can give.

**The check does not trust the generator.** The generated cluster runs beside the simulated one. Each node that becomes
durable must be one that `next` gives, and a message may leave only if the cluster's `net` holds it. Were a stored field
forgotten, the node after a restart would differ from the cluster's. `next` itself is compared with the specification
already.

**Limits:**

- **Storage as one record suits small nodes.** Viewstamped Replication stores two numbers, the Synod five. Raft stores
  its whole log, and writing all of it at each step is right but slow. A log that grows on disk needs its own
  specification, on top of `Disk`.
- **The sizes are fixed.** The committed crate of Viewstamped Replication allows one change of view and one log entry. A
  production crate is generated with large sizes, and the simulation runs the small one. What carries over from one to
  the other has to be argued, as `PROOF_TRANSFER.md` does for `step`.

### The client

Nothing in TLA+, in the proofs or in Longshore stands against a specified and generated client. It numbers its requests,
repeats them after a time-out, and turns to another replica when one is silent. Each of these is a step of a
deterministic machine, with the time-out as an event. Three things are missing:

1. **Request and reply as messages.** The example knows a request only as a local event and sends no reply. Both belong
   in the specification of the production VSR. The example stays as it is.
2. **A second kind of node.** `gen` accepts one set of nodes of one type `Node`, with one `Step`, and every message must
   be addressed to a node of that set. A client with a state of its own does not fit. There are two ways:
   - *Without changing `gen`:* replicas and clients share one numbering, and `Node` has a field for the role. From
     reading the generator this should be accepted; it has not been tried. Each node then carries the fields of both
     roles.
   - *With a change:* `gen` learns two kinds of nodes. This is the cleaner way, once the first has shown that the
     specification is right.
3. **A small state space.** The VSR example alone has 18 million states. So the client is specified against a *service*
   that keeps one log and executes each request number once, not against whole replicas. What it relies on is what VSR,
   with a table of clients, has to prove. `raft_sessions` is joined to Raft's core in this way, and there the two sides
   are still compared by eye.

**Its claims:** a request takes effect at most once; an accepted answer belongs to the client's own request; what was
answered stays. That an answer arrives at all is progress, and is tested from seeds.

**It needs no disk.** After a crash, the paper lets a client ask the replicas for its last number and add 2. Direct I/O
serves the replica; the client needs only the network.

### The I/O trait

The specification and `step` know no I/O. The program around them, in the third crate, is written against a small trait
of UltraState's own: send, receive, store, read back, the time. It has two implementations:

- **the simulator,** in `ultrastate_sim`
- **Longshore's `Io`,** in an adapter crate of its own beside Longshore. UltraState never depends on Longshore, and
  Longshore's published crates do not depend on UltraState

The trait has to be shaped by the harder of the two, which is direct I/O:

- **Start and finish are two calls.** With `io_uring`, a write is started now and reported later. The program waits for
  that report before it sends; a trait whose calls block would hide this moment, and with it the errors of rule 4.
- **Whole blocks in aligned buffers,** which the implementation provides. The simulator refuses whatever direct I/O
  refuses.
- **Static dispatch, and no allocation after the start,** as everywhere here.

**What no proof gives** is that the two implementations behave alike. As Longshore does today, one suite of tests has to
run on both.

## Proven storage

A simulator finds errors within its bounds. A proof needs the disk as a specification. So the disk and the network are
written once in TLA+, as modules that any protocol can use:

1. **`Disk`:** what is written and what is durable, write, sync, power loss, and the faults that a program must survive.
2. **The simulator is compared with it,** as `step` is compared with `Step` today: whatever the simulated disk does, the
   specified one must allow.
3. **Storage is proved against it,** for any number of crashes. Explorations end at two.

Then the proof, the exploration and the test on the real kernel speak of one and the same disk. Without step 2, they
would speak of two.

## First application: Longshore

| Order | Part | What is to be shown | Why here |
|---|---|---|---|
| 1 | **Who owns a key, and the mode `through`** in the cache (about 2,800 lines) | a read after a confirmed write never returns the older object, however the owners change | nodes and messages, as in our examples. **The first use case:** this part has a known bug, which the specification has to show before the corrected design is proved |
| 2 | **`Files`:** poisoning and ordered sequences (2,800) | its invariants F1 to F10, above all F8: what was synced survives a power loss | they are written down already, and everything below stands on them |
| 3 | **The cache's log:** stop, start, rewrite (4,300) | the log never names bytes that are not there | the most recorded bugs; needs `Disk` |
| 4 | **Claims on a fetch** (630) | one fetch for each block, one answer for each waiter | already a pure function: the best trial for *replacing* code by a generated core |
| 5 | **The life of a TCP connection** (4,400) | each message once and in order | state tables exist, but the code is the most entangled |

"Everything that can be proved" ends before these parts, each with the tool that fits it: checksums and parsers
(fuzzing, mutation), TLS (exploration, the libraries' own tests), atomics (`loom`), the memory order of `io_uring`
(tests on the real kernel).

**Simpler as protocols, not always as code.** None of these parts uses consensus, not even the cache: each node computes
the owner of a key from its own list of members. Whether that can be enough for the mode `through` is what its
specification has to show. The effort lies elsewhere. The protocols of the examples were specified first, while this
code exists and has to be compared with its specification.

**The key-value store does not wait for all of it.** It needs `Files` and the log. VSR allows messages to be lost,
repeated and reordered, so its safety does not depend on a proof of TCP, and it has no use for S3.

In most of these parts, decisions and I/O are mixed. There, a specification first *describes* the code. Only where the
decisions are separated can a generated core replace it.

## First on VSR: a key-value store

It is a new part of UltraGraphDB, not its present engine: that one is a key-value store inside a partition, and the tile
store replaces it. The new one is simpler than the graph in structure, but needs everything that replication needs. What
its developer writes is one type:

```rust
impl Service for KeyValue {
    type Command = Command; // Get, Put, Delete, CompareAndSet
    type Reply = Reply;

    fn apply(&mut self, command: &Command) -> Reply { /* an ordinary map */ }
    // and: save the state, load it again
}
```

Server, client and test are then a few lines each. The names are a proposal; none of this exists:

```rust
Replica::open(config, KeyValue::default())?.run()?;               // the server
let reply = Client::<KeyValue>::connect(&servers)?.call(&put)?;   // the client
simulate::<KeyValue>(bounds);                                     // the test
```

**The test needs no model of its own.** `apply` has the shape of `SequentialSpec::invoke` in `ultrastate_sweep`. So the
service, run alone, is the reference against which the linearizability tester judges the simulated group. What it cannot
find is an error in `apply` itself, which an ordinary test finds.

**What the specification lacks for this.** A crate generated from today's example cannot run a store:

1. **Request and reply, and the table of clients,** so that a repeated request takes effect once.
2. **Checkpoints and state transfer** (VR Revisited, §5). Without them the log is full after `MaxLog` commands, and
   every step copies all of it.
3. **The log on disk,** if the data must survive a power loss of all replicas at once. As published, VSR keeps it in the
   memory of a majority. The first version may stay so, if it says so.

**Commands of any length.** `step` only copies an operation and never looks into it. So the core can carry a short name
for a command, such as a checksum, while the bytes lie beside it. This adds a rule: a replica acknowledges a command
only when it holds its bytes.

**Large objects,** such as images and films. The graph has no place for them, and UltraGraphDB no plan: the future tile
store refuses a value above 16 KiB, and `STORAGE.md` only says that a later format may add them if a workload asks. The
graph then holds only a key, and the key-value store the object. Large objects need a way of their own:

- **Not through the log.** The log would write each object a second time on every replica, and one film would hold up
  every small write behind it.
- **Never changed, and named by the SHA-256 of their content.** Two replicas then cannot hold different objects under
  one name, so the bytes need no agreement. It is enough that a majority has stored them. Only what changes goes through
  VSR: which names exist, and who refers to them.
- **The object first, the reference after.** The graph commits a node only once its object is stored by a majority.
  Deletion goes the other way round. What a crash leaves in between is an object without a reference, which is cleaned
  up later, and never a reference without an object.

The claim, *a committed node never names a missing object*, joins two groups that VSR's proof treats one by one. It
needs a small specification of its own.

**Where a developer can go wrong:**

| Mistake | What helps |
|---|---|
| `apply` reads the clock, draws a random number or depends on the order of a hash map, so replicas drift apart | such values travel in the command. The simulation compares the replicas' states at each commit number |
| Reading from the primary's memory, which may no longer be the primary | every read goes through the log at first. Faster reads follow, specified like `raft_reads` |
| Taking "no answer" for "not done" | `call` repeats the request under its number until a deadline, and then returns "no response" |
| A group of another size | the size is fixed when the crate is generated. Crates for three and five are offered ready-made |

## Then: VSR for UltraGraphDB

The layers, from the bottom up:

1. **`Disk` and `Files`,** specified, proved and explored.
2. **The write-ahead log** (`ultragraphdb_transactions_wal`, 9,884 lines, on Longshore's `Io`). It has 14 explorations
   and 21 deliberate bugs, and no proof. It also keeps the superblock's record.
3. **VSR with what production needs,** as the [other note](2026-12-16-production-vsr-recovery.md) lists it. Each
   addition gets its specification and its proof.
4. **The program of one replica,** explored on its own against the rules.
5. **Whole groups,** from seeds: the stress simulator of UltraGraphDB's plan.

**Where it plugs in.** `OrderedLog` is the seam: the commit step, the sequencer and the metadata group write their
rounds to it, and VSR is its planned second implementation. A round is already the same bytes in the log and on the
wire, and it holds decisions, so that replaying it gives the same state everywhere.

**The binary protocol is no obstacle.** Only one of its layers belongs in TLA+:

| Layer | What to do |
|---|---|
| **The bytes:** frames, checksums, encodings | no specification. Round-trip tests and the existing fuzzing. VSR asks one thing of them: a frame arrives unaltered and belongs to this cluster, or it is refused. The header has both checksums and the cluster's number |
| **The conversation:** sessions, request numbers, resends, commits in doubt (`PROTOCOL.md`, 11.5) | **this is worth a specification.** It is a protocol between client, compute, system group and partitions, described in prose. Claims: a commit takes effect at most once; "not committed" is never said of one that was; a stored reply belongs to its request |
| **The contents:** queries, terms, results | opaque to both |

`ClientCore` does no I/O and takes the time from outside. So it can run in the simulator as it is, with each of its
steps compared with what the specification allows. Replacing it by a generated one is possible and not necessary. VSR's
own client would sit inside: the architecture makes compute the client of each group.

**The most likely pitfalls:**

1. **A log that takes rounds back.** After a change of view, uncommitted rounds can be replaced.
   `LogEvent::SuffixReplaced` exists for this, but no code outside its own tests reacts to it: on one node it never
   happens. Whatever the commit step decided on top of such a round must be undone.
2. **State that only the primary's memory holds.** The system group marks commits in flight. The protocol says how long
   a group that has just started must wait because it has no marks. I found no such rule for a new primary after a
   change of view, which has none either. The architecture lists the home of these marks as an open point.
3. **Proofs end at the group.** VSR is proved for one group. A commit touches several: partition, sequencer, system
   group. What they promise each other is the specification of the conversation above.
4. **Two versions in one group** during a rolling update must derive the same state from a round. Rounds name their
   derivation version; the switch has to go through the log, as the architecture plans.

**The change from compio to Longshore** is planned (issue 4 of UltraGraphDB, open). Only the crate of the new
write-ahead log runs on Longshore so far, and the database does not use it yet. It replaces the I/O for disk and
network, not the protocol above it. It need not wait for UltraState: Longshore's `Io` has a simulator already, and the
replica reaches it through the adapter. Two points of the issue matter here:

- **Many writes in flight,** 32 of 1 MiB in its example. After a power loss, a later write may be on the disk and an
  earlier one not. So a message waits until its own entry *and every earlier one* is durable. The simulated disk covers
  this: it keeps or loses each unsynced write on its own.
- **Log segments that are used again.** They still hold valid entries of their former use, which a restart must not take
  for new ones. This belongs among the deliberate bugs.

**What may be replaced.** The replica is not built and the migration lies ahead, so the plans can still change. The
question is where a proof buys something:

| Part | Advice |
|---|---|
| **The replica** (`stage-8-vsr`, not begun) | generate it |
| **The conversation** (sessions, commits in doubt) | specify it first, and change it where the specification shows a simpler design. Two of its points are open in the architecture anyway: where the mark of a commit in flight lives, and whether the session check needs a round trip |
| **`ClientCore`** | compare it with that specification; generate it if the conversation changes much |
| **Frames, queries, terms, the store** | no gain from this approach. Keep them, or rewrite them for other reasons |

**Whether the generated replica is better has to be measured.** It is better in what is known about its correctness. Its
speed is open: `step` takes the node by value and gives a new one, and today the node holds the whole log. `stage-8-vsr`
already names the measures: messages and bytes for each entry, round trips, syncs, no copy of a body, no allocation. The
key-value store should be held to them before UltraGraphDB decides. What `stage-8-vsr` plans beyond the example, such as
changes of members, view changes that carry only headers, and acknowledgement from memory, each needs its specification
and proof as well.

**One VSR for the whole database.** The copy is made once, for the key-value store, and the graph's groups use the same
replica later. Two variants would be two proofs to maintain in one cluster. The copy names the SHA-256 of the files it
came from, so that a later correction of the example can be compared with it.

**UltraState has to work from another repository.** Today it does not: its crates are not published, and the scripts for
receipts, proofs and the conformance gate expect this repository's `examples`. UltraGraphDB needs the generator, the
checks and the proof gate at a fixed commit, as one tool.

Two points of UltraGraphDB's plans are affected:

- **`stage-8-vsr` writes the replica by hand.** A generated core would change that plan.
- **`stage-6-5-tile-store` extends `SimStorage`** with lost and misdirected writes, bad sectors and refused punches.
  Longshore's disk has them. Decided: they come from the shared disk, and `SimStorage` is no longer extended.

## Steps

| Step | Result | New lines, with tests | Done when |
|---|---|---:|---|
| **[0. Trial](../changes/archive/2026-12-17-try-node-on-simulated-disk/proposal.md), done** | the third crate of single-decree Paxos, written by hand as the generator's template, on Longshore's simulator as it is; rules 1 to 5 checked on one machine | 4,000, planned as 1,500–2,000 | [it is](2026-12-17-one-node-on-a-simulated-disk.md): the number of states is known, and each deliberate bug is found |
| **1. Move, done** | `ultrastate_sim` with chooser and disk; Longshore on its adapter | 7,800, planned as 3,800, and 4,600 moved: 1,600 in the crate beside what moved, 5,500 of its tests, 700 in Longshore | same hashes, same counts, same bugs found |
| **2. Machines** | several machines, links, clocks, silent partitions, lost disks | 6,000–10,000 | the gaps above each have a test |
| **3. Stage** | `gen` writes the third crate; both checks with their receipt, for all four protocols | 8,000–12,000 | an error planted in each rule is refused |
| **4. `Disk`** | the module, its comparison with the simulator, the proof of `Files` | 3,000–6,000 | the proof passes the gate |
| **5. Tool** | generator, checks and proof gate usable from another repository | not estimated | a copy of the VSR example passes every check there |
| **6. Store** | in UltraGraphDB: its own VSR with request, reply, clients, checkpoints and rolling updates, with proof; the key-value store | not estimated | the simulated group passes, and five processes survive the loss of two |
| **7. Large objects** | the specification of object and reference, then the code | not estimated | no crash leaves a reference without an object |
| **8. The graph's groups** | partitions, sequencer and metadata on the same replica | not estimated | UltraGraphDB's own tests |

Steps 0 and 1 each took about twice the lines estimated, most of them tests; the estimates of steps 2 to 4 are
doubled.

The rest of Longshore runs beside these steps, in the order of its table.

The specification of the cache's owners, first in Longshore's table, needs none of these and can start at any time. Its
program is then the first real use of the third crate.

**The greatest risk is the number of states.** For the Synod it is small enough. Open are steps that store and send at
once, and a log with several writes under way. Each further protocol therefore begins by counting its pairs of node and
event that store. If there are too many states, the sizes of stored records, the number of unsynced writes and the
budget of faults are what can be cut, and the receipt says so.

**The second risk is a wrong model.** A simulator that is kinder than a real drive gives false comfort. Every fault
should name the real failure it stands for, as Longshore's already do, and a test with real power cuts remains to be
planned.
