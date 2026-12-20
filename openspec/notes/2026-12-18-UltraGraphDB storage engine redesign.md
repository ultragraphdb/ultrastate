# UltraGraphDB storage engine design

Dec 18, 2026 · @Marvin Hansen

## Summary

UltraGraphDB stores relationships and documents in one database: each shard runs two storage engines behind one query
interface, one protocol and one replicated log. The graph engine holds nodes, edges and values up to 16 KB. The blob
engine holds documents and other content up to a default of 50 MB. Larger files go to an S3-compatible object store.

The design rests on eight choices:

1. **One shard, two engines.** A document and its graph node commit in the same log record.
2. **One blob engine, two hosts.** The same engine runs inside UltraGraphDB or as a standalone distributed store with
   its own API.
3. **Blob bytes stay out of the log.** Replicas store the bytes first; the log carries only hash, length and graph
   change.
4. **Two names per blob.** A sortable reference says which blob is meant; a content hash says what it contains.
5. **Content is immutable.** It can be cached on any node without invalidation.
6. **Three object types.** Regular, sealed and derived objects carry different guarantees.
7. **Auditing is opt-in and separate from administration.** It is disabled by default. Once enabled, a database
   administrator cannot stop, change or read it, and changes need two security administrators.
8. **Compliance hooks now, rules later.** Version 1 fixes the data model, the erasure path and auditing. EU-specific
   enforcement is added when a customer needs it.

The sharding key is the main open decision, and it must be settled before the file format is frozen.

## Goals and workload

The primary workload is assembling context for AI agents: a small graph traversal finds the right entities, then the
query reads the documents attached to them. Typical traversals are cheap, so content reads dominate the latency.

Two reference queries guide the design:

- **Research:** find and return the documents that person R in group 1 and person B in group 2 produced together in the
  last 30 days. Few results, found through relationships.
- **Correspondence:** return every email between one person and three others over three months. Thousands of small
  items, mostly uncached, and none may be missed.

**Goals**

- Resolve relationships and content in one consistent snapshot
- Read content on the node that holds the graph data, without an object-store lookup
- Keep the blob engine invisible to GQL, SPARQL and UQL users
- Keep the blob engine free of graph dependencies, so it can also run as a standalone distributed store
- Support point-in-time queries across both engines
- Run the same design in a single container and in a cluster

**Non-goals for version 1**

- Transactions across shards in the standalone store
- Serving multi-gigabyte files from local NVMe
- Deduplication across shards or tenants
- Deduplication of parts of files
- Counterfactual reasoning, which belongs to DeepCausality

## Architecture

There is one storage node type. Each node hosts shards, and each shard contains both engines, so a planner that resolves
a node can read its document on the same machine.

*Diagram: One shard commits graph and documents together (storage architecture · one shard, two engines)*

Both engines meet at the commit log, which gives them one commit point and one snapshot.

```text
/data/shard-0042/
  superblock.a, superblock.b   two checksummed copies, written alternately
  log/                         one commit log for both engines
  graph/                       graph engine files
  blob/
    index/                     index checkpoints
    segments/                  append-only content files
    sealed/                    segments for sealed objects
```

- **Superblock:** records the format version, the checkpoint position and the manifests of both engines. Recovery
  therefore restores a matching pair.
- **Folders, not partitions:** disk partitions fix the space split in advance and do not isolate performance on a shared
  SSD. Paths are configurable, so `blob/` can move to a second drive.
- **Internal boundary:** the shard host drives the blob engine through the interface described under Dual use. Colocated
  calls stay in-process, and separate storage nodes remain possible later without a format change.

### Typed queries

A query declares its language and whether it mutates data. Read-only queries run on a snapshot without locks, can skip
the sequencer, and can be served by any sufficiently current replica. They pin their snapshot epoch so garbage
collection cannot remove a blob they can still see.

## Dual use

The blob engine is a standalone component with two hosts. UltraGraphDB embeds it next to the graph engine, and a
separate server exposes it as a distributed key-value store with its own API.

