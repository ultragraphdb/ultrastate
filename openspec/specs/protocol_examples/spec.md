# protocol_examples Specification

## Purpose
How each example protocol is taken from its paper through its specification to its generated crate, with
departures from the paper listed and the paper's claims checked.
## Requirements
### Requirement: Each protocol followed from its paper
Each protocol SHALL be an example under `examples/`, followed from the publication to the Rust:
- `paper/` holds the publication, the sections in scope, the claims, the state kept across a
  crash, the deliberate bug, and every departure from the paper with its reason;
- `spec/` holds the protocol spec or a reference to the published one, the node spec, the
  cluster spec, and the library modules in `lib/`; `spec/config/` holds the models, each a module
  and its configuration;
- `out/` holds the generated crates, `out/<name>/` and its check crate, and their receipt,
  `out/<name>.receipt.md`;
- `config.path` names these folders.

A departure not listed SHALL be a defect of the model.

#### Scenario: Single-decree Paxos
- **WHEN** `examples/paxos/paxos_single` is complete
- **THEN** its `paper/README.md` lists the sections in scope, the claims and every departure; its `spec/` checks from the repository alone; and its `out/paxos_single/` crate passes the conformance checks

### Requirement: The paper's claims checked
Each example's claims SHALL be stated as properties of the cluster spec. They SHALL be proved by
TLAPS where a proof exists, and otherwise model-checked by `tla-rs` within stated bounds. The
cluster spec SHALL refine the published protocol spec where one exists, through a written
refinement mapping. The paper's deliberate bug SHALL break a claim or the refinement.

#### Scenario: The Synod claims
- **WHEN** `tla-rs` checks `MCSynodCluster` with 3 priests, ballots 0–1 and decrees 0–1
- **THEN** `TypeOK`, Consistent, OutcomeChosen and the refinement of `Voting` hold over 3,085,868 states

#### Scenario: The Synod bug breaks refinement
- **WHEN** the cluster is checked with `Buggy = TRUE`
- **THEN** the refinement of `Voting` fails with a counterexample in which a priest votes below his promise

### Requirement: The order of the examples
The examples SHALL be built in this order:
1. single-decree Paxos (*The Part-Time Parliament*, appendix A1 with A2's Forget);
2. Multi-Paxos (its §3.1–§3.2);
3. Viewstamped Replication (*Viewstamped Replication Revisited*, §4);
4. Raft (*In Search of an Understandable Consensus Algorithm*, extended, §5).

Each starts only after the one before it passes its conformance checks.

#### Scenario: Multi-Paxos waits
- **WHEN** single-decree Paxos has not passed its conformance checks
- **THEN** no generated crate exists under `examples/paxos/paxos_multi/out/`

### Requirement: CI budgets
Each example's default run SHALL finish within ten minutes on a GitHub-hosted runner, all its
sizes included, the examples in parallel jobs. The library's own checks SHALL finish within three
minutes. Larger bounds SHALL run on a schedule.

#### Scenario: Single-decree Paxos in CI
- **WHEN** the example's default run executes on CI
- **THEN** generation, step agreement on every reachable pair and the successor-set check on the first 300,000 states finish within ten minutes

#### Scenario: Single-decree Paxos on the schedule
- **WHEN** the nightly run executes
- **THEN** it reproduces the committed receipt, with the successor sets of every reachable state compared, and the receipt of the crates generated with decrees 0–2, each with its bug control

### Requirement: Specifications beside Raft's core
Raft's duplicate requests, safe reads and handover SHALL each be an example of their own under `examples/raft/`,
beside the core in `examples/raft/raft_core`. Their READMEs SHALL state what each relies on the core for, and what the
calling program must pass on from the core, and when.

#### Scenario: A handover that outlives its term
- **WHEN** `tla-rs` checks `MCRaftTransferClusterBuggy`
- **THEN** `EndsWithItsTerm` fails

#### Scenario: A read without a majority
- **WHEN** `tla-rs` checks `MCRaftReadsClusterBuggy`
- **THEN** `MajorityWasStillThere` fails

#### Scenario: A snapshot without the table of clients
- **WHEN** `tla-rs` checks `MCRaftSessionsClusterBuggy`
- **THEN** `RunsOnce` fails

