# Production VSR: background streaming and faster recovery

A design note for the production version of Viewstamped Replication, to follow the example in
[`examples/vsr`](../../examples/vsr). Nothing here is specified, checked or measured yet. Section numbers refer to
[*Viewstamped Replication Revisited*](../../examples/vsr/paper).

UltraGraphDB is the first user in mind, and its designs already decide much of this: *UltraGraphDB Distribution
Protocol* and *UltraGraphDB Distribution Architecture*, in that repository's `openspec/designs/`, and its change
`stage-8-vsr`. Where this note and those designs differ, they hold. **What this note adds to them is the stream of the
committed log to a service outside the group.**

As of 2026-12-16, UltraGraphDB does not run on Longshore yet. Moving its log there is stage 6.4 of its roadmap, still
open, and replication is stage 8, designed but not built. The stream needs both.

## The goal

A database replica that lost its state rebuilds in the time it takes to load a snapshot and a short log, without
copying the whole database from a working replica.

Two things make a rebuild slow: the size of the data, and the load the copy puts on the replicas that still work.
With three replicas, the group also tolerates no further failure until the rebuild ends. At 100 MB/s, 1 TB takes
about 2.8 hours; at 1 GB/s, about 17 minutes.

## The idea

Each replica streams to a storage service outside the group, in the background:

- **snapshots** of the database, each with the op-number it covers;
- **the committed log** after the snapshot, up to the replica's own commit-number.

No acknowledgement waits for the stream, so normal operation keeps VSR's speed. The service may lag behind, or be down:
the group carries on, and only a rebuild gets slower.

Streaming the log alone is not enough. Replaying the whole history of a database can take longer than copying it, so the
snapshots carry most of the gain, and they let the log be cut. This is §5.1's efficient recovery, with the service in
place of the replica's own disk or a peer.

**Only committed entries go into the stream.** A view change can replace an uncommitted entry, never a committed one
(`CommittedKept`, `CommittedSurvives` in the example). So every copy is a prefix of the same log, and a replica can
start from another replica's copy.

## What it gains, and what it does not

- **The working replicas are spared.** They send the end of the log, not the database.
- **Catching up is short.** Only the log after the snapshot is replayed.
- **The data still has to move.** A replica that lost its volume loads the whole snapshot, so the rebuild is faster only
  if the service delivers it faster than a working replica would, for example by parallel reads.
- **Two ways to avoid the full load:** a local volume that survived, where only changed pages are fetched (§5.1 finds
  them with a Merkle tree); or a replica that rejoins once it holds the log, and loads pages as they are needed. The
  second separates being a safe member of the group from being able to serve reads, and needs its own design. At the
  speeds below, it may pay off only for very large databases.

## The transport: Longshore

