# The Synod specification

- `SynodPriest.tla`: one priest of the Synod's basic protocol, written in
  TLA-core. `Step(s, e)` takes the priest's state and an event to his next
  state and the messages he sends.
- `SynodCluster.tla`: `N` priests and the network between them, which
  loses, duplicates and reorders messages; a crash is the priest's
  `Forget`. The cluster refines Lamport's `Voting` (`VotingSpec`).
- [`config`](config): the models, each a module and its configuration.
- `MCSynodCluster.tla` and `.cfg`: the model checked, with 3 priests,
  ballots 0–1 and decrees 0–1. `Buggy = TRUE` lets a priest vote in a
  ballot below the one he promised; the check then finds the refinement of
  `Voting` violated.
- `MCSynodClusterBuggy.tla` and `.cfg`: the same model with `Buggy = TRUE`.
  `make check-synod-bug` generates the priest from it and holds him to
  `MCSynodCluster.cfg`; step agreement and the successor sets must both
  fail.
- `MCSynodClusterLarger.tla` and `.cfg`: the same model with a third
  decree, 5,152,404 states, and `MCSynodClusterLargerBuggy.tla` and
  `.cfg`, its bug control. `make receipt-synod-larger` checks crates
  generated from them and writes their receipt; the nightly run does so
  when that receipt is stale.
- `MCSynodClusterB3.tla` and `.cfg`: one behaviour of the cluster, with
  ballots 0–2, taken step by step from a script of 38 steps. `TypeOK` and
  `Consistent` hold in its 39 states, and the last violates `B3AsStated`,
  the paper's B3 with a ballot's quorum the set `Q` of Start Polling
  ([`../paper/README.md`](../paper/README.md)). The conformance gate runs
  it on every push.
- [`lib`](lib): the modules imported, with their sources.

Checked with `tla-rs` at commit `f1f6c66`, from `config/`:

```sh
tla-rs MCSynodCluster.tla -config MCSynodCluster.cfg --library .. --library ../lib -workers 8
```

The model has 3,085,868 distinct states, reached at depth 59. The check
holds `TypeOK`, `Consistent` and `OutcomeChosen`, and the refinement of
`Voting`. It took 7 min 37 s and at most 1.23 GB on 8 workers (6 min 38 s and
992 MB with `lib` alone, 2026-12-13);
`../../../../openspec/notes/archive/2026-12-11-checker-evaluation-data.md` has the runs.