*Diagram: Two hosts share one blob engine (dual use · one engine, two hosts)*

The host owns the replicated log, and the engine never starts its own. This keeps a single commit point in UltraGraphDB
and lets the standalone store run the same engine under its own log.

```rust
// Simplified: errors, streaming types and lifetimes omitted.
trait BlobEngine {
    fn stage(&mut self, content: ChunkStream) -> Staged;         // durable bytes, hash, length
    fn apply(&mut self, epoch: u64, commands: &[BlobCommand]);   // deterministic, from the host's log
    fn read(&self, epoch: u64, requests: &[RangeRequest]) -> ChunkStream;
    fn scan(&self, epoch: u64, keys: KeyRange) -> RefIter;
    fn pin(&mut self, epoch: u64) -> Pin;                        // protects a snapshot
    fn checkpoint(&mut self) -> Manifest;                        // goes into the host's superblock
}
```

| Concern         | In UltraGraphDB                     | Standalone                                     |
|-----------------|-------------------------------------|------------------------------------------------|
| Interface       | GQL, SPARQL, UQL                    | Put, get range, batch read, scan, delete, seal |
| Key             | Node and property, 12 bytes encoded | Byte string chosen by the client               |
| Sharding        | Follows the graph shard             | By key range                                   |
| Transactions    | Graph and blob changes together     | Within one shard                               |
| Access control  | From the graph                      | Own permissions per namespace                  |
| Retention rules | May depend on graph relations       | Fixed dates and holds                          |

Four rules keep the engine separable:

- **No graph types:** the engine sees keys as ordered bytes. The build fails if it depends on a graph crate.
- **No network or consensus code:** the engine is sans-IO, like the rest of the server.
- **One format:** segments have the same layout in both hosts.
- **Host decides, engine enforces:** the host evaluates permissions and graph-dependent retention rules, then passes the
  result as a command.

## Data placement

Placement follows the role of the data first and its size second. The schema can send content to the blob engine even
when it is small, because thousands of 10 KB email bodies would otherwise push topology out of the graph cache.

| Data                                      | Typical size | Location                          |
|-------------------------------------------|--------------|-----------------------------------|
| Entities, relations, metadata             | Under 16 KB  | Graph engine                      |
| Email bodies, extracted text, page images | 1 KB to 1 MB | Blob engine, packed into segments |
| PDFs, office documents                    | 1 to 50 MB   | Blob engine, read in chunks       |
| Video, satellite scenes, large archives   | Above 50 MB  | Object store                      |

The 50 MB limit is a policy that can be set per collection, not a limit in the file format. A large file keeps the same
kind of reference, and its transcript, thumbnails or extracted text stay in the blob engine.

### Sharding

A node and its content must land in the same shard, or the adjacency is lost. Dgraph shards by predicate, which can
place a document’s title, links and content in different groups.

The proposal is to shard by node, using a UID with a locality prefix:

- **Prefix:** a collection, mailbox or project declared in the DDL
- **Sequence:** assigned in ingest order, which keeps related items roughly in time order

Related content then sits together on disk and can be read in one batch.

## Blob engine

Every blob has a sortable reference and a content hash, joined by a compact `content_id`. A read takes one sorted lookup
and one array access, and never touches the hash.

```rust
// Sorted by (key, version). Used by reads.
struct RefEntry<K> {         // 40 bytes with GraphKey
    key: K,                  // supplied by the host
    version: u64,            // commit epoch
    content_id: u64,         // shard-local, never reused
    policy_id: u32,          // retention policy, 0 = default
    flags: u32,              // object type, erased marker
}

// Array indexed by content_id.
struct ContentEntry {        // 64 bytes
    hash: [u8; 32],          // BLAKE3 of the content
    created: u64,            // commit epoch
    flags: u64,              // storage tier, strictest object type
    segment: u32,
    offset_64: u32,          // in 64-byte units
    len: u32,
    refcount: u32,
}

// Defined by UltraGraphDB, not by the engine.
struct GraphKey {            // 16 bytes in memory
    uid: u64,                // graph node
    property: u32,
    reserved: u32,
}
```

