# Production VSR: how a replica recovers

A design note for the production version of Viewstamped Replication, to follow the example in
[`examples/vsr`](../../examples/vsr). Nothing here is specified, checked or measured yet, except where a source is
named. Section numbers (§) refer to [*Viewstamped Replication Revisited*](../../examples/vsr/paper); V8 and V17 are
decisions in UltraGraphDB's `openspec/changes/stage-8-vsr/design.md`.

UltraGraphDB is the first user in mind, and its designs already decide much of this: *UltraGraphDB Distribution
Protocol*, *UltraGraphDB Distribution Architecture* and the change `stage-8-vsr`. Where this note and those designs
differ, they hold. The points where this note asks them to change are in [one
list](#what-ultragraphdbs-designs-would-have-to-change). Replication is its stage 8, designed and not built.

## Decided on 2026-12-17

- **No service takes the log.** An earlier version of this note streamed snapshots and the committed log to a service
  outside the group. That is dropped as too brittle. [What it would have covered](#loss-of-all-replicas) is named below.
- **The superblock holds the view-number,** on each replica's own disk, as in TigerBeetle.
- **TigerBeetle is the reference** for the log, the checkpoints, the superblock and the order of storing and sending.
  The exception is damaged blocks, which are the file system's task. [What follows from
  it](#what-follows-from-tigerbeetle).
- **Rolling updates belong in the specification,** not only in the tests, and **use epochs:** the version is a part of
  the group's configuration, so an update is a change of the group. This closes [several blind
  spots](#rolling-updates-in-the-specification) at once.
- **One group per node.** A node is a replica of one group only, so its process runs one version at a time. [What this
  means for UltraGraphDB](#one-group-per-node-many-partitions) is a proposal.
- **A rolling update never changes the protocol.** A new protocol would mean a new cluster.
- **The config service is the cluster's genesis service.** It runs before anything else, and no cluster starts without
  it. It holds the settings, which its CLI updates, and is meant to track the cluster's members and its rolling updates
  as well. It is not fully developed and may get another name.

## Why something must outlive a crash

A replica that forgets its view-number can confirm an operation in a view it had already left. The group can then lose a
committed operation: [the example's notes](../../examples/vsr/paper/README.md#why-the-view-number-survives-a-crash) give
the behaviour. So three values must survive, and all of them change rarely:

| Value | Changes | Kept in |
|---|---|---|
| The view-number, and the last view in which the replica was normal | at a view change | the superblock |
| The epoch, with the group's members and version | at a change of the group, or an update | the superblock |
| The start number, from which the nonce is made | at each start of the process | the config service, with a copy in the superblock |

Each epoch starts in view 0, so a view-number says something only together with its epoch. Where this note compares two
views, it compares these pairs, the epoch first.

## The superblock

**Written on every view change and for every new epoch, before any message that names them.** It is the main copy, not a
fallback for times when the service is down. All orders of two view changes and a restart, with the service up or down
at each step and the disk kept or lost, give:

| Where the view is written | Can a replica read an older view than it announced? | Can the view change while the service is down? |
|---|---|---|
| The service; the disk only when the service is down | yes, even with its disk intact | yes |
| The disk always; the service when it answers | only if the disk is lost | yes |
| Always both | no | no |

The second row is the design. In the first, a replica writes view 5 to the service and restarts while the service is
down: its disk still says view 4.

**It exists.** `ultragraphdb_transactions_wal` keeps a record area for each log (`Logs::set_record`): two copies, the
older one overwritten, complete once a sync has covered it. `stage-8-vsr` already writes the view there. The
`Superblock` of the older `ultragraphdb_transactions_log` is written at checkpoints only and does not serve.

**One place enforces the order.** TigerBeetle's function that sends to another replica drops a message whose view is not
durable yet. The network may lose messages anyway, so dropping one is safe. UltraGraphDB plans the same by type
(`Durable<View>`).

## The config service

Nodes fetch their settings from it at start, so a start already depends on it, on purpose. Everything below uses it only
at a start, or without waiting for it. **A running cluster does not need it, not even to change its leader.** While it is
down, no node starts, no member joins and an update pauses.

**What it does for recovery:**

- **It numbers the starts.** Each process asks once and receives the next number for its instance, durable before the
  answer. A number may be skipped, never given twice. The nonce is this number together with a counter in memory, so it
  needs no write to the disk and stays fresh even if the disk was lost.
- **It knows whether a group is new.** A replica with an empty disk must be told why it is empty. If its group is being
  created, it starts empty and normal. Otherwise it has lost its disk. V8 leaves this to "its caller"; the genesis service
  is the one place that can know.
- **It keeps a copy of each view-number,** reported and never waited for. If the copy is ahead of the superblock, the
  disk is an old one, restored from a backup for example, and is treated as lost. The copy may lag, so it can prove that a
  disk is old, not that it is current.

**What its code offers** (read on 2026-12-17, `ultragraphdb_common_config` and `ultragraphdb_config`):

- A write is answered only once it is durable, one task runs one command at a time, and a lock keeps a second process
  off the data directory. "Add one and return it" is therefore safe.
- Missing are records for start numbers, groups and views, separate from the settings revisions; a request for a start;
  and a key that lets a node make it, since nodes hold only the read key.

**What must never happen:** the service loses its volume, starts from its declared files and calls a replica new that is
not. It must refuse a replica or group it does not know, until an administrator creates the group. `restore` copies only
the latest settings today, so it would have to carry these records too. As a second guard, a replica refuses to start when
the number it receives is not above the one in its superblock.

**Its own replication.** It runs as one replica today. Once it is a group itself, it keeps its own view in its own
superblock, since it cannot ask itself.

## Who decides the members

- **The group's log decides.** A change of members is an entry that the group commits (§7, V17), and so is a change of
  the version.
- **The service proposes and records.** It may ask a group to change, and it notes the outcome. It must never count for
  a quorum, or tell a replica who its peers are against what the log says: with two sources, two majorities are possible
  that share no replica.

**A rolling update** is a sequence the service keeps: which nodes have the new program, which one is restarting, which
come next. The next node restarts only once the previous one is a full member of its group again. After the last node of
a group, the service asks the group to [switch](#rolling-updates-in-the-specification). It orders the steps and decides
nothing about safety, so losing it in the middle only pauses the update.

## Rolling updates in the specification

An update restarts every replica, one after the other, while two versions are in use. No example covers this, and a test
finds only the orders that it happens to try.

**The version is a part of the group's configuration.** The epoch (§7) numbers a group's configurations: who its members
are, and now also which version they run. A rolling update is then a change of the group that keeps its members. One
mechanism serves both, with one specification and one proof.

1. **Distribute.** Node by node, the new program replaces the old one. It contains both versions and continues with the
   group's present one. The group serves its clients.
2. **Switch.** Once every member has reported that it can run the new version, the primary writes the change into the
   log. It is the last entry of its epoch, and the primary accepts no more requests. Waiting for every member is not
   needed for safety: a member that cannot run the new version would drop out of the group.
3. **Hand over.** Once the change is committed, each replica completes its log up to that entry, executes it with the
   old version and stores the result as a checkpoint. Then it writes the new epoch, with its configuration and view 0,
   into the superblock. Only after that does it take part in the new epoch, with the new version.
4. **Continue.** The group accepts requests again once a majority has reached the new epoch, its primary among them.

So the replicas switch at the same position in the log, each in its own time. One that was away learns of the new epoch
from the first answer it receives. It fetches the rest of the old log, or it starts the new version and fetches a
checkpoint of the new epoch. A checkpoint is sent only as the version of its epoch wrote it, and never converted for an
older one.

**Two versions never work in the same epoch.** Every message names its epoch. A replica refuses a message of an earlier
one and answers with the new one. The versions meet only in the handover: in the notice of a new epoch, and in the
transfer of log and checkpoint. The format of that notice never changes, and neither does the place of the epoch in a
message and in the superblock. The new version reads the log and the checkpoints of the one before it.

**TigerBeetle's update follows the same pattern without epochs.** Its switch happens at the first checkpoint whose last
32 entries are all update entries, since a restart executes those entries again. Meanwhile, replicas of both versions
exchange ordinary messages. Jepsen found two crashes that come from this contact:

- **A message type that the newer replica no longer knew** (#2763). Epochs rule this out.
- **A checkpoint that a newer replica sent to an older one in the old format,** with a part left empty (#2745). Epochs
  do not rule this out by themselves, since it belongs to the handover. The rule above on checkpoints does.

| Blind spot | In the specification |
|---|---|
| **Many restarts in a row.** The flaw in the published recovery needs two crashes of different replicas, and an update makes them on purpose | no limit on crashes in the proof; in the model, each replica restarts at least once |
| **One entry, two results,** because two versions executed it | an entry belongs to one epoch, and the epoch names the version |
| **A replica that was behind** receives a checkpoint from after the switch | the checkpoint names its epoch; the replica takes over both or neither |
| **A crash during the switch** | the superblock holds the old epoch or the new one, each with its version |
| **Two primaries:** the old epoch can still change its view while the new one serves | the old one accepts no request, since its last entry is the change; the new one starts in view 0 (§8.3) |
| **A second update** begins before the first is complete | a change names the epoch in which it was requested, and is refused in any other |
| **A client repeats a request** across the switch | the table of clients is a part of the state that is handed over |
| **Back to the old program** | possible until the change is committed. Afterwards, a program that cannot run the group's version refuses to start |

**Claims:**

1. Two replicas in the same epoch have the same configuration, and started it from the same log.
2. A replica executes each entry with the version of the entry's epoch.
3. An operation committed in one epoch keeps its op-number in all later ones.
4. Everything the example claims, across any number of epochs.

**Deliberate bugs:** a replica uses the new version as soon as it has the program; the primary accepts a request after
the change; a replica takes part in the new epoch before its log is complete, or before its superblock names the epoch;
it accepts a message of an earlier epoch; the new epoch continues in the view of the old one; a checkpoint is taken over
without its epoch, or by the old version.

**The proof.** Inside an epoch, the protocol is the example's, so the example's proof shows the way. The handover is
new, and the paper argues for it only in words (§8.3). It argued for its recovery in the same way, and the recovery had
a flaw.

**What remains:**

- **An error in the new version** meets every replica at the same entry, and there is no way back. So, before the
  switch, the new version executes the real log on a copy of one replica's disk.
- **The pause.** The group accepts no request during the handover. TigerBeetle's documentation gives about 5 seconds for
  its own.
- **Two programs that really differ.** The simulator runs groups built from two versions of the source, with their
  formats on disk and on the wire.

**A rolling update never changes the protocol.** That is rare, and VSR should settle. If it is ever needed, a second
cluster replaces the first: the old one becomes read-only through an entry in its log, the new one copies the data, and
the clients switch. Nothing is planned or specified for it.

## Recovery of one replica

1. Fetch the settings and the start number. Read the superblock.
2. **No superblock:** if the service says the group is new, start empty. If not, the disk was lost: see below. An old
   disk, whose view is behind the service's copy, counts as lost too.
3. **The replica acknowledged nothing beyond its disk** (UltraGraphDB's guarded mode, or a clean shutdown): rejoin from
   the disk in the view the superblock holds, as a replica that was out of touch.
4. **It may have acknowledged entries from memory:** load the local checkpoint and log, up to op-number `c`, and send
   `Recovery` with the nonce and `c`.
5. Wait for `f + 1` responses with that nonce, **from the replica's own view or a later one**, among them that of the
   primary of the latest view. The primary sends its log after `c`, not the whole log.
6. Append that part and rejoin. Until then, neither vote nor serve current data.

Step 5 cannot be skipped. A replica that rejoined from its disk alone could miss an operation it had acknowledged.

**When a recovery cannot finish.** A replica that stored view `v` and crashed before its messages arrived waits for a view
that nobody else has entered. It should repeat its `StartViewChange` for `v`, so that the others follow. The example's
model covers this: there, the message sent before the crash can still arrive at any time. V8 lets a recovering replica
send no vote, so it needs a decision there.

## A replica that lost its disk

It joins as a new member, through a change of the group (V17), and not under its old number.

Its predecessor's promise is lost with the disk, and no one can say for certain what it was. A message that the
predecessor sent before it failed may still arrive and be counted. In a new epoch, the group refuses every message of the
old one, so neither matters. It also settles the case of two processes: if the old process still runs, its epoch is over.

With three replicas, the two that remain are the majority that commits the change. The new member catches up as a learner
first, so the group stands still only briefly.

## Restart of one node for maintenance

The node announces the restart, flushes its log and marks the shutdown as clean. When it returns, it rejoins from its
disk and fetches what it missed from the other replicas: the log from its position on if they still have it, otherwise
the extents that changed.

So the others keep their log back to the oldest of three points:

1. **Their own synced checkpoint.** This is the rule for safety.
2. **A fixed amount** (`retain`).
3. **The position of a node that announced its restart,** until it is back.

A limit in bytes caps points 2 and 3, which decide only speed: 15 minutes at 100 MB/s are 90 GB. In a group of three, the
two that remain must both be up for anything to commit, and wait for their disks on every commit (guarded mode).

## How fast a rebuild can be

The size of the data decides, and the load that the copy puts on the replicas that still work. UltraGraphDB's design
publishes checkpoints to an object store, and a rebuild that reads them from there would spare the other replicas.
Whether it will is open in that design. The log after the checkpoint comes from the group.

[Longshore](https://github.com/carverauto/longshore)'s measurements, with the time each speed gives for 1 TB (computed):

| Step                                                   | Speed     | 1 TB    |
|--------------------------------------------------------|----------:|--------:|
| S3 download, HTTPS, 1 thread, Graviton4                | 2.7 GB/s  | 6.2 min |
| S3 download, HTTPS, 1 thread, AMD Zen 5                | 5.3 GB/s  | 3.1 min |
| S3 download, HTTPS, 8 threads, Graviton4               | 18.0 GB/s | 56 s    |
| Write to one PCIe 5.0 x4 SSD, direct I/O, `fdatasync`  | 13.1 GB/s | 76 s    |

Sources in Longshore's `bench/results/`: `m22-client-and-soak.md` (instances with 300 and 200 Gbit/s cards, in the
bucket's region) and `m26-file-throughput.md` (Samsung PM9E1). Download and disk write together were not measured, nor was
a write of 1 TB: the disk test used a file of 32 GiB. UltraGraphDB has no figures of its own yet.

## The database's own log

UltraGraphDB has one log: VSR's journal is the write-ahead log, and an entry is the same bytes on the wire, in memory and
on disk. That requires:

- **Its end may hold uncommitted entries,** which a view change can replace. The store executes an entry only once it is
  committed, and a replica cuts its log back to where the chain of parent checksums leaves the primary's.
- **The store records the op-number its files cover, in the same atomic write.** Otherwise a restart can execute an
  entry twice or skip it (§5.1).
- **Execution must be deterministic,** since each replica executes the log by itself (§4.4).
- **The log is cut** only below the store's synced checkpoint.

Acknowledging from memory removes the wait for the disk, not the write. UltraGraphDB bounds how far the disk may fall
behind (`W`), and at `W` = 0 the wait is back.

**Drives.** A drive of its own for the log keeps its syncs apart from the store's reads and writes. With one group per
node, a node writes one log.

## One group per node, many partitions

UltraGraphDB's design ties two things together that can be separate. A **partition** owns a share of the data, and one
core executes its writes. A **group** agrees on a log. There, every partition is a group of its own. The reasons, from
*UltraGraphDB Shard-per-Core Write Path*:

| Choice | Reason | Shown? |
|---|---|---|
| One partition per core | one commit thread is the limit, and dividing its work gains a factor of about 2.7 at most | measured: 12 partitions reach 8.0 to 8.8 times the throughput of one |
| One group per partition | the models are ScyllaDB's shards and TigerBeetle's one core per replica. A log shared by the partitions is not discussed | not compared |
| Three replicas on each core, one of them the primary | a core with only a backup would idle half of the time | estimated: 1.6 times the throughput. A backup's cost is assumed |
| The system group on three storage nodes | compute keeps no state, and no outside service is needed | a decision on structure |

So the measurements speak for many partitions on a node, and not for many groups.

**Proposal: keep the partitions, and let three nodes form one group with one log.** Each partition decides its rounds as
today. One core collects the rounds of all partitions in one entry, and each replica hands them to its partitions, which
apply them in parallel. The system group's state becomes one more part of what the group replicates.

| Gain | Cost |
|---|---|
| A lost node causes at most one change of view. Today it is one for each partition it led: 10 with 12 cores, 112 with 128 | all partitions pause during it, not a third of them |
| One view, one epoch, one version and one superblock on each node | the primary's node does all the work of deciding: 0.38 in place of 0.60 million relations a second with 12 cores, by the design's own estimate |
| A commit that touches several partitions is one entry. Today a first reference waits 15 to 24 ms for the other partition, and 257 to 477 ms in large commits | one log carries everything: 270 MB/s with 12 cores, but 3 GB/s with 128, and twice that to the backups (712 bytes for each relation, as measured) |
| With three nodes, a position in the log can take the place of the sequencer's epochs | one rule for acknowledging. The system group needs the disk, so every commit waits for it (`W` = 0, the default) |
| The proof of one group covers a whole cluster of three nodes | a cluster grows by three nodes at a time. Between groups, everything stays as designed |

**To measure before stage 8:** one log for all partitions against one for each, with `wal_bench`, on 12 cores and on a
large machine. The log sits behind `OrderedLog`, and replication is not built, so the change is still cheap.

## What follows from TigerBeetle

Read in its source at commit `d5d023ae` of 2026-12-16; nothing was run.

| Question | TigerBeetle | Source |
|---|---|---|
| When does a replica acknowledge an entry? | once the entry is in its log on disk | `docs/internals/vsr.md`, *Protocol: Normal* |
| What is batched? | about 8,000 transfers in one entry of at most 1 MiB, so one write serves all of them | `docs/ARCHITECTURE.md` |
| When is a checkpoint taken? | every 960 entries. The log is a ring of 1,024, and the rest is the margin that keeps an entry until a quorum has the next checkpoint | `src/constants.zig`, `vsr_checkpoint_ops` |
| How does it avoid a stall? | changed blocks go to free places as the work proceeds. The checkpoint then replaces the superblock, which points to them | `docs/internals/data_file.md` |
| What if a write or a sync fails? | the process ends, and a new start reads the disk | `src/storage.zig` |
| When does a new version take over? | at a checkpoint, after an update entry in the log. The superblock holds the version | `src/vsr/replica.zig`, `release_for_next_checkpoint` |

**Only a promise has to wait for the disk.** The primary sends a new entry on while it still writes the entry itself. Our
[rule 4](../../docs/PROOF_TRANSFER.md#what-the-calling-program-must-do) holds back every message, which costs one write
of waiting for each entry. Sending early is safe under two conditions, and the specification has to state both:

1. **The primary counts itself only once its own write is done.** The example counts it at once, since its log is not on
   a disk.
2. **A primary that starts again changes the view.** If it went on in its old view, it could have lost an entry that it
   had sent, and give the same op-number to another request. TigerBeetle moves to the next view when it opens its file.

An acknowledgement and every message that names a new view always wait.

**Damaged blocks.** TigerBeetle expects them, and replicas repair each other. Here, a replica that cannot read its log
leaves the group and is replaced. This is as safe, as long as the file system reports the damage. The price is that the
replica is missing until then. The gain is a smaller protocol and a smaller proof.

### What Jepsen found

[Jepsen's report](https://jepsen.io/analyses/tigerbeetle-0.16.11) of 2025-06-06 found no error in the protocol and calls
the architecture sound. Its findings lie elsewhere:

| Finding | What follows here |
|---|---|
| A replica whose disk was lost was formatted anew and rejoined: five acknowledged transfers were gone in one run. A command for this case exists since | [a replica that lost its disk](#a-replica-that-lost-its-disk) joins as a new member |
| Three kinds of crash during updates | [rolling updates](#rolling-updates-in-the-specification) are part of the specification, and the simulator runs groups with two versions |
| With one replica down, a request took 10 seconds and more | the simulated group also measures how long a request takes while one replica is missing |
| Queries left out results, on healthy clusters too | the store is compared with a simple model, since no proof of the protocol covers it |
| A client repeats its request forever | the client has a deadline and then reports that there was no response. This needs no specification |

## Loss of all replicas

The group stops for good. An operator can start a new one from what is left:

- **The disks survived:** from the longest flushed log. At most `W` is lost, the entries acknowledged but not yet flushed
  (V11).
- **The disks are gone too:** from the latest published checkpoint. Everything committed after it is lost. **This is the
  case that the dropped log service would have covered.** Placing the replicas where they do not fail together has to
  prevent it.

The new group starts in a view above every one written; the service's copies help to find it. It may start only once the
old group is certain to be gone. This is an operator's act, not a case of recovery.

## What UltraGraphDB's designs would have to change

Each point is a proposal, open until decided there.

- **V8, a replica that restarts after fast mode:** count only responses from its own stored view or a later one. The text
  asks for "the latest view" and the nonce, and does not say this.
- **V8 and the protocol's *Membership*, a replacement with an empty disk:** it starts `recovering` under the old index,
  and its predecessor's view is nowhere. Let it join through V17 instead.
- **The planned model `recovery`:** it allows one crash. The flaw needs two, one after the other, as in a rolling update.
- **V8, a recovering replica that nobody follows:** let it repeat its `StartViewChange` for its stored view.
- **V8, the nonce:** the start number and a counter in memory replace the part drawn when the log is made and the counter
  in the record.
- **The architecture's *Membership is the system group's*:** the config service is now meant to track members as well. One
  of the two must be the source, and the other a reader.
- **The change `stage-8-vsr`, the protocol and the write path:** every partition is a group of its own, and a core hosts
  three replicas. Let the partitions of a node [share one group](#one-group-per-node-many-partitions).
- **V17 and the architecture's *Rolling upgrades*:** the switch to a new version is a committed operation there already.
  Let it be a change of the configuration, which then names the version, so that the version belongs to the epoch. The
  finalize step for the whole cluster stays, and comes after the last group has switched.
- **The config service's specification:** the records and the request above, the key, the refusal of unknown replicas,
  and a `restore` that carries them.

## What the specification here needs

- A log that starts at an op-number above 1, and the store's state apart from the log: an entry is executed once, and only
  when committed.
- A crash that keeps the log on the disk up to some point, and `Recovery` with `c`.
- Epochs (§7): a change of the group's members, and of its version in a [rolling
  update](#rolling-updates-in-the-specification).
- The example's claims, over several crashes and view changes. Those are past what the example's models explore and
  normal in production, so the claims need a proof as well as a model.
- The two conditions for [sending an entry early](#what-follows-from-tigerbeetle).
- A deliberate bug for each rule: sending before the view is written; a primary that counts its own entry before it is
  written, or that goes on in its old view after a restart; writing the view to the service and to the disk
  only when the service is down; counting a response from before the own view; replacing a lost disk under the old number;
  two processes as one replica; executing an uncommitted operation; storing the op-number apart from the changes.

## Open questions

- Two processes must never run on one disk. The config service locks its data directory; a search of the storage crates
  found no such lock. Does the store below them hold one?
- A disk restored from a backup may go unnoticed, since the service's copy of the view can lag. Is a rule against
  restoring volumes enough?
- How long does a node that announced its restart hold back the others' log before it is given up?
