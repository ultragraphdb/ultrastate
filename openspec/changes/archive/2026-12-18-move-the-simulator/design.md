## Context

Longshore's simulator is 7,832 lines: a chooser that answers every random decision, a disk, sockets, and a link for
packets. Longshore tests nearly everything with it, its explorations included. The trial in UltraState uses the same
disk by way of Longshore's I/O interface.

Three facts shape the design. The first two were tried out for it on copies, outside the repositories.

1. **Cargo refuses to publish a crate that depends on an unpublished one,** unless only tests need it. With a
   development dependency, packaging succeeds and the packaged manifest does not name it. As an optional dependency
   behind a feature, the same crate is refused.
2. **Longshore's simulator can live in a crate of its own.** The split was carried out on a copy, for
   `longshore_common` and the simulator. The simulator used private fields in 92 places, nearly all with a public getter
   or constructor. Missing are two getters, a public reset of the engine and one public function; the packet link also
   needs its own copy of the trace's hash step. All 288 tests of the two crates pass, the trace hashes included.
3. **Library code of Longshore names the simulator.** Eight of its crates implement the digest of their private state
   behind the feature `sim`, and three files name `SimIo`. So the simulator is not confined to tests today.

## Goals / Non-Goals

**Goals:**
- One simulated disk, for UltraState, Longshore and UltraGraphDB.
- Nothing of a simulator in a published crate, and no Cargo feature for it.
- The same results as before: hashes, counts and bugs found.

**Non-Goals:**
- Several machines, links between them, clocks, silent partitions, a lost disk. That is the plan's next step, and the
  packet link moves with it.
- The exploration in pieces as part of `ultrastate_sweep`, and Longshore on UltraState's explorer.
- Longshore's contract suites (`io::contract` and the `check` modules). They too are test code in published crates, and
  can follow the same way later.
- New faults.
- Longshore's cache. It is not verified yet and may hold several bugs. That is a later step, with UltraState. Here its
  explorations only have to give the same results before and after.

## Decisions

### D1. What goes where

| Part of Longshore's simulator | Lines | New home |
|---|---:|---|
| Chooser and random numbers | 540 | `ultrastate_sim`, joined with the copy in `ultrastate_sweep` |
| Disk | 4,070 | `ultrastate_sim`; what takes Longshore's operations apart stays behind as the adapter |
| Sockets, receive area, clock | 2,272 | `longshore_sim` |
| Packet link | 549 | `longshore_sim` for now |
| Digest | 401 | `longshore_common`, always compiled (D3) |

```
ultrastate_sim      disk, chooser                    no dependencies, not published
 ├─ ultrastate_sweep   the explorer                  not published
 ├─ the trial          one node on the disk
 └─ longshore_sim      sockets, adapter to `Io`      not published
     └─ tests of Longshore's published crates, as a development dependency
```

### D2. Not published, and therefore confined to tests

Longshore names `ultrastate_sim` by the branch `main` of UltraState's public repository, and its lock file holds the
exact commit. It already does the same with `stateright`. Once UltraState has a public release, Longshore names its
version instead. Only two crates name it, `longshore_sim` and `longshore_explore`, and neither is published. Published
crates name `longshore_sim` under `[dev-dependencies]`.

Longshore has a script that packages every crate and fails if a manifest names its model checker. It also looks for
`longshore_sim` and `ultrastate_sim` from now on.

*Alternative:* the disk stays in Longshore, as a crate of its own that UltraState names, as the trial does.
That is less work. But the programs that UltraState generates next would need Longshore for their tests, and a change of
the disk for a whole cluster would have to be made there first.

*Alternative:* an optional dependency, with a joint release that publishes `ultrastate_sim` first. It works, but ties
every release of Longshore to a crate that only tests use.

### D3. The feature `sim` goes

It does four things today. Each gets a home that needs no feature:

| What `sim` turns on | New home |
|---|---|
| The simulator | `longshore_sim` |
| The digest of a state, about 1,800 lines in eight crates | ordinary code, always compiled |
| `heard`, a field of a TLS stream that only explorations read | the existing feature `seeded-tls`, without which the field says nothing |
| Resetting the engine after a power loss | an ordinary method of the engine |

