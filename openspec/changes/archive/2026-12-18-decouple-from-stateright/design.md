## Context

`ultrastate_sweep` has two engines. The model checker holds each state as a value; every generated check crate runs it,
and Longshore runs it on small reference models. The world explorer steps real code in place; it came from Longshore's
`longshore_explore` and carries no stateright code. Around the model checker sits what stateright shipped beside it:
an actor framework, networks, registers, reporters and visitors, used by nothing but the crate's own tests and
examples.

The users, measured by searching every crate of UltraState, its generated code, `ultrastate_codegen`'s templates and
Longshore:

- **Generated check crates and the templates:** `Model`, `Property::always`, `CheckerBuilder` (`new`, `threads`,
  `max_states`, `observer`, `spawn_bfs`), `Checker` (`join`, `outcome`, `receipt`, `discoveries`), `Receipt`,
  `SweepError`, `ExpansionObserver`, `NoObserver`.
- **Longshore's tests of three crates:** `Model`, `Property` (`always`, `sometimes`), `Checker` (`receipt`,
  `assert_properties`, `discovery`), `SequentialSpec`, `ConsistencyTester`, `LinearizabilityTester`.
- **Longshore's explorations:** the world explorer: `Scenario`, `Bounds`, `Seen`, `Stepped`, `Arena`, `explore*`,
  `replay`, `ExploreReport`, `ExploreError`, `Digester`, `Chooser`, `Kind`.

Generated code may not change and is not generated again, so the first two rows fix the contract.

## Goals / Non-Goals

**Goals:**
- No dependency on stateright and no code ported from it: every part kept is UltraState's own implementation.
- Stateright's credit kept: its licence file, the crate's licence `Apache-2.0 AND MIT`, an acknowledgement in the README
  and in `lib.rs`, and a line in each rewritten module naming the stateright design it follows.
- The same API for every user above, and the same results: counts, discoveries, shortest paths.

**Non-Goals:**
- A faster checker. The rewrite must not be slower on the examples, and need not be faster.
- Changes to the world explorer, to fairness, or to the generated code.
- The text of the root `README.md` and of `book/`, which another session edits. Where they mention stateright, the
  task list names the lines for that session.

## Decisions

### D1. What goes

Nobody outside the crate uses these, and with the actor framework gone nothing inside does either.

| Part | Why it can go |
|---|---|
| The actor framework (`Actor`, `ActorModel`, `Network`, `Envelope`, `Timers`, `Out`, `Id`, …) | No user |
| The link `Orl*`, the registers `Register*` and `WORegister*`, `VectorClock` | Built on the actor framework |
| `Rewrite`, `RewritePlan`, `DenseNatMap`, `HashableHashMap`, `HashableHashSet` | Rewrite actors' ids for symmetry |
| `CheckerVisitor`, `NoVisitor`, `PathRecorder`, `StateRecorder` | `ExpansionObserver` replaces them |
| `Reporter`, `WriteReporter`, `ReportDiscovery`, `Checker::report` | A `Receipt` and the outcome say it |
| `SequentialConsistencyTester`, `VecOp`, `VecRet` | No user; Longshore tests linearizability |
| The ten examples and their tests; the dependency `choice` | stateright's; `choice` served the actors |

A model under symmetry writes its own `Representative`, as it did before for anything but actors.

### D2. What stays as it is

The world explorer and the arena; fairness (`Fairness`, `Strength`, the graph, its components and lassos); `Receipt`,
`Bound`, `Bounds`, `SweepError`, `ExploreError`; `ExpansionObserver` and `NoObserver`. They carry no notice. The
fairness modules change only where they read the run's shared state.

### D3. What is rewritten, and how

Each part is written anew from its contract: the API, the documentation of what it does, and the tests. The port is
not copied and renamed.

- **Model and properties.** `Model`, `Property`, `Expectation`, `DiscoveryClassification`: the same trait methods and
  constructors, with their defaults (`next_steps`, `next_states`, `property`, `fairness`, `within_boundary`,
  `checker`).
- **The run.** One value shared by the threads: the model, its properties and fairness, the plan (order, symmetry,
  bounds, threads), the set of fingerprints generated, the fingerprints cut off at the depth bound, one slot per
  property for its first discovery, the counters and the first error. A discovery slot is written once, so a thread
  asks whether a property is still open without taking a lock.
