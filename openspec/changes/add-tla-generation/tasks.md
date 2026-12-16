Each group ends with a review of its own diff, with the findings fixed before the next group
starts. Every new gate gets a deliberate fixture it must refuse. Groups 1–4 can proceed in
parallel; group 5 needs groups 2–4; group 7 needs groups 5 and 6; group 9 needs groups 7 and 8. Tasks
already done in the spike or in `ultrastate_sweep` are checked.

## 0. Done before this change

- [x] 0.1 The Synod priest, cluster and model in `examples/paxos/paxos_single/spec/`, with Lamport's `Voting` refined
  and the library modules vendored; `tla-rs` checks 3,085,868 states from the repository alone
- [x] 0.2 `tla-rs` measured against TLC on 15 models; chosen as checker, front end and oracle (D2–D5)
- [x] 0.3 Spike: obligations over the fields each arm reads, with operators abstracted by their results
- [x] 0.4 Spike: `gen2` generates `paxos_single` (`no_std`, no `unsafe`, no implicit panic, private fields,
  `--multiple_out_files`, `--folder_out_name`, hashed headers); the harness shows equal successor sets on all
  reachable states and catches both bug controls
- [x] 0.5 `make check-generated` (`scripts/check-generated.py`): hash check always, regeneration with
  `ULTRASTATE_GENERATOR`
- [x] 0.6 `ultrastate_sweep`: `eventually` checked on cycles (lassos with `Path::loop_start`), the three-state oracle
  in the tests, distinct-state receipts
- [x] 0.7 `ultrastate_sweep`: level-synchronous BFS, so depth and first counterexample are deterministic

## 1. The pinned tool and the conformance gate

- [x] 1.1 Add `tla-rs` as a workspace git dependency pinned to `f1f6c668965d`, used only by `ultrastate_tla`
- [x] 1.2 A memory watchdog for `tla-rs` runs (`scripts/`), ending a run past its cap and reporting cap and peak;
  tested with a model that exceeds a small cap
- [x] 1.3 Record TLC's results (verdict, distinct and generated counts, depth, counterexample length) for the 15
  evaluated models and the Synod cluster in a committed table, with each model's source and commit
- [x] 1.4 The gate: rerun every recorded model against the pinned `tla-rs` under the watchdog and compare; a fixture
  with a wrong recorded count must fail it
- [x] 1.5 Add a deadlock-checking model to the gate, recorded from TLC
- [x] 1.6 CI job for the gate within the library's three-minute budget; larger models on a schedule
- [x] 1.7 Review of group 1

## 2. `ultrastate_tla`: loading and the `TLA-core` subset

- [x] 2.1 Create the crate (errors, types, traits per the repository's structure) with a loader over `tla-rs`
  (`load`, `bind_model`) that takes a spec folder, its `lib/`, and a model config with its root module
- [x] 2.2 One process per model: a guard that refuses a second model load in a process, with a test
- [x] 2.3 Typing: `Node`, `Event`, `Message` and every domain read from the resolved tree, each with its bounds and its
  sentinel; tested on `SynodPriest.tla`
- [x] 2.4 The subset checker: refuse unbounded domains, duplicate tags, primed variables, `ENABLED`, temporal
  operators, recursion and unbounded quantifiers, naming construct and location; one fixture module per refusal
- [x] 2.5 The cluster subset: `net` over the finite `Message` set, crash as an event, history variables; accept
  `SynodCluster.tla`
- [x] 2.6 Review of group 2

## 3. `ultrastate_tla`: obligations

- [x] 3.1 The read set of each arm, following operator calls; the completeness check by random nodes with unread
  fields changed
- [x] 3.2 The per-arm check over the read fields: evaluates, stays in `Node`, outbox within capacity and in `Message`
- [x] 3.3 Abstraction of `s`-only operator calls by their result sets, a rewrite of a cloned tree, the budget, and the
  joint confirmation of an abstracted failure
- [x] 3.4 Tag coverage of the arms
- [x] 3.5 The spike's mutants as fixtures: the removed `lastTried` guard, `MaxVoteDec` without its no-ballot case,
  `MaxVoteDec(s) + 1` as the decree; each must fail with arm, state and event named
- [x] 3.6 The Synod priest's obligations at 5 priests, ballots 0–3, decrees 0–2 within 60 s and a memory bound
- [x] 3.7 Review of group 3

## 4. `ultrastate_codegen`: the printer

- [x] 4.1 Create the crate and the `gen` binary with the spike's flags (`--multiple_out_files`,
  `--folder_out_name=<name>`) and the model config as input
- [x] 4.2 Types: records as structs with private fields and getters, tagged unions as enums with unit variants,
  bitsets, fixed arrays, sequences with a length, sentinels; tests per construct
- [x] 4.3 Integer sizing: the storage type from the domains and intermediates by interval arithmetic; `rem_euclid`;
  the `at`, `get_mut`, `narrow` and `witness` helpers with `debug_assert!` fallbacks