**Why a feature is the wrong tool here.** Cargo turns a feature on for a whole program as soon as one crate asks for it.
So one crate's test tool can change the types of another crate. In UltraGraphDB, which copied the pattern, the feature
already changes behaviour: with `sim`, its log accepts a setting on macOS that it otherwise refuses.

**Why the digest may always be there.** It is like an implementation of `Debug`: a view of private state that only its
own crate can write. It needs no simulator and no dependency. Unused, it costs a program nothing: one of Longshore's
example programs has 1,506,664 bytes of code without the feature and 1,506,344 with it. Longshore's crates took 0.4 s
longer to build, 3.3 s instead of 2.9 s, with the whole simulator included. Longshore's specification `io-backends`
forbids the digest in builds without `sim`. The reason was caution, to add nothing to the public API, and the user has
dropped the requirement.

The three files that name `SimIo` become generic over any I/O that has a digest. Its documentation says that the value
of a digest may change with any release.

With the feature, a trick goes as well: eight crates name themselves as their own development dependency to turn it on.

**Tests that the feature switches on.** 43 test files carry the condition `feature = "sim"`, in 264 places. Once the
feature is gone, such a test is gone too. Nothing fails: the run lists fewer tests and reports success. This affects 133
of the 300 end-to-end tests and 4 of `longshore_common`. Each of them loses its condition if it is worth keeping, and is
deleted in a commit of its own otherwise. The names of all tests are compared before and after, so that none goes
missing unnoticed.

*Alternative:* the digest under `--cfg longshore_explore`. Ordinary tests take digests too, and would need a second
build of everything.

*Alternative:* a better name for the feature. It would still turn on for a whole program.

### D4. `SimIo` becomes a type of its own

Today it is another name for `Engine<Virtual>`. Rust allows no methods on a foreign type, so in its own crate it has to
be a type that holds the engine. It implements `Io` and the digest by handing each call on, gives access to the engine
as before, and keeps its methods and its name. A test changes its import, and its condition if it has one. On the copy,
the tests of the simulator and of `longshore_common` needed nothing more.

**A trap.** 11 of the 22 methods of `Io` have a default body. If the new type forgets to hand one of them on, it
compiles and does something else. The lint `clippy::missing_trait_methods`, denied for this one implementation, reports
it; this was tried with a method left out.

A unit test inside `longshore_common` could not use it, because Cargo would see two versions of that crate. There is no
such test. One of its integration tests does, and on the copy it passes.

### D5. One chooser

The two choosers have drifted apart. The new one can do what either can:

| Point | Longshore | `ultrastate_sweep` | Joined |
|---|---|---|---|
| A fault | one of 24 names | any name | any name; the disk's are constants |
| Faults that cost nothing | yes | no | yes |
| Waiting times as a kind of their own | yes | no | yes |
| Random answers past the end of the list | yes | no | yes |
| An explorer's answers past the end | a function decides | always 0 | a function decides |
| An answer out of range | aborts | is noted as a departure | is noted; Longshore's explorer aborts on it |
| What a decision records | what was asked | also the faults and departures left | also what is left |

The random numbers are the same in both, so seeds keep their meaning.

With this, the chooser knows three of the four things that `ultrastate_sweep` lacks for Longshore. The explorer itself
does not use them yet.

### D6. The disk is used by plain calls

All that the disk can do today moves with it. Longshore's specification `simulated-disk` lists it, and what concerns the
disk alone goes into the specification of `ultrastate_sim`. This includes files opened for durable writes, which
UltraGraphDB's log uses, and the power loss that keeps any sectors of a write.

Open, close, read, write, write from several pieces, sync, reserve, punch, status, rename, remove, make a directory;
then power loss, end of the process, and a flipped bit. Each call gets what the caller alone knows:

- **The chooser.** Longshore's sockets and disk draw from the same one, and the order of the draws has to stay.
- **The number of the operation.** Longshore numbers an operation when it is submitted and runs it when it completes. A
  fault placed on the n-th operation must strike that one.

