## Why

`ultrastate_sweep` began as a port of stateright 0.31, one of the projects UltraState is built on. No crate depends on
stateright any more, yet 117 of the crate's 184 source files, about 7,800 of 12,700 lines, are still its ported code.
Most of that code serves nobody: the actor framework, its networks and registers, the reporters and the visitors. The
rest is the model checker that every generated check crate runs. The crate should run on UltraState's own
implementation: what nobody uses goes, and the rest is written anew to the same contract. Stateright keeps its credit:
the design and the API that stay are its, and its licence and an acknowledgement stay with the crate.

## What Changes

- **BREAKING (inside the crate only): the unused parts go.** The actor framework (`Actor`, `ActorModel`, `Network`,
  `LossyNetwork`, `Envelope`, `Timers`, `RandomChoices`, `Out`, `Command`, `Id`, the ordered reliable link `Orl*`,
  the register actors `Register*` and `WORegister*`, `VectorClock`, `majority`, `model_peers`, `model_timeout`,
  `peer_ids`, `is_no_op`), the identifier rewriting for symmetric actors (`Rewrite`, `RewritePlan`, `DenseNatMap`,
  `HashableHashMap`, `HashableHashSet`), the visitors (`CheckerVisitor`, `NoVisitor`, `PathRecorder`,
  `StateRecorder`), the reporters (`Reporter`, `WriteReporter`, `ReportDiscovery`, `Checker::report`),
  `SequentialConsistencyTester`, `VecOp`, `VecRet`, the ten stateright examples, their tests, and the dependency
  `choice`. Nothing outside the crate names any of them.
- **The rest is rewritten to the same contract:** the `Model` trait, properties, the checker and its builder, the
  breadth- and depth-first search on several threads, fingerprints, symmetry by `Representative`, paths and their
  replay, discoveries and the assertions on them, the `eventually` check without fairness, the entry of the fairness
  check, `SequentialSpec`, `ConsistencyTester` and `LinearizabilityTester`. Names, signatures and results stay.
- **Kept as it is:** the explorer of a world of real code, which comes from Longshore and is UltraState's already,
  and the parts written here (fairness, receipts, bounds, errors, the observer of expansions).
- **Attribution stays.** `LICENSE-stateright` and the licence `Apache-2.0 AND MIT` stay. A file written anew drops the
  ported file's notice and names, in one doc line, the stateright design it follows; a file still derived from
  stateright keeps its notice. The crate's README and `lib.rs` gain an acknowledgement of stateright.
- `crates/ultrastate_sim` takes the workspace's `rust-version`, 1.90, as decided for UltraState and Longshore.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `ultrastate_sweep`: two requirements are added. The crate runs on its own implementation with stateright credited,
  and its linearizability tester, on which Longshore's tests rely, gets a requirement of its own. The requirements on
  runs, bounds, liveness, fairness and the observer stay as they are.

## Impact

- **Deleted:** about 7,700 lines of source and examples, and the tests that only they had.
- **Rewritten:** about 2,700 lines of source and 1,500 of tests, in `ultrastate_sweep` alone.
- **Generated code:** unchanged and not generated again. The check crates and the templates of `ultrastate_codegen`
  use `Model`, `Property::always`, `CheckerBuilder` (`new`, `threads`, `max_states`, `observer`, `spawn_bfs`),
  `Checker` (`join`, `outcome`, `receipt`, `discoveries`), `Receipt`, `SweepError`, `ExpansionObserver` and
  `NoObserver`. Each keeps its name, signature and meaning.
- **Longshore:** uses `Model`, `Property`, `SequentialSpec`, `ConsistencyTester`, `LinearizabilityTester` and the
  explorer; each keeps its API, so Longshore builds unchanged.
- **Receipts:** unchanged; `make check-receipts` lists the same current receipts. The plain explorations of the
  generated clusters reach the same counts.
- **Dependencies:** `choice` goes; `ahash` and `dashmap` stay.
- **Licence:** unchanged, `Apache-2.0 AND MIT`, with `LICENSE-stateright`.