- **Fingerprints.** A state's key is a 64-bit hash with fixed seeds of the state, or of its representative under
  symmetry. Keys live in a concurrent set whose hasher passes the key through, as it is a hash already.
- **The pool.** Threads share work through one pool guarded by a mutex: batches to take now, batches of the next level,
  the number of threads waiting, and how the run ended. A thread with work left gives part of it to the pool when
  another waits; a waiting count kept beside the mutex spares the lock when nobody waits. Breadth first, the pool
  offers the next level only when every thread has finished the current one, so each state is first generated from a
  parent nearest the initial states, on any number of threads. Depth first, there are no levels. When the last thread
  runs dry, the run is complete.
- **A thread.** Takes a batch, visits states in blocks, and between blocks looks at the clock and at whether the run
  ended. To visit a state: count it unless the state bound is reached, raise the depth, test each open `always` and
  `sometimes` property, then expand it, or, at the depth bound, note the keys of its next states. To expand: ask the
  actions, show them to the observer, and count each as an event and each with a next state within the boundary as a
  step; a next state whose key is new joins the frontier.
- **Order.** On one thread the order is fixed: breadth first visits each level in the order it was generated, the
  initial states in their order; depth first takes the state generated last. Stateright's port visited the initial
  states last first; the shortest paths stay shortest.
- **Paths.** A frontier entry holds its path as a shared chain of indices, an initial state's and then one per action,
  so that a depth-first frontier holds no copy of each path. A discovery replays its indices through the model and
  must reach the fingerprint the run reached; otherwise the run fails with `SweepError::Replay`. `Path` keeps its
  methods: `from_action_indices`, `from_actions`, `encode`, `loop_start`, `Display`.
- **Checker and builder.** `CheckerBuilder<M, O = NoObserver>` with `new`, `threads`, `max_states`, `max_depth`,
  `timeout`, `symmetry`, `symmetry_fn`, `observer`, `spawn_bfs`, `spawn_dfs`. `Checker` with `join`, `is_done`,
  `model`, `receipt`, `outcome`, `discoveries`, `discovery`, `discovery_classification` and the four assertions.
  Dropping a run that was not joined stops it; a panic on a thread fails the outcome.
- **`eventually` without fairness.** After the search, one thread searches depth first through the generated states
  where the property does not hold, from each initial state in order and each action in order. An action back to a
  state on the current path closes a loop; a state with no step within the boundary is terminal. Either ends the
  search with a counterexample.
- **Fairness entry.** The function that builds the graph and asks for a fair lasso per property is written anew
  around the run; the graph, components, parts and lassos stay.
- **Testers.** `SequentialSpec` and `ConsistencyTester` keep their methods. `LinearizabilityTester` records each call
  with the moment it was invoked and the moment it returned, on one clock. Its search places, one at a time, a call
  that no unplaced completed call returned before; a completed call must give its return on the reference, a call in
  flight takes the reference's return or is left out. It succeeds once every completed call is placed.

### D4. Licence

Stateright is one of the projects UltraState is built on, and its credit stays. `LICENSE-stateright` and the licence
`Apache-2.0 AND MIT` stay. A file written anew drops the notice of the ported file it replaces and keeps one doc line
naming the stateright design it follows, for example: "The checker's design follows stateright's `Checker`". The API
that stays (`Model`, `Property`, `Checker`, `CheckerBuilder`, the consistency tester) is stateright's design, and the
module docs say so. A file whose code is still derived from stateright keeps its notice. The crate's README gets a
section *Acknowledgements* and `lib.rs` a paragraph: stateright 0.31, Jonathan Nadal and the contributors, what
UltraState took from it, and where its licence is. `openspec/config.yaml` stops calling the crate a port.

### D5. Sameness, shown in steps

| Step | What has to stay the same |
|---|---|
| Before any change | Recorded: the eight clusters' plain explorations, the tests, the 13 current receipts |
| 1. Delete the unused parts | The other tests of the crate pass unchanged |
| 2. Rewrite | The eight counts, the tests, the 13 receipts; Longshore and its history tests build |
| 3. Mutation testing | Each surviving mutant of the rewritten modules killed, or listed with its measurement |