Results are a count or a `DiskError`. Linux's error numbers and Longshore's buffers belong to the adapter.

**Contents.** `contents()` gives what the files hold and whether all of it is durable; a disk can start from that. The
trial does this by hand today.

**A full list of unsynced writes.** The disk then makes the oldest write durable, as its specification demands, and a
write larger than the whole list at once. A power loss can no longer undo them. A test with random faults can live with
that, but an exploration would call itself complete without the case, and nobody is told. The behaviour stays, or the
hashes would change. The disk counts it, and an exploration fails if the count is not zero: the trial's, and those of
Longshore's files. The cache gets this check when it is verified. With an alarm built into a copy, levels 1 and 2 of the
trial never filled the list.

### D7. Two digests

`ultrastate_sim` takes over the digest of `ultrastate_sweep`. Longshore keeps its own in `longshore_common`, because
published code needs it (D2, D3). The two meet in one place: the adapter adds the 128 bits of the disk and of the
chooser to Longshore's digest. States are merged when digests are equal, so the counts do not change.

Longshore's digest keeps the digests of unchanged pieces in memory that it allocates on the way, and lifts its ban on
allocation for that. The disk in `ultrastate_sim` keeps them in itself, allocated when it is built.

### D8. The same results, shown in steps

Each step changes one thing, and each is measured against the step before:

| Step | What changes | What has to stay the same |
|---|---|---|
| 1. Longshore: the feature goes, `longshore_sim` | where the code lives | names of all tests, trace hashes, states of every exploration, 17 bugs found |
| 2. UltraState: `ultrastate_sim` | a new crate; `ultrastate_sweep` uses its chooser | tests and counts of `ultrastate_sweep`; the list of current receipts |
| 3. Longshore: `longshore_sim` rests on `ultrastate_sim` | the disk and the chooser | as in step 1 |
| 4a. The trial follows Longshore | the pinned commit | the six counts of each node and level, 14 bugs found |
| 4b. The trial uses the disk directly | no `SimIo` in between | the points from which the exploration starts again, 14 bugs found |

Steps 1 and 2 do not wait for each other. Longshore can release after step 1 or after step 3.

In step 4b, the number of states may change, as Longshore's engine is no longer part of the state. The starting points
should not: they consist of a node and the contents of its disk, 2,641 at level 1. This is expected, not known. It
assumes that a crash between two plain calls leaves what a crash leaves while Longshore's engine has a call under way.
Any difference is explained in the trial's note.

After step 4b the trial still uses Longshore's explorer, which is why it stays outside UltraState's workspace.

Longshore's explorations only assert that they have more than a certain number of states. So the exact numbers are
recorded before step 1.

### D9. Commits and versions

- The trial pins a commit of Longshore, and Longshore names `main` of UltraState. The trial replaces the latter by its
  own working copy, so that it tests what is being changed.
- **Why a branch and not a commit.** To Cargo, a crate from a branch and the same crate from a named commit are two
  crates, and the chooser of one is not the chooser of the other. This was tried: two projects that both name `main`
  share one `ultrastate_sim`; with a commit in one of them, the program does not compile. So UltraGraphDB, which will
  use `longshore_sim` and `ultrastate_sim` together, names `main` as well.
- **What the lock file does.** A new commit on `main` changes nothing until somebody runs
  `cargo update -p ultrastate_sim`. That is a commit of its own in Longshore, in its root and in `fuzz`, and the hashes
  are compared with it. UltraGraphDB has its own lock file and does not see Longshore's, so it can hold another commit
  than the one Longshore was tested with, until it is updated too.
- `ultrastate_sim` promises Rust 1.89, as Longshore does. UltraState's other crates promise 1.90. Neither repository's
  CI builds with its promised version, so the task does it once; today's chooser builds with 1.89.
- UltraState's flag `ultrastate_explore` removes the disk's counters from an exploration's build, as `longshore_explore`
  does today. Longshore's scripts set both. The count of D6 is never removed.