A third map, from hash to `content_id`, serves writes and deduplication at about 16 bytes per entry.

- **Sort order:** a point-in-time read finds the last version at or before the requested epoch. In UltraGraphDB, a range
  scan returns every blob and version of a node.
- **Key encoding:** on disk, a key is a length-prefixed byte string whose byte order matches its sort order.
  UltraGraphDB encodes node and property in 12 bytes.
- **Implicit reference:** the graph knows the node, property and version, so it only marks the value as a blob.
- **Several attachments:** in the graph, each attachment is its own node with its own edges and metadata.
- **Physical location:** segment and offset are local to each replica. The log never carries them.

### Index memory

The index fits in memory for typical documents, but average blob size decides that, not node capacity. The table assumes
30 TB of unique blobs on one node and 120 bytes per blob.

| Average blob | Blobs       | Index  |
|--------------|-------------|--------|
| 3 MB         | 10 million  | 1.2 GB |
| 100 KB       | 300 million | 36 GB  |
| 16 KB        | 1.8 billion | 220 GB |

An ordinary in-memory B-tree is enough. A lookup takes around a microsecond, against 50 to 100 microseconds for the NVMe
read that follows. Nodes dominated by small content need a lower blob capacity or a paged index. Byte-string keys in the
standalone store take additional memory, depending on their length.

### Segments

- Each core appends to its own preallocated segment, which avoids contention on file locks.
- Each record starts with a header: format version, hash algorithm, length, hash, `key`, version and `key_id`. The index
  can be rebuilt from these headers.
- `key_id` 0 means unencrypted. Reserving the field lets encryption arrive later without a format change.
- Content is split into chunks of about 256 KB. A stored hash tree lets each chunk be verified on its own.
- Offsets in 64-byte units allow segments of up to 256 GB.

## Write, read and recovery paths

The central rule is that a replica acknowledges a commit only when it already holds the blob bytes on durable storage.

The steps below describe UltraGraphDB. The standalone store follows the same write path without the graph change, and
its reads start from keys instead of a graph query.

### Write

1. The client streams the content in chunks, with flow control so that small queries on the same connection are not
   blocked.
2. Each replica appends the bytes to a segment, makes them durable and checks the hash.
3. The primary proposes one log record with the hash, length and graph change. Cross-shard writes enter the sequencer
   only after step 2.
4. Replicas acknowledge the record once they hold the bytes. VSR commits at quorum.
5. Applying the record assigns the `content_id`, adds the reference and updates the reference count.

A crash before the commit leaves unreferenced bytes, which garbage collection removes. It never leaves a reference to
missing content.

### Read

1. The query pins a snapshot epoch and runs the graph part.
2. Access rights are checked on each graph reference. A cache hit never implies permission.
3. The planner sends one batched request per shard: references, byte ranges and a size budget.
4. The storage node reads the chunks in parallel and streams back only the requested ranges.

A query can request **complete** or **budgeted** results. Complete mode returns every match in batches with a verifiable
count, as an investigation requires. Budgeted mode ranks and trims to fit a model’s context.

### Recovery and repair

- **After a crash:** load the latest superblock and index checkpoint, then replay the log.
- **Lagging replica:** if it has a log record without the bytes, it fetches them from a peer and checks the hash.
- **Damaged chunk:** the replica quarantines it, restores it from a peer and records the event.
- **Moving a shard:** move the graph first, then copy blobs in the background. Reads fall back to the old node until the
  copy is complete.

## Operating rules

### Garbage collection

Content is freed only when its reference count is zero and no snapshot can still reach it. References and counts change
in the same log record on the same shard, so the count stays exact.

