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
- `out/` holds the generated crates, `out/<name>/` and its check crate, their receipt,
  `out/<name>.receipt.md`, and the file of each nightly exploration, `out/<name>.exploration.md`;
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
Each example's default run SHALL finish within ten minutes on a GitHub-hosted runner, all its sizes included,
the examples in parallel jobs, and SHALL compare the example's crates with a fresh generation. The library's
own checks SHALL finish within three minutes. Larger bounds SHALL run on a schedule, when their receipt is not
current, or on demand. Each push SHALL compare every receipt and proof record with the files it names.

#### Scenario: Single-decree Paxos in CI
- **WHEN** the example's default run executes on CI
- **THEN** generation, step agreement on every reachable pair and the successor-set check on the first 300,000 states finish within ten minutes

#### Scenario: Single-decree Paxos on demand
- **WHEN** someone starts the full run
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

### Requirement: A receipt for every exploration
An exploration of a further model that the nightly run makes SHALL write `out/<name>.exploration.md` after it passes,
and SHALL write nothing after it fails. An exploration that each push makes SHALL write no such file. The file SHALL
name:
- the model, the states explored, and the claims that held, or the claim the model had to violate;
- that `tla-rs` did not search the model, and that the successor sets were not compared;
- the pairs on which `step` was compared with `Step`, or that none were and the obligations were not checked;
- the SHA-256 of the configuration, of each module and of the core, the `tla-rs` version, and the SHA-256 of
  `conformance/refused/checks.txt`;
- in its last line, the SHA-256 of every byte above that line.

`make check-receipts` SHALL compare it as it compares the receipt of a crate that is not committed.

#### Scenario: Two terms of Raft
- **WHEN** `make check-raft-terms` passes
- **THEN** it writes `examples/raft/raft_core/out/raft_terms.exploration.md`

#### Scenario: A model that must fail
- **WHEN** `make check-vsr-paper` finds `CommittedSurvives` violated
- **THEN** the file it writes names `CommittedSurvives` as the claim the model violates, and says that `step` was not
  compared with `Step`

#### Scenario: An exploration on each push
- **WHEN** `make check-election-bug` passes
- **THEN** it writes no file under `out/`

### Requirement: A nightly run checks only what is stale
A nightly run SHALL first compare every receipt with the files it names, and SHALL then run the checks of those that
are missing or not current, and no others, and write their receipts. An example whose proof has no record is the one
exception: the run SHALL NOT prove it. When nothing is left to check it SHALL end without installing a toolchain,
building or checking. A manual run SHALL be able to check everything again.

The run SHALL NOT change the repository. It SHALL offer each receipt it writes for download and name it. It SHALL NOT
repeat a check that passed on an earlier night while it still holds that night's receipt and the receipt is current.

#### Scenario: A night without a change
- **WHEN** the nightly run starts and every receipt is current
- **THEN** it ends after the comparison

#### Scenario: One model changed
- **WHEN** `MCRaftClusterTerms1.cfg` changed since its receipt was written
- **THEN** the nightly run checks that model and no other

#### Scenario: A receipt not yet committed
- **WHEN** a nightly run wrote a receipt, nobody committed it, and nothing changed since
- **THEN** the next nightly run does not check that model again

#### Scenario: A check that fails
- **WHEN** a nightly check fails
- **THEN** it writes no receipt, the run fails, and the next night checks it again

### Requirement: The READMEs say that comments count
The README of each example SHALL say that its receipts name the SHA-256 of whole files, comments included, so that any
change to a file of the specification calls for generating its crates and running its checks again, and SHALL name the
command that finds them.

#### Scenario: A reader corrects a comment
- **WHEN** a reader looks up whether a changed comment makes the receipts stale
- **THEN** the example's README says that it does, and names `make check-receipts`

### Requirement: Raft's histories hold the leaders' logs
`RaftCluster` SHALL keep a history `leaderLog` that holds, for each term, every entry its leader's log has held while it
led, and SHALL compute no history from the network. Whether an entry is committed SHALL be an operator of `leaderLog` and
the network: an entry is committed in a term once a majority, the leader included, holds an entry of that term at or above
it in the leader's log, whether or not the leader learns of it.

Every exploration of a generated Raft cluster SHALL evaluate `ElectionSafety`, `LogMatching`, `LeaderCompleteness`,
`AppliedCommitted` and `StateMachineSafety`, and SHALL fail when the crate lacks one of them.

#### Scenario: A leader that never learns
- **WHEN** a majority acknowledges an entry and its leader restarts before it takes the last acknowledgement
- **THEN** the entry is committed, and `LeaderCompleteness` requires it of every later leader

#### Scenario: The states of the committed model
- **WHEN** the generated cluster of `MCRaftCluster` is explored
- **THEN** it reaches 403,101 states, and the five claims hold in each

#### Scenario: An entry of an earlier term committed by counting
- **WHEN** a copy of the server without the rule of §5.4.2 is explored in `MCRaftClusterTerms1`
- **THEN** `AppliedCommitted` is violated

#### Scenario: A claim the generator does not translate
- **WHEN** a claim is worded so that the generated crate lacks its predicate
- **THEN** the exploration fails and names the claim

### Requirement: Raft over two terms with logs of two entries
Each push SHALL explore `MCRaftClusterTerms` by the covering search, for `ElectionSafety`, `LogMatching`,
`LeaderCompleteness` and `StateMachineSafety`. The README SHALL say that `AppliedCommitted` is not covered there, and that
the result is neither a full exploration nor a proof. The search SHALL be compared with the full exploration on
`MCRaftCluster` and `MCRaftClusterTerms1`.

#### Scenario: The four claims
- **WHEN** the search runs on `MCRaftClusterTerms`
- **THEN** it completes, reports the four claims as covered, and names `AppliedCommitted` as not covered

#### Scenario: The deliberate bug
- **WHEN** the search runs on `MCRaftClusterBuggy`, which has the same bounds
- **THEN** it reports `LeaderCompleteness` violated, with a path

#### Scenario: A declaration that is wrong
- **WHEN** the control leaves out the history `applied`
- **THEN** the comparison with the full exploration fails