### D10. Licence and credits

Both repositories are under Apache-2.0. Moved files get this repository's header, as `ultrastate_statechart` did when it
came from Longshore. UltraState gets a `NOTICE` with Longshore's, which credits UltraGraphDB and Apache Iggy for the
rules of the disk.

### D11. Three repositories

This change is carried out in UltraState. Longshore has its own OpenSpec change, `remove-sim-feature`, for steps 1 and
3. Four of its specifications change too: `io-backends`, `simulated-disk`, `model-checking` and `tls-providers`. Its
planned change `add-http2` no longer puts a test server behind `sim`. In UltraGraphDB, only the plan of stage 6.5
changes now. Nothing is written there before the user agrees.

**What UltraGraphDB will need.** `SimStorage` stays as it is, for the tests that use it. The grid's faults come from
`ultrastate_sim`, behind UltraGraphDB's own storage trait. Two things are missing for that and are added when stage 6.5
begins: the names in a directory, and a power loss that surely drops every unsynced write, as `SimStorage` does.

Its log, which runs on Longshore's simulator, changes its imports when it next raises its commit of Longshore.

## What is shown, and how

| Statement | How |
|---|---|
| No published crate contains the simulator | by construction, and checked on the packaged manifests |
| The moved disk behaves as Longshore's does | checked within the bounds of Longshore's hashes and explorations and of the trial; not proved |
| The disk follows its specification | tests, coverage and mutation |
| A run without room for its unsynced writes is noticed | counted by the disk, checked by the explorations of the trial and of Longshore's files |
| The simulated disk behaves like a real one | trusted, as before |

## Critical review

Against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Finding | Met in |
|---|---|---|
| Purpose | One disk for three projects, and none of it in what is published | Goals |
| Question | Can the simulator be confined to tests? | Context, D2 |
| Information | Both limits of Cargo and Rust were tried, the cost of the digest was measured | Context, D3 |
| Assumptions | Equal digests decide the counts, not their values. That step 4b keeps its starting points is expected, not known | D7, D8 |
| Concepts | A feature adds abilities to a program; a test tool is not one | D3 |
| Implications | The feature's removal breaks whoever turned it on | Risks |
| Point of view | Longshore's users, its tests, UltraGraphDB, a program around a core | D3, D4, D11 |
| Accuracy | The split was carried out on a copy; it corrected the number of places and showed two traps | Context, D3, D4 |
| Precision | Counts are recorded before the first step, not only bounds | D8 |
| Depth | Why two digests remain although one disk is the aim | D7 |
| Breadth | The disk's present specification was compared with the new one, which had left out six points | D6 |
| Logic | One change in each step, so that a difference has one cause. A comparison that tests can leave unnoticed shows nothing | D3, D8 |
| Fairness | What gets worse is listed: two digests, a dependency on UltraState's `main`, more lines than planned | Risks |

## Risks / Trade-offs

- **Whoever turned on `sim` loses it.** It is on crates.io with 0.4.0. → The next release is a breaking one anyway, and
  its notes say so.
- **A test disappears with the feature,** and no run fails. → The names of all tests are compared (D3).
- **A hash differs after step 3.** → The steps are small, and the first decision that differs shows the cause. The order
  of draws is fixed by D6.
- **The explorations get slower.** The disk's digest is taken at every quiet point, and Longshore's CI has time limits.
  → Their times are recorded with the counts and compared.
- **Longshore's tests need UltraState's repository,** over the network. Its users do not.
- **`main` of UltraState moves on.** → The lock file holds the commit (D9). Commands that must not change it use
  `--locked`.
- **A change of the disk now touches two repositories.** → UltraState's own tests come first, and Longshore updates its
  lock file when it wants the change.
- **The joined chooser is larger than either.** → Both explorers' tests run on it.
- **The estimate may be too low again.** The trial took twice the lines planned. → Step 2 ends with the count, and the
  plan's later estimates are corrected.

**Going back:** until step 3, Longshore's own disk is untouched. After it, its former commit still has everything.