- [x] 4.4 Expressions and the step: `IF`, `CASE`, `LET`, `EXCEPT`, bounded quantifiers, set operations, `CHOOSE` as
  least or greatest; per-function fresh names; hoisting of repeated calls; a `LET` definition used twice or
  more, one use evaluated whenever its `IN` body is, computed once there
- [x] 4.5 The printer's checks against the source semantics: every arithmetic and comparison construct over every
  value of its operand domains up to 16 bits, in the dev and release profiles, against `tla-rs`
- [x] 4.6 Layout: single file and one module per type and arm, with precise imports and re-exports; equal public APIs
  in both layouts
- [x] 4.7 Provenance header (license, time, generator, `tla-rs` commit, source and commit, model, command, content
  hash); value lists in the Rust type's order; each item names its definition and line
- [x] 4.8 Publishing through a staging folder: unchanged files untouched, hand edits replaced, stale files removed,
  foreign files stop the run; tests for each
- [x] 4.9 The release-object panic check, with the fixture that indexes by a plain integer
- [x] 4.10 Regenerate `paxos_single` with `gen`: the code below every header equals the spike's output, and
  `make check-generated` passes with `ULTRASTATE_GENERATOR` set to `gen`
- [x] 4.11 Review of group 4

## 5. Conformance: the generated cluster held to its spec

- [x] 5.1 Generate the cluster from `SynodCluster.tla` (D9) into `out/paxos_single/` beside the priest
- [x] 5.2 Generate `out/paxos_single_check/` (D13): α per type, the `ultrastate_sweep` model of the cluster, and the
  check binaries
- [x] 5.3 α: equality with `InitNode` and injectivity over every value of each type with a domain of at most 2¹⁶
- [x] 5.4 Step agreement through `ultrastate_tla`'s oracle on every distinct reachable pair and on the obligations'
  states, failing on fewer pairs checked than applied
- [x] 5.5 Equal successor sets against the cluster spec's `Next`, compared by `tla-rs`'s equality, naming the state
  and the side with the extra successor
- [x] 5.6 The bug control: generate the priest with `Buggy = TRUE` and hold it to the spec with `Buggy = FALSE`; both
  checks must fail
- [x] 5.7 Scripted runs: one ballot end to end, and a second ballot keeping the decree
- [x] 5.8 The receipt, written by the checks: claims and how each is established, bounds, counts, disagreements, and
  commits
- [x] 5.9 Review of group 5

## 6. `ultrastate_sweep`: fairness

- [x] 6.1 A fairness declaration on `Model` (weakly and strongly fair actions), additive, with existing results
  unchanged when none is declared
- [x] 6.2 Tarjan's strongly connected components over the states where `P` is false, replacing the back-edge test
  under fairness, with enabledness counted over all successors
- [x] 6.3 Weak fairness; strong fairness by removal and decomposition
- [x] 6.4 The "no fair behaviour" outcome
- [x] 6.5 The three-state oracle extended with fairness assignments against a reference that enumerates fair lassos
- [x] 6.6 Review of group 6

## 7. Single-decree Paxos end to end

- [x] 7.1 The paper's traceability table: each section in scope to its spec definitions and generated items, and each
  claim to its section, in both directions
- [x] 7.2 CI job for the example: generation, `make check-generated` with `gen`, step agreement, successor sets, the
  bug control and the scripted runs within ten minutes
- [x] 7.3 The scheduled run at larger bounds, with the bounds and results on the receipt
- [x] 7.4 Update `examples/paxos/paxos_single/out/README.md`, the design note's status, and retire `spike/` once
  group 4's regeneration matches
- [x] 7.5 Review of group 7
  - [x] 7.5.1 TLC's results for the Synod's bug, Multi-Paxos and Raft in the conformance gate; Viewstamped
    Replication's come with 9.2

## 8. The generator gaps the three protocols met

- [x] 8.4 Decide D11 (directives) and D14 (per-field widths) from what these examples needed:
  no directives, one storage type, and D17-D20 for the gaps the three specs met
- [x] 8.5 The network index over every finite message type (D17); the Synod crates regenerate
  unchanged
- [x] 8.6 Set maps (D18), and an integer parameter typed by its arguments' range
- [x] 8.7 `NodeOut` typed from the spec's text (D19) and `--obligation_budget` (D20), both
  recorded in the headers and the receipt
- [x] 8.8 Review of 8.5-8.7

## 9. Multi-Paxos, Viewstamped Replication, Raft, and the final checks

- [ ] 9.1 Multi-Paxos (`examples/paxos/paxos_multi`): paper scope and departures, node and cluster specs, claims,
  generation and conformance. Left: the receipt, and `tla-rs` on `MCParliamentClusterBallots`
- [ ] 9.2 Viewstamped Replication (`examples/vsr`): the same, with its recovery nonce fresh by assumption.
  Left: both receipts, and TLC's results in the gate
- [ ] 9.3 Raft (`examples/raft`): the same, with Figure 3's properties. Left: the receipt, and
  TLC's result for `MCRaftClusterValues` in the gate
- [x] 9.4 Review of group 9
- [ ] 9.5 The final checks: `make format && make fix`, `make build`, `make test`