[Longshore](https://github.com/carverauto/longshore) moves data between object storage, network and disk on Linux
`io_uring`, with direct I/O for files. Its measurements, with the time each speed gives for 1 TB (computed):

| Step                                                   | Speed     | 1 TB    |
|--------------------------------------------------------|----------:|--------:|
| S3 download, HTTPS, 1 thread, Graviton4                | 2.7 GB/s  | 6.2 min |
| S3 download, HTTPS, 1 thread, AMD Zen 5                | 5.3 GB/s  | 3.1 min |
| S3 download, HTTPS, 8 threads, Graviton4               | 18.0 GB/s | 56 s    |
| S3 download, plain HTTP, 8 threads, Graviton4          | 26.7 GB/s | 37 s    |
| Write to one PCIe 5.0 x4 SSD, direct I/O, `fdatasync`  | 13.1 GB/s | 76 s    |

Sources in Longshore's `bench/results/`: `m22-client-and-soak.md` (instances with 300 and 200 Gbit/s cards, in the
bucket's region) and `m26-file-throughput.md` (Samsung PM9E1).

- **With enough download threads, one SSD is the limit,** at about 1.3 minutes for 1 TB, even over HTTPS.
- **Not measured:** download and disk write together, and a write of 1 TB. The disk test used a file of 32 GiB, and many
  SSDs slow down during long writes.
- **These are Longshore's figures, not UltraGraphDB's,** which has none on Longshore's I/O yet.
- **The limit may move to the database:** replaying the log, verifying checksums, opening the files.

## The database's own WAL

A database also has a write-ahead log. If it were separate from VSR's log, every operation would be written twice, and a
restart would have to reconcile the two. UltraGraphDB has one log: VSR's journal is the WAL, and an entry is the same
bytes on the wire, in memory and on disk. A backup writes what it received, as it received it.

**What one log requires:**

- **Its end may hold uncommitted entries,** which a view change can replace. The store executes an entry only once it is
  committed, and a replica cuts its log back to where the chain of parent checksums leaves the primary's.
- **The store records the op-number its files cover, in the same atomic write.** Otherwise a restart can execute an
  entry twice or skip it (§5.1).
- **The WAL alone does not let a replica rejoin** if it acknowledged entries from memory: its end may be lost.
  UltraGraphDB's mode marker tells the two cases apart.
- **Execution must be deterministic,** since each replica executes the log by itself (§4.4).
- **The log is cut** only below the store's synced checkpoint.

**The journal still writes every entry to the SSD.** Acknowledging from memory removes the wait for the disk, not the
write. UltraGraphDB bounds how far the disk may fall behind (`W`), and at `W` = 0 the wait is back.

## Forwarding the log to the service

A replica holds each entry in memory, in the format the service stores, so forwarding it is one more send of the same
buffer: no encoding, no disk read, little CPU. What remains:

- **Network bandwidth:** one more copy of the log leaves the node. A backup should send it, since the primary already
  sends every entry to each backup. If that backup fails, another takes over; sending an entry twice does no harm.
- **Only committed entries,** so the send starts at the commit, not on receipt.
- **The buffer stays in use until the service has confirmed it.** When the service falls behind, the replica gives the
  buffer up and later reads the entry from its WAL. The protocol never waits for the service.
- **An object store takes batches, not single entries.** The batch interval is then part of what a loss of all replicas
  can cost. A service that appends entries as they arrive keeps that loss smaller.

What it adds to UltraGraphDB's object binding: there, the checkpoints are published to the object store, and the log
after the last one exists only in the group. With the stream, that part survives the loss of all replicas as well, up to
the stream's lag.

## How much log the service keeps

Only the log that no published checkpoint covers is needed. Without a bound, the service becomes a second database.

- **Checkpoints set the bound, not time.** The service may delete an entry once a checkpoint covering it is published.
  Keeping the log back to the oldest retained checkpoint lets a damaged newer one be replaced by replay.
- **A time limit alone is unsafe.** If no checkpoint is published within it, it deletes entries that exist in no
  checkpoint, and the rebuild has a gap.
- **The size is then small and known.** UltraGraphDB plans a checkpoint for every 256 MiB of log in each partition
  (`checkpoint_bytes`) and retains 8 published ones (`object_checkpoints`): about 256 MiB to replay, plus what is
  written while a checkpoint is published, and about 2 GiB kept.

| Log written by a partition | Log since the last checkpoint, at most | 8 checkpoints | 24 hours of log |
|----------------------------|---------------------------------------:|--------------:|----------------:|
| 1 MB/s                     | 4.5 min                               | 36 min        | 86 GB           |
| 10 MB/s                    | 27 s                                  | 3.6 min       | 0.86 TB         |
| 100 MB/s                   | 2.7 s                                 | 21 s          | 8.6 TB          |

(Computed, without the time to publish.) A partition that writes less than about 3 KB/s takes longer than 24 hours to
fill 256 MiB: there, a limit of 24 hours would delete log that no checkpoint covers.

**The window must also cover a planned restart.** An update takes minutes; 8 checkpoints cover 21 s at 100 MB/s.
More checkpoints are not needed for that, only more log: a node that kept its data replays from its own position. So the
service keeps the log back to the oldest of three points:

1. **The oldest retained checkpoint.** This is the rule for safety, and nothing below may shorten it.
2. **A target time `T`,** set to the longest normal restart. The log kept then follows the write rate by itself.
3. **The position of a node that announced its restart,** until it is back. This covers an update that takes longer than
   `T`, and lets `T` stay short.

A limit in bytes caps points 2 and 3. A node whose position falls past the cap loads a checkpoint instead: slower, but
as safe. Points 2 and 3 decide only speed, so the service may measure the time and the rate by its own clock.

| Log written by a partition | 8 checkpoints | Log kept with `T` = 15 min |
|----------------------------|--------------:|---------------------------:|
| 1 MB/s                     | 2.1 GB        | 2.1 GB                     |
| 10 MB/s                    | 2.1 GB        | 9 GB                       |
| 100 MB/s                   | 2.1 GB        | 90 GB                      |

A longer window does not always pay: past some length, fetching the changed extents takes less time than replaying the
log. That length has to be measured, and sets the cap. Log kept longer also holds deleted data longer, which a legal
purge must count in.

If publishing stalls, the kept log grows. That needs an alarm, and a limit at which the stream stops and the loss of
cover is reported, rather than entries being dropped silently.

Going back to an earlier point in time, after a faulty delete for example, is another feature. It needs a longer log and
older checkpoints, and a window in days makes sense there.

## Drives

- **A drive of its own for the WAL** keeps its syncs apart from the store's reads and writes.
- **That drive then bounds the writes:** 13.1 GB/s is about 105 Gbit/s, less than one 200 Gbit/s card delivers. A
  set of logs is one file on one drive, so more bandwidth means more sets on more drives.
- **RAID 5 or 6 for the store** turns writes smaller than a stripe into a read, a parity computation and a write.
  Extents written whole, out of place and aligned to the stripe avoid that. The group already covers a lost drive, so
  parity buys a shorter repair, not safety. Compare it with plain striping by measurement.

## What is written before a message is sent

Two small values, and only when they change:

- **the view-number**, when the replica enters a later view;
- **the nonce**, at each recovery. A counter the service increments atomically gives a fresh one.

Both may live in the service, so a replica needs no disk of its own. A view change or a recovery then depends on the
service being up. A small local volume avoids that dependence, but must outlive the replica.

## Recovery of one replica

1. Read the view-number and take a new nonce.
2. If the local volume survived, let the database recover from its WAL. If not, load the latest snapshot. Then load and
   execute the committed log that follows, up to op-number `c`.
3. Send `Recovery` with the nonce and `c`.
4. Wait for `f + 1` responses with that nonce, from the replica's own view or a later one, and for that of the primary
   of the latest view among them. The primary sends its log after `c`, not the whole log.
5. Append that part and rejoin.

The copy makes step 4 small; it does not replace it. A replica that rejoined from the copy alone could miss an operation
it had acknowledged before the crash.

If the primary has already cut its log past `c`, the replica loads a newer snapshot and tries again. The primary should
keep enough of its log to make that rare.

## Restart of one node for maintenance

Before it stops, the node announces the restart, flushes its log and marks the shutdown as clean. The service holds the
log from the node's position on. When the node returns:

1. **It opens its own data,** and knows the op-number it covers.
2. **It loads what it missed from the service:**
   - the log from its position on, if the service still has it;
   - otherwise the latest checkpoint and the log after it. Only extents that changed are fetched, since unchanged ones
     are identical on every replica;
   - the whole checkpoint and the log after it, if its disk was lost.
3. **It gets the last entries from the other replicas** and is a full member again. After a clean shutdown it rejoins as
   a replica that was out of touch; otherwise by the recovery above.

Until step 3 is done, it neither votes nor serves current data: the service lags, and does not know the view.

Only one node restarts at a time, and the next one only once the previous is a full member again. In a group of three,
the two that remain must both be up for anything to commit, and wait for their disks on every commit (guarded mode).

## Loss of all replicas

The example's group stops for good. With the stream, a new group can start from the longest copy, since all are prefixes
of one log.

- Operations committed but not yet streamed are lost, although clients saw them succeed. The lag of the stream bounds
  that loss, so it must be measured and reported.
- The new group starts in a view above every one written.
- It may start only once the old group is certain to be gone.

This is a procedure of its own, started by an operator, not a case of recovery.

## Hazards

- **Two processes as one replica.** A node that seems dead may still run. Suppose the primary answers the new process,
  then appends an operation, and the old process acknowledges it. The operation commits, held by the primary and the old
  process alone. If both then fail, the remaining two replicas start a view without it. Either the old process is
  certain to have stopped, or acknowledgements carry the nonce and the primary refuses those of an earlier one. The
  second needs a check of its own.
- **One service for all replicas** is a shared point of failure for rebuilds and, if it holds the view-numbers, for view
  changes.
- **A damaged copy.** Snapshots and log need checksums that recovery verifies.
- **Snapshots cost.** Taking one must not stall the replica; §5.1 uses copy-on-write.

## What the specification needs

- The state after a snapshot: a log that starts at an op-number above 1.
- The store's state apart from the log: an entry is executed once, and only when committed.
- The stream as a variable that holds a committed prefix and may lag by any amount.
- `Recovery` with `c`, and a response with the log after `c`.
- The example's claims, over recoveries from any lagging copy; and that every copy is a prefix of the committed log.
- A deliberate bug for each rule: streaming uncommitted entries, executing an uncommitted operation, storing the
  op-number apart from the changes, rejoining from the copy alone, sending before the view-number is written, and two
  processes as one replica.

Repeated crashes with several view changes are past what the example's models explore, and are normal in production. The
claims therefore need a proof as well as a model.

This belongs with the follow-up's other two parts, group change (§7) and rolling updates. A replica that joins is
rebuilt in the same way, so the snapshots serve all three.

## Open questions

- Which service takes the stream: one that appends entries, or an object store that takes batches?
- If the service also holds the view-number and the nonce, what does one conditional write to it cost?
- How is a snapshot of the database taken without stalling it, and how often?
- One copy for the group, or several? UltraGraphDB's replicas hold identical extents, so one upload serves all; several
  survive a damaged one.
- How much lag is acceptable when all replicas are lost?
- What to measure first: a restore of 1 TB from S3 to disk, over HTTPS, with checksums verified. Then the whole rebuild,
  replay included, against the size of the data.
