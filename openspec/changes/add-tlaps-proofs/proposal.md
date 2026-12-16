## Why

A consensus protocol that chooses two values leaves its cluster in a state no node can repair. The
safety of the Paxos examples rests on Lamport's `Voting`. `tla-rs` checks it, and checks that the
Synod cluster refines it, within bounds: 3 priests, 2 ballots and 2 decrees. Nothing here shows
that either holds for more priests or ballots.

TLAPS, the TLA+ proof system, proves such claims for every cluster size, over the TLA+ files this
repository already checks and generates from.

## What Changes

- **`Voting` proved safe** for every set of acceptors whose quorums pairwise intersect, and every
  ballot and value: its invariant holds in every reachable state, at most one value is chosen, and
  a chosen value stays chosen.
- **The Synod cluster proved to refine `Voting`** for every number of priests, every largest
  ballot and every largest decree. Two written outcomes are then equal in every such cluster.
- **Proofs in modules of their own,** in `proof/` beside `spec/`. No specification changes, so no
  generated crate changes.
- **A proof gate** runs TLAPS over every proof module and fails on an unproved step, on an
  undeclared assumption, or on a cited theorem that nothing proves.
- **`tlapm`, TLAPS's proof manager, pinned** by commit. Only the proof gate needs it: building,
  generating, testing and model checking do not.
- **A decision after the Synod** on whether to prove Multi-Paxos, Viewstamped Replication and Raft.

Work starts after group 9 of `add-tla-generation`, when the specifications are stable.

## Capabilities

### New Capabilities
- `tla_proofs`: what is proved for every cluster size, the assumptions it rests on, where proofs
  live, the pinned TLAPS, and the gate that rechecks them.

### Modified Capabilities
None. The generator, the conformance checks and the receipts keep their requirements.

## Impact

- **New files:** `examples/paxos/paxos_simple/proof/` with its modules and README; the gate in
  `scripts/`, with its tests and fixtures; a `make` target.
- **Dependencies:** `tlapm` and the provers it bundles, for the gate only. No JVM.
- **CI:** a job of its own, run nightly and when a specification or a proof changes.
- **Upkeep:** a change to `Voting`, `SynodPriest` or `SynodCluster` can break a proof, which must
  then be repaired before the gate passes.
- **Unchanged:** the specifications, the generator, the generated crates and their receipts.
