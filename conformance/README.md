# The conformance gate

`scripts/conformance-gate.py` reruns every model in [`expected.tsv`](expected.tsv) with the pinned
`tla-rs` and compares the verdict, the violated property, the distinct and generated states, the
depth and the counterexample length with TLC's recorded results. Any difference fails the gate.

```sh
TLA_RS=/path/to/tla-rs make conformance                      # every model
TLA_RS=/path/to/tla-rs scripts/conformance-gate.py --tier ci # the models of every push
```

The `tla-rs` binary is the `tla-tools` package at commit `f1f6c668965d044d0e055e080f4ce932b3903b46`:

```sh
cargo install --locked --git https://github.com/bbcvc/tla-rs \
  --rev f1f6c668965d044d0e055e080f4ce932b3903b46 tla-tools
```

Each model runs on its own under `scripts/watchdog.py`, capped at 4,000 MB of resident memory.
Before the models, the gate runs two refusals it requires: the fixture
[`fixtures/wrong-count.tsv`](fixtures/wrong-count.tsv), TCommit with a distinct count one above
TLC's, must fail on that count; and PaxosCommit under a 64 MB cap must be ended by the watchdog.

## The table

`expected.tsv` holds one row per model; its header comments define the columns. The figures are
TLC's, as TLC prints them:

- **Depth** counts states: the initial state is depth 1. `tla-rs` counts the same way, and the gate
  compares the two directly. `ultrastate_sweep` counts transitions, one fewer (58 against 59 on the
  Synod cluster).
- **At several workers** TLC can report a greater depth: 26 for `RaftCluster` at six, 25 at one. The
  state counts are the same, and the row records the depth at one worker.
- **A dash** marks a figure TLC did not report, which the gate does not compare. TLC 2.19 names no
  property in a temporal violation and prints no depth after one (RTHourClock); `tla-rs` names
  `ErrorTemporal` and prints depth 2.
- **On a violation**, the states counted before the checker stopped depend on search order. Such
  rows were recorded at one worker, and the gate runs them at one worker.

| Rows | Recorded |
|---|---|
| The 15 evaluated models | TLC 2.19 (`tla2tools.jar` v1.7.4, rev `5a47802`) on Temurin 21, at one worker, 2026-12-11; from `../openspec/notes/archive/2026-12-11-checker-evaluation-data.md` |
| `TCommitDeadlock` | TLC 2.19 on OpenJDK 27.0.1.1, at one worker, 2026-12-13 |
| `SynodCluster` | TLC 2.19 on OpenJDK 27.0.1.1, at 8 workers, 2026-12-13: 122 s, peak 5,722 MB |
| `SynodClusterBuggy`, `ParliamentCluster`, `ParliamentClusterBuggy`, `RaftCluster`, `RaftClusterBuggy` | TLC 2026.12.16 (rev `7c00e6c`) on OpenJDK 27.0.1.1, 2026-12-16: `ParliamentCluster` at 6 workers (201 s), the others at one (`RaftCluster` 194 s) |

`TCommitDeadlock` checks deadlock: it is `TCommit.cfg` with `CHECK_DEADLOCK TRUE`, and TCommit stops
once every resource manager has decided. Ten of the 15 evaluated models check deadlock too, since
TLC checks it unless a configuration turns it off; none of them deadlocks.

## Tiers

The `ci` rows run on every push, within three minutes on a 4-core runner. The `scheduled` rows
run nightly with the rest: PaxosCommit (1.3 million states; `tla-rs` took 93 s at one worker and
26 s at eight in the evaluation), the Synod cluster (3.1 million states; 7 min 38 s at eight),
Multi-Paxos (3.1 million) and Raft (0.4 million). The Synod at larger bounds has no row: the job that
verifies its receipt runs `tla-rs` on it, and TLC finds the same 5,152,404 distinct states, 26,025,479
generated, at depth 59.
The `ci` rows took 36 s on a 16-core Apple Silicon machine, self-tests included.

## The models

[`models/`](models) holds 15 models of [tlaplus/Examples](https://github.com/tlaplus/Examples) at
commit `efba04f0a2b0bafea3959d7564c0a3d4019b1cea`, each folder under `specifications/` of the same
name. Of each folder only the configurations checked and the modules they import are kept,
unchanged; `TCommitDeadlock.cfg` is the one file added.

[`lib/`](lib) holds the library modules four of them import, unchanged:

| Module | Repository | Commit | License |
|---|---|---|---|
| `TLAPS`, `FiniteSetTheorems`, `NaturalsInduction`, `WellFoundedInduction` | [tlaplus/tlapm](https://github.com/tlaplus/tlapm), `library/` | `451dd89d5e44c90dbb97b649e790fda98c05098e` | BSD-2-Clause, [`licenses/tlapm.txt`](licenses/tlapm.txt) |
| `Functions`, `Folds` | [tlaplus/CommunityModules](https://github.com/tlaplus/CommunityModules), `modules/` | `debd73dfc00836b85ce6691ca6a1273c4308f68c` | MIT, [`licenses/CommunityModules.txt`](licenses/CommunityModules.txt) |

The models are under the MIT License of tlaplus/Examples,
[`licenses/tlaplus-Examples.md`](licenses/tlaplus-Examples.md). The Synod, Multi-Paxos and Raft
models are this repository's, each in the folders its example's `config.path` names.
