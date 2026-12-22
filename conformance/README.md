# The conformance gate

`scripts/conformance-gate.py` runs the models in [`expected.tsv`](expected.tsv) with the pinned
`tla-rs` and compares the verdict, the violated property, the distinct and generated states, the
depth and the counterexample length with TLC's recorded results. Any difference fails the gate.

```sh
TLA_RS=/path/to/tla-rs make conformance                      # the ci models, and the scheduled ones not current
TLA_RS=/path/to/tla-rs make conformance-all                  # every model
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
| `SynodClusterBuggy`, `ParliamentCluster`, `ParliamentClusterBuggy` | TLC 2026.12.16 (rev `7c00e6c`) on OpenJDK 27.0.1.1, 2026-12-16: `ParliamentCluster` at 6 workers (201 s), the others at one |
| `RaftCluster`, `RaftClusterValues`, `RaftClusterBuggy` | TLC 2026.12.16 (rev `7c00e6c`), 2026-12-22, at one worker: `RaftCluster` 254 s |
| The eight of `raft_sessions`, `raft_reads` and `raft_transfer` | TLC 2026.12.16 (rev `7c00e6c`), 2026-12-17 |
| `SynodClusterB3` | TLC 2026.12.16 (rev `7c00e6c`) on OpenJDK 27.0.1.1, at one worker, 2026-12-18 |

`TCommitDeadlock` checks deadlock: it is `TCommit.cfg` with `CHECK_DEADLOCK TRUE`, and TCommit stops
once every resource manager has decided. Ten of the 15 evaluated models check deadlock too, since
TLC checks it unless a configuration turns it off; none of them deadlocks.

## Tiers

The `ci` rows run on every push, within three minutes on a 4-core runner. The `scheduled` rows run when they are
not current: PaxosCommit (1.3 million states; `tla-rs` took 93 s at one worker and 26 s at eight in the
evaluation), the Synod cluster (3.1 million states; 7 min 38 s at eight), Multi-Paxos (3.1 million), Raft (0.4
million) and Raft's duplicate requests (1.1 million). The Synod at larger bounds has no row: the run that writes
its receipt runs `tla-rs` on it, and TLC finds the same 5,152,404 distinct states, 26,025,479 generated, at
depth 59.
The `ci` rows took 36 s on a 16-core Apple Silicon machine, self-tests included.

The gate writes `scheduled.receipt.md`, with an entry for each scheduled row that passed. An entry is current while
its row, the files its model reads, the pinned `tla-rs` and `refused/gate.txt` have the hashes and the version it
names. The receipt names the pinned `tla-rs`, not the one that ran: `tla-rs --version` names no commit.

## Receipts

`make check-receipts` compares each receipt, exploration file and proof record of this repository with the files it
names, and names what differs and the command that writes it again. It runs no check, needs only Python and reads no
git history. `receipts.tsv` lists the receipts and the explorations, with the `make` targets that write and verify each
and whether a stale one fails a push. Proof records are found in the examples.

| State | A push | The nightly run |
|---|---|---|
| Current | passes | skips it |
| Edited by hand | fails | writes it again |
| Stale: the receipt of a committed crate, or a proof's record | fails | writes it again |
| Stale or missing: the receipt of a crate that is not committed, an exploration, a scheduled row | reports it | writes it |
| `proof/` without a record | reports it | skips it; `make check-proofs` writes the first record |

When nothing is stale, the nightly run ends after the comparison. It commits nothing: it offers each new receipt for
download and names it in the run's summary, and a person commits it. Until then it keeps the receipt in GitHub's
cache and does not repeat the check. A manual run of the workflows can check everything again.

## The errors the checks refuse

A receipt depends on how strict the checks were. The lists in [`refused/`](refused) show it: each line is an error that
the tests plant and a check must refuse. The tests, or the gate itself, fail when a list and the planted errors differ,
or when a check accepts one.

| List | Errors planted in | Named by |
|---|---|---|
| `checks.txt` | the tests of `ultrastate_codegen`, `ultrastate_reads`, `ultrastate_tla` and `ultrastate_sweep` | receipts and explorations |
| `proofs.txt` | [`fixtures/proofs`](fixtures/proofs) | proof records |
| `gate.txt` | the two refusals above | `scheduled.receipt.md` |

Each receipt names the SHA-256 of its list, so a new line makes stale every receipt that names the list. After a new
line in `checks.txt`, generate the check crates again before the receipts: a check crate refuses to write a receipt
under a list other than the one its generator was built with.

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