Recorded before the change at `08211ff`, plain mode, release build, 16 threads:

| Cluster | States | Events | Steps | Depth | Seconds |
|---|---:|---:|---:|---:|---:|
| election | 16,415 | 346,071 | 144,168 | 15 | 0.010 |
| raft_transfer | 59,535 | 1,561,194 | 793,638 | 22 | 0.036 |
| raft_reads | 79,507 | 2,118,954 | 1,109,916 | 24 | 0.048 |
| raft | 403,101 | 11,437,587 | 3,310,119 | 24 | 0.162 |
| raft_sessions | 1,105,900 | 17,685,812 | 8,322,216 | 23 | 0.270 |
| paxos_multi | 3,058,495 | 158,409,487 | 16,442,032 | 35 | 1.150 |
| paxos_single | 3,085,868 | 337,715,382 | 15,662,381 | 58 | 0.838 |
| vsr | 18,182,118 | 787,608,946 | 63,833,573 | 40 | 4.487 |

The crate's tests: 394 passed, 11 ignored. `make check-receipts`: 13 of 19 receipts current.

After the rewrite (`96dd13d`), the same runs reach the same states, events, steps and depth in each cluster. The
seconds, three runs each on a machine shared with other work, were election 0.005, raft_transfer 0.014, raft_reads
0.024, raft 0.11 to 0.37, raft_sessions 0.18 to 1.27, paxos_multi 1.1 to 2.9, paxos_single 0.77 to 0.83 and vsr 2.4
to 4.2: within the spread of the machine. `make check-receipts`: 13 of 19 receipts current, as before. `cargo doc`
with `-D warnings` passes for every crate but the generated `paxos_single_scripted`, whose docs link to a private
item; that crate is generated, and is not regenerated here.

Tests that came from stateright are replaced by tests of the same behaviour on UltraState's own models. Tests named in
`conformance/refused/checks.txt` keep their names, as the list is hashed into receipts.

## What is shown, and how

| Statement | How |
|---|---|
| No ported stateright code is left | By construction, each file written anew; checked by a search for the notice |
| Stateright is credited | Checked: the licence file, the manifest's licence, the README and `lib.rs` |
| The checker reaches the same counts | Checked on the eight generated clusters and the crate's tests; not proved |
| Breadth first finds shortest paths on any number of threads | By construction (levels); checked by tests |
| The tester decides linearizability | Checked on histories with known answers; the search's argument is trusted |
| Fingerprints do not collide | Trusted, as before; equal counts in the receipts rule out a collision there |

## Critical review

Against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Finding | Met in |
|---|---|---|
| Purpose | Our own implementation, stateright credited, nothing its users need lost | Goals |
| Question | Which parts are used, and can the rest be written anew to the same contract? | Context, D1 |
| Information | Users measured by search in UltraState, its generated code, its templates and Longshore | Context |
| Assumptions | Generated code and Longshore use only what the search found; their builds confirm it | D5 |
| Concepts | A contract is the API and its documented results, not the port's code | D3 |
| Implications | Removed names break a user outside the two repositories, if any; none is known | Risks |
| Point of view | Generated crates, Longshore, the crate's tests, a later reader of the code | Context, D3 |
| Accuracy | Counts are compared exactly, not as bounds | D5 |
| Precision | The one deliberate difference, the order of initial states breadth first, is named | D3 |
| Depth | Breadth first stays level by level: that makes paths shortest on many threads | D3 |
| Breadth | Fairness and the world explorer were checked for stateright code too: they have none | D2 |
| Logic | Deleting first means the rewrite covers only what is used | D5 |
| Fairness | What is lost is listed: the actor framework, visitors, reporters, one tester | D1 |

## Risks / Trade-offs

- **A user outside UltraState and Longshore used a removed name.** → None is known; the crate is not published.
- **The rewritten checker differs in a corner a test does not reach.** → The eight clusters' counts, the oracle tests
  of `eventually` and fairness, and mutation testing.
- **It is slower.** → The plain explorations' times are compared.
- **A path found among several equally short ones differs for a model with several initial states.** → Only its
  length is promised; tests that assert a path are kept or replaced by ones on the new order.