- When a segment is rewritten, live blobs are sorted by key, so collection improves locality.
- Moving a blob updates one `ContentEntry`, however many nodes refer to it.
- Collection is rate-limited and yields to queries.

### Deduplication

Whole files are deduplicated within a shard and tenant. A client may skip an upload only if it can already read that
content. The answer “already stored” is a hint and is checked again when the commit is applied.

### Caching

Immutable content never goes stale, so storage, frontend and compute nodes can all cache it without a coherence
protocol.

- **Unit:** chunks, not whole files
- **Key:** shard, `content_id` and chunk inside a storage node; content hash and chunk elsewhere
- **Eviction:** scan-resistant, such as S3-FIFO or W-TinyLFU, so one export cannot flush the hot set
- **Priority:** extracted text, page images and embeddings before originals

Caching helps shared documents. Personal, rarely read content depends on clustering and parallel reads instead.

### I/O isolation

Both engines share one SSD, so large reads can delay small ones.

- Graph reads have priority over blob chunks, and blob requests in flight are capped.
- Blob reads use direct I/O, and each engine has its own memory budget.

## Object types

All content is immutable. The object type decides what may happen to the reference, how long it is kept and how it is
recovered.

| Type    | Example                    | Reference                         | Recovery                          |
|---------|----------------------------|-----------------------------------|-----------------------------------|
| Regular | Working documents          | New versions and deletion allowed | Replicas                          |
| Sealed  | Signed NDA, final report   | Fixed until retention ends        | Replicas plus an independent copy |
| Derived | Extracted text, thumbnails | Replaced when the source changes  | Rebuilt from the source           |

Illustrative DDL:

```text
signed_pdf : Blob SEALED RETAIN 10 YEARS
body_text  : Blob DERIVED FROM signed_pdf
```

The planner rejects illegal changes early. The replicated state machine checks them again when they are applied, so a
faulty client cannot bypass the rule.

### Sealed objects

Sealed objects are tamper-evident: a change is detected, reported and repaired while an intact copy remains. This covers
alteration and deletion, not unauthorised reading, which needs encryption and access control.

- **Seal record:** signed, covering content, key, time and the person who sealed it
- **Seal log:** an append-only Merkle log kept in the audit service, whose latest root is regularly recorded with an
  independent party
- **Independent copy:** encrypted with a key for that object, under separate credentials, in an object store with
  write-once locking
- **Scrubbing:** regular verification in the background; 10 TB at 200 MB/s takes about 14 hours
- **Amendment:** a new sealed object linked by a `SUPERSEDES` edge

If the same content is stored as regular and sealed, the stricter rule applies to the bytes.

The full evidence needs regulated mode. In standard mode, which is the default, the seal log stays inside the database
cluster and the independent copy is optional. Checksums, scrubbing and repair still work, but a dishonest administrator
could rewrite the record. The database administrator can release a seal after an explicit confirmation.

### Derived objects

Each derived object records its source, tool version and parameters. The same input is therefore never parsed or
embedded twice, and everything derived from a document can be found when that document is erased.

## Compliance groundwork

Version 1 fixes everything that would require a data migration later. EU-specific rules are built and activated when a
customer needs them, because first adoption is expected in the United States.

