# tla_toolchain Specification

## Purpose
The tools the generator and the checks rest on: `tla-rs` pinned by commit, the gate that compares it with
TLC's recorded results, runs bounded in memory, and the library modules kept in the repository.

## Requirements
### Requirement: tla-rs pinned by commit
The workspace SHALL depend on bbcvc's `tla-rs` as a git dependency pinned to a commit
(`f1f6c668965d` at the start). The commit SHALL change only through the conformance gate. No JVM
SHALL be needed to build, generate or check.

#### Scenario: A fresh clone
- **WHEN** the workspace is built from a fresh clone with network access to the pinned repository
- **THEN** the generator, the oracle and the checks build without a JVM or a local `tla-rs` checkout

### Requirement: The conformance gate
A committed table SHALL record TLC's results for each gated model: the verdict, the distinct and
generated counts, the depth and the counterexample length. The gate covers:
- the 15 models of the evaluation (tlaplus/Examples `efba04f`);
- every specification in this repository.

CI SHALL rerun the gated models against the pinned `tla-rs`, and any difference SHALL fail the
build. The gate SHALL include a fixture whose recorded result is deliberately wrong, which the
gate must refuse. It SHALL also include `tla-rs`'s deadlock check on at least one model.

#### Scenario: The pinned commit agrees
- **WHEN** the gate runs on the pinned commit
- **THEN** every model's verdict, counts, depth and counterexample length equal TLC's recorded results

#### Scenario: The gate refuses its fixture
- **WHEN** the fixture with a wrong recorded count runs
- **THEN** the gate fails and names the model and the differing count

### Requirement: Memory-bounded runs
Every `tla-rs` run started by the workspace's scripts SHALL run under a watchdog that ends it past
a memory cap and reports the cap. Explorations by `ultrastate_sweep` SHALL be bounded by its state
bound. A model's bounds SHALL be sized from the measured cost per state.

#### Scenario: A run past its cap
- **WHEN** a `tla-rs` run exceeds its memory cap
- **THEN** the watchdog ends it, and the script fails, naming the cap and the peak

### Requirement: One model per process
Each spec check and each oracle SHALL run in a process of its own, because `tla-rs` orders
strings for the whole process and loads one model per process.

#### Scenario: Two specs in one test run
- **WHEN** the conformance tests of two examples run in one `cargo test`
- **THEN** each spec is loaded in its own process

### Requirement: Library modules in the repository
The modules a spec imports SHALL be committed beside the spec, each with its source repository,
commit and license named. These include Lamport's `Voting` and `Consensus`, the TLAPS library and
CommunityModules' modules. A check SHALL run from the repository alone.

#### Scenario: Checking from the repository
- **WHEN** `tla-rs` checks `MCSynodCluster` from `spec/config/` with `--library .. --library ../lib`
- **THEN** every imported module resolves from `spec/`, `spec/lib/` or `tla-rs`'s standard modules

