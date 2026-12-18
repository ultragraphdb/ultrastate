## 1. Before any change

- [x] 1.1 Record the plain exploration of the eight generated clusters (states, events, steps, depth, time), the
  tests of `ultrastate_sweep`, and the current receipts of `make check-receipts`
- [x] 1.2 Search UltraState, its generated code, `ultrastate_codegen`'s templates and Longshore for every name of the
  crate they use (design, Context)

## 2. Delete what nobody uses

- [x] 2.1 The actor framework, the link, the registers, `VectorClock`, their tests, the ten examples and `choice`
- [x] 2.2 `Rewrite`, `RewritePlan`, `DenseNatMap`, `HashableHashMap`, `HashableHashSet`, the visitors, the reporters,
  `SequentialConsistencyTester`, `VecOp`, `VecRet`, and their tests
- [x] 2.3 The other tests of the crate pass

## 3. Rewrite the model checker

- [x] 3.1 `Model`, `Property`, `Expectation`, `DiscoveryClassification`, `Representative`
- [x] 3.2 Fingerprints, the run, the pool and a thread's loop: breadth first by levels, depth first by stacks, on
  any number of threads (D3)
- [x] 3.3 `Path`, its replay and the recording of discoveries
- [x] 3.4 `CheckerBuilder`, `Checker` and the assertions
- [x] 3.5 The `eventually` check without fairness, and the entry of the fairness check
- [x] 3.6 Tests of the same behaviour on UltraState's own models in place of the tests that came from stateright; the
  tests named in `conformance/refused/checks.txt` keep their names

## 4. Rewrite the testers

- [x] 4.1 `SequentialSpec`, `ConsistencyTester` and `LinearizabilityTester`, with tests for each scenario of the
  requirement

## 5. Licence and documentation

- [x] 5.1 Keep `LICENSE-stateright` and `license = "Apache-2.0 AND MIT"`; each rewritten file drops the ported
  notice and names the stateright design it follows in one doc line; a file still derived keeps its notice (D4)
- [x] 5.2 The crate's README says what the crate is and gains *Acknowledgements*; `lib.rs` gains the same paragraph;
  `openspec/config.yaml` no longer calls the crate a port
- [ ] 5.3 Name for the session that edits them the lines of the root `README.md` and of `book/` that call the crate a
  port
- [x] 5.4 `crates/ultrastate_sim` takes the workspace's `rust-version`

## 6. Sameness

- [ ] 6.1 The eight plain explorations reach the counts of 1.1, in no more time
- [ ] 6.2 `cargo test --workspace`, clippy with `-D warnings`, `cargo doc` without warnings, the licence headers,
  and `make check-receipts` with the receipts of 1.1 current
- [ ] 6.3 A scratch copy of Longshore, patched to this working copy, builds; the tests of `longshore_mailbox` and
  `longshore_s3` build
- [ ] 6.4 Mutation testing of the rewritten modules; equivalent mutants listed with their measurement