One capability cannot wait: **erasure on request**.
A [state law survey from October 2026](https://www.multistate.us/insider/2026/10/28/twenty-four-states-now-have-comprehensive-consumer-privacy-laws)
counts 24 US states with comprehensive consumer privacy laws, and most follow a template that includes deletion. Several
take effect later, and scope varies by state.

An EU launch is also not the only trigger. The GDPR can apply to a company outside the EU that serves or monitors people
there.

### Retention model

Every object refers to a retention policy. The default policy keeps data without limit, and a deployment can override
it.

| Field        | Meaning                                 | Version 1                 |
|--------------|-----------------------------------------|---------------------------|
| `keep_until` | Must not be deleted before this         | Enforced                  |
| `hold`       | Deletion paused, with a recorded reason | Enforced                  |
| `erase_by`   | Must be deleted by this                 | Defined, rejected if used |
| `review_by`  | Someone must justify keeping it         | Defined, rejected if used |

A policy that uses an unsupported field is rejected. The database must never accept a legal deadline that it does not
enforce.

Both deletion deadlines and reviews are
needed. [Article 5 of the Law Enforcement Directive](https://www.legislation.gov.uk/eudr/2016/680/article/5/data.htm?view=plain)
lets member states set erasure limits or require periodic review.

### Built now and deferred

| Area           | Version 1                                                               | Later                                                                      |
|----------------|-------------------------------------------------------------------------|----------------------------------------------------------------------------|
| Policy         | Policy reference on every object; versioned policy records              | National policy packs, approved by the customer’s lawyers                  |
| Classification | Optional tags for data category, purpose and jurisdiction               | Strict mode: personal data without a policy is rejected                    |
| Erasure        | On request, across versions, derived data, indexes, caches and replicas | Automatic expiry and event-based rules, such as “unless charges are filed” |
| Encryption     | `key_id` in every record; keys per object for sealed copies             | Keys for all objects; erasure by destroying keys                           |
| Provenance     | Source system, original ID and import time on imported data             | Reports for data subjects and regulators                                   |
| Audit          | Opt-in audit service with two-person control, described under Auditing  | Export formats for specific regulators and monitoring systems              |

### Rules that hold from the start

- **Erased means erased:** a point-in-time query shows that a value was erased, never the value.
- **Backups:** erasures are kept in a separate ledger and reapplied after any restore.
- **Keys:** encryption keys are never stored in the write-once store.
- **Seal log:** it stores a keyed hash, not the plain content hash, because a plain hash can itself count as personal
  data. The log is append-only, so this cannot be corrected later.
- **Time:** expiry uses the timestamp in the replicated log, so all replicas agree.
- **Responsibility:** the customer declares the jurisdiction and policy. UltraGraphDB enforces them and never guesses.

Whether destroying a key counts as legal erasure needs review by a data protection lawyer before the EU features ship.

## Auditing

Auditing is opt-in and disabled by default. Once enabled, it runs as a separate service that the database administrator
can neither configure, stop nor read. The threat it addresses is a trusted administrator who is bribed, coerced or has a
conflict of interest.

The privilege model, event format and capture points are part of version 1, even where auditing stays disabled. Adding
them later would mean redesigning administration.

### Opt-in by design

Disabled by default is a deliberate choice. Small and medium businesses often have no audit requirement, for example
when they use the graph to organise notes, and rarely have the staff to run complex security. Enterprises expect to
enable and configure such features as part of a normal deployment.

|                | Standard mode (default)                   | Regulated mode (opt-in)                              |
|----------------|-------------------------------------------|------------------------------------------------------|
| Audience       | Small teams, personal and unregulated use | Regulated or security-sensitive organisations        |
| Administration | One database administrator is enough      | Separate roles and two-person authorisation          |
| Audit service  | Not deployed, no events sent              | Required, on its own nodes                           |
| Setup effort   | None                                      | Key registration, audit cluster, role assignment     |
| Sealed objects | Protect against accidents and corruption  | Also give evidence against a dishonest administrator |

- **Enabling:** the database administrator starts the setup, registers the security administrators and connects the
  audit service. The database switches mode only when all checks pass, and from then on that administrator has no
  control over auditing.
- **Start of the record:** auditing covers events from the moment it is enabled. Every export states that date, so
  earlier activity is never presented as audited.
- **Visibility:** the current mode is shown in the server status, at startup and to every client that asks.
- **Reserved privileges:** they exist in both modes. In standard mode nobody holds them, and `ADMIN` does not imply
  them.

The rest of this section describes regulated mode.

*Diagram: No database administrator can reach the audit zone (audit separation · two zones, separate administrators)*

### Administrative roles

No role holds every privilege. `ADMIN` and `GRANT ALL` exclude the reserved audit privileges, and only two security
administrators acting together can grant those.

| Role                                 | May                                                                        | May not                                                                          |
|--------------------------------------|----------------------------------------------------------------------------|----------------------------------------------------------------------------------|
| Database administrator               | Manage schema, ordinary users, capacity, backups and failover              | Change, stop or read auditing; grant reserved privileges; release seals or holds |
| Security administrators, two persons | Set audit policy, reserved privileges, source keys, seal and hold releases | Act alone; read audit events or database content                                 |
| Compliance officer                   | Search and export audit events                                             | Change or delete anything                                                        |
| Audit operator                       | Run the audit nodes                                                        | Decrypt events or change policy                                                  |

One person cannot hold two of these roles. The database checks this whenever a role is granted.

### Two-person authorisation

Every reserved action needs valid signatures from two different security administrators.

1. The first administrator creates a signed request containing the exact change, the current policy version, a unique
   number and an expiry time.
2. A second administrator reviews and signs the same request. Each signs in with a hardware-backed key.
3. The request enters the replicated log as a command.
4. Every replica verifies both signatures, the policy version and the expiry against the log timestamp before applying
   it.
5. The change is recorded under the old policy before the new one takes effect.

The check sits in the replicated state machine, so it cannot be bypassed through a client, a console or a configuration
file.

- **Setup:** regulated mode starts with at least three registered security administrators, any two of whom can act. The
  loss of one key does not lock the system.
- **One-way switch:** once enabled, regulated mode cannot be switched off for that database. Otherwise, switching it off
  would be the easiest way to avoid the record.
- **Mandatory events:** administrative actions, failed logins, privilege changes, seals, holds, erasures and audit
  configuration are always recorded. No role can disable them.

### What is captured

| Event class                                                | Captured at    | Delivery                                                                     |
|------------------------------------------------------------|----------------|------------------------------------------------------------------------------|
| Writes, seals, erasures, administration                    | Replicated log | Every committed operation; log entries are kept until acknowledged           |
| Reads of sealed or classified data                         | Storage node   | Strict: stored by the audit service before the first result byte is returned |
| Other reads, if policy requires them                       | Storage node   | Buffered: written to a local journal and sent in batches                     |
| Logins and denied access                                   | Frontend       | Strict for administrators, buffered for others                               |
| Provenance history: imports, derivations, identity matches | Replicated log | As for writes                                                                |

Reads are captured where references are resolved, so a modified frontend cannot avoid them. A query that touches 3,000
emails produces one event with a list of object IDs, not 3,000 events.

Provenance itself stays in the graph, because queries and agents use it. The audit service receives the history of
provenance changes.

### Event format

Each event has a fixed 128-byte header and a short body. The body holds object keys, changed property IDs, policy IDs
and keyed content hashes.

```rust
#[repr(C)]
struct AuditHeader {         // 128 bytes
    magic: u32,
    version: u16,
    kind: u16,               // read, write, seal, erase, grant, ...
    source: u64,             // shard or node
    source_epoch: u64,       // raised on every restart
    sequence: u64,           // no gaps within source and epoch
    time_ns: u64,
    actor: [u8; 16],         // pseudonymous person or service ID
    request: [u8; 16],       // links events of one query
    outcome: u16,            // allowed, denied, failed
    class: u16,              // data classification
    object_count: u32,
    body_len: u32,
    flags: u32,
    reason: [u8; 16],        // case or justification reference
    checksum: u64,
    reserved: [u8; 16],
}
```

Events never contain document text, property values or query parameters. A query is identified by the ID of its
template. The mapping from actor ID to person is kept in a separate, encrypted directory inside the audit service.

### Streaming

The event builder in the database repackages events at the source. It does not forward raw data frames.

| Option                                       | Effect                                                                                   |
|----------------------------------------------|------------------------------------------------------------------------------------------|
| Forward whole frames, filter at the receiver | Simple, but confidential content has already left the database zone before it is dropped |
| Repackage at the source                      | Only IDs and event types cross the boundary                                              |

Repackaging is cheap because events are small. At 100,000 events per second and 256 bytes each, the stream is about 26
MB/s. Direct I/O and registered buffers avoid copies when batches are read from the journal, but encryption still
touches every byte. The real cost is latency on strict reads: one network round trip plus a durable write.

- **Batches:** consecutive events from one source, with a Merkle root, the hash of the previous batch and the signature
  of the source
- **Connection:** mutually authenticated and encrypted, using the shared binary framing
- **Permissions:** a database node can only append; the service returns nothing but acknowledgements
- **Repeats:** source, epoch and sequence identify an event, so resending is harmless
- **Heartbeats:** each source sends a signed heartbeat every 10 seconds with its latest sequence number, even when idle

### Audit service

The service runs on the standalone blob store, with its own three-node VSR cluster, credentials and encryption keys. It
is the first production user of the standalone store.

1. The receiver checks the source signature, sequence and chain, and stores the batch on a quorum before acknowledging
   it.
2. Batches are combined into sealed objects, keyed by stream, month, source and first sequence number.
3. A small index covers time, actor, object and event type.
4. The root of the audit chain is recorded with an independent party at least once a day. The seal log for sealed
   documents lives here too.

Audit data has its own retention policy. Each month has separate encryption keys and segments, so an expired month can
be removed as a whole. A hold stops this for the affected months.

### Compliance console

The console offers filters instead of a general query language: time range, event type, person, object, case and
outcome.

```text
SHOW provenance FROM 2026-10-01 TO 2026-11-30
SHOW audit WHERE type = erase FROM 2026-01-01 TO 2026-02-28
EXPORT audit WHERE case = "2026-0117" SIGNED
```

A signed export includes the hashes needed to prove that its events belong to the recorded chain. It also lists any
known gaps in the period. Console searches and exports are audited themselves, in a separate stream.

### Failure behaviour

| Failure                                | Response                                                                                        |
|----------------------------------------|-------------------------------------------------------------------------------------------------|
| Audit service unreachable              | Strict reads, seals and reserved actions stop; other work continues and fills the local journal |
| Local journal full                     | Audited operations stop until space is free                                                     |
| Failover needed during an audit outage | Allowed from a fixed list of recovery actions, recorded in the replicated log and sent later    |
| Sequence gap or broken chain           | Alarm; the gap stays visible in every export                                                    |
| Three heartbeats missed                | Alarm to the security administrators and compliance officer                                     |

Alarms originate in the audit service, so a database administrator cannot suppress them.

### Limits

- **Server access:** someone with full control of a database host can stop the process or replace the software. Auditing
  then makes the interruption visible but cannot prevent it. Audit nodes therefore need different infrastructure
  administrators.
- **Collusion:** two dishonest security administrators can weaken optional policy. They cannot disable mandatory events
  or change past records without breaking the chain.
- **Small organisations:** regulated mode needs separate people for its roles. Where they are missing, an external party
  can act as a security administrator.

## Invariants

These properties define correctness across the two engines and are the candidates for Lean proofs, with matching
property tests in CI.

1. **Durability:** no committed reference points to a blob that is not durable on a quorum or, for large files, in the
   object store.
2. **Snapshot safety:** no blob reachable from a pinned epoch is freed, unless it is erased.
3. **Exact counts:** a reference count equals the number of live references in the shard.
4. **Stable identity:** a `content_id` is never reused and always denotes the same bytes.
5. **Sealed references:** a sealed reference does not change while `keep_until` or a hold applies.
6. **Erasure:** once the erasure of a reference commits, no later query returns content through it or anything derived
   from it. Shared bytes remain only while another valid reference exists.
7. **Agreement:** replicas that apply the same log prefix hold the same references, counts and content IDs.
8. **Audit coverage:** in regulated mode, every audited operation has a stored event or falls within a visible gap.
9. **Audit control:** in regulated mode, no single identity can reduce what is audited, and no identity can disable
   mandatory events.

Invariants 5 and 6 can conflict when an erasure request concerns a sealed object. The request is then held for a person
to decide, and the decision is logged.

## Build order

The blob engine is built first as a standalone component, then embedded in the UltraGraphDB storage node.

1. **Interface:** define the `BlobEngine` interface and record a trace of realistic agent queries for testing and cache
   sizing.
2. **Standalone prototype:** build segments, the in-memory index and batched range reads behind a minimal single-node
   server. Starting without the graph proves the boundary early.
3. **Format freeze:** settle the sharding key, then fix the record header, key encoding, index entries and superblock.
   Fix the audit event format and the reserved privileges at the same time.
4. **UltraGraphDB integration:** add the shared commit path, recovery, repair, garbage collection and erasure on
   request. Add the administrative roles, two-person authorisation and event capture.
5. **Sealed objects and audit service:** replicate the standalone store with VSR, then build the receiver, seal log,
   independent copies, scrubbing, alarms and a minimal console on top of it.
6. **Caching and derived objects:** size the caches from the recorded trace.
7. **Public standalone store:** add key-range sharding, the public API and access control.
8. **EU features:** build on demand.

Version 1 for regulated customers ends with step 5.

Step 7 can move earlier if the standalone store finds its own users. Until then, the single-node server stays in CI as
the test host for the engine.

### Performance tracking

CI measures the time until the full context is assembled, for both reference queries, cold and warm, with 1 and 100
agents. The results guide tuning and catch regressions.

Published results that inform the design, each from its own workload:

- [Tidehunter](https://arxiv.org/pdf/2602.01873) keeps values in the log permanently and reports 8.4 times the write
  throughput of RocksDB, with 1 KB values.
- [Terark-DS](https://www.vldb.org/pvldb/vol19/p822-zhang.pdf) shows that separating keys from values raises space use,
  which makes garbage collection a first-order concern.
- [How to Write to SSDs](https://arxiv.org/html/2603.09927v3) reports 6.2 to 9.8 times fewer flash writes per operation
  from out-of-place writes and lifetime grouping.

## Open decisions

The first four block the format freeze.

| Decision                    | Proposal                                                                                         | Why it matters                                             |
|-----------------------------|--------------------------------------------------------------------------------------------------|------------------------------------------------------------|
| Sharding key                | By node, with a locality prefix                                                                  | Predicate sharding breaks adjacency                        |
| Content with several owners | Place by primary collection; accept copies in other shards                                       | An email can belong to several mailboxes                   |
| Limits for byte-string keys | Set a maximum length, such as 1 KB                                                               | Affects the record header and index memory                 |
| Reserved privileges         | The list under Auditing                                                                          | Later additions would change existing administrator rights |
| Security administrators     | At least three registered, any two act                                                           | Balances lockout against collusion                         |
| Local audit journal         | Size it for 24 hours of peak events                                                              | Decides how long work continues during an outage           |
| Version retention           | Keep all versions by default, configurable per collection                                        | Drives disk use and garbage collection                     |
| Standalone API              | Native binary protocol first; S3 compatibility only if users ask                                 | Decides how much server code is shared                     |
| Copies of sealed objects    | Replicas plus one independent copy, instead of three shadow copies                               | Shadow copies on the same SSD fail together                |
| Releasing a mistaken seal   | Standard mode: the database administrator. Regulated mode: two security administrators, or never | Cannot be changed for objects already sealed               |
| Index for small content     | Set capacity limits first, paged index later                                                     | Small blobs can exceed memory                              |

### Main risks

- **I/O interference** may hurt traversals under load. If priorities are not enough, move `blob/` to a second drive.
- **Garbage collection with snapshots, deduplication and erasure** is the hardest part to get right. Specify it before
  writing code.
- **Erasure reach** grows with every new cache, index or export. Each must register with the erasure path.
