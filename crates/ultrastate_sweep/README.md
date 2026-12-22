# ultrastate_sweep

An explorer of a model's states, exhaustive by construction. A run visits
every state reachable within the model's boundary, or ends at a bound it
was given and names it; no run ends because each property has a
discovery.

The model checker's design and API follow
[stateright](https://github.com/stateright/stateright); the implementation is
UltraState's own. See [Acknowledgements](#acknowledgements).

## A run

```rust,ignore
let checker = model.checker().threads(4).max_depth(20).spawn_bfs().join();
let receipt = checker.assert_properties()?; // or checker.outcome()?
println!("{receipt}"); // states=…, events=…, steps=…, depth=…, sec=…
```

- `Checker::outcome` is `Ok(Receipt)` only when the frontier emptied with
  nothing cut off; else `SweepError::Bounded { bound, receipt }` names the
  bound reached: `Bound::States` (`max_states`), `Bound::Depth`
  (`max_depth`: a next state of a state at that depth was never visited),
  or `Bound::Time` (`timeout`: no block of states starts after it, and
  states were left, or the `eventually` check was cut short). A path that does not replay, or replays to a state of
  another fingerprint (a nondeterministic model), is `SweepError::Replay`.
- A panic in the model is `SweepError::Panicked` only where panics unwind.
  Under `panic = "abort"`, which the workspace's release profile sets, it
  aborts the process.
- A `Receipt` counts the distinct states visited, the events (actions
  offered by the states expanded), the steps (events whose next state
  exists and lies within the boundary), the greatest depth, and the time.
- States are merged on a 64-bit fingerprint (of the representative, under
  symmetry) and never compared whole: of two states with one fingerprint,
  the one generated second is dropped, and never visited. Nothing detects such a collision;
  the world explorer, below, audits its merges instead.
- `assert_properties`, `assert_any_discovery`, `assert_no_discovery` and
  `assert_discovery` return `Result`s instead of panicking.

## A covering search

Where more of something never takes a step away, such as messages in a network that keeps them all, a state with more
of it can do all that a state with less can. `CoveringSearch` keeps only the states that no other state covers, and
expands no other.

```rust,ignore
let report = CoveringSearch::new(model).max_states(n).timeout(limit).run()?;
println!("{report}"); // kept=…, visited=…, …; the properties covered, not covered and violated
```

The model says what covers what, by the trait `Covering`: `control`, the part of a state that must be equal; `covers`, the
order on the rest; and `preserved`, the names of the `always` properties for which the search is enough. It may give a
`rank`: the search expands the largest rank first, which changes its speed and not its result. The search is sound
under three conditions, which it does not check:

- **Order.** `covers` is reflexive and transitive.
- **Step.** If one state covers another, each step of the other has a step of the first that leads to a covering state.
- **Preserved.** If a state violates a property that `preserved` names, so does each state that covers it.

To test them, explore a model small enough in full, and compare: each reachable state must be covered by a kept one, and
each kept one reachable. [Raft's comparison](../../examples/raft/raft_core/cover) does so.

What it does not show: the report names each `always` property that `preserved` leaves out as not covered, and a run without
a violation says nothing of it. The search refuses a model with a `sometimes` or an `eventually` property
(`SweepError::NotCoverable`) or with fairness (`SweepError::FairnessUnderCovering`), since a state left out may hold the
only example or close the only loop. A bound ends the run as `SweepError::Bounded`.

## Exploring a world

Beside the `Model` engine, which holds each state as a value, the crate
explores a world of real code stepped in place, with the techniques of
longshore's explorer (`longshore_explore`, Apache-2.0, by the same
author; the ported files name it).

```rust,ignore
#[global_allocator]
static ALLOC: ultrastate_sweep::Arena<std::alloc::System> =
    ultrastate_sweep::Arena::new(std::alloc::System);

let report = explore(&scenario)?;          // the world kept in the arena
let report = explore_cloned(&scenario)?;   // or copied by `Clone`
let report = explore_replayed(&scenario)?; // or built again and replayed
let reports = side_by_side(&scenarios, explore); // one thread to a core
assert_eq!(replay(&scenario, &answers).broken(), [property]);
```

- **A chooser asked every random decision.** A `Scenario` builds a world
  around a `Chooser` and steps it; every fault (`chance`) and every draw
  (`below`, of a `Kind`) is asked of the chooser, seeded (`Prng`) or
  scripted (`Script`, a list of answers). The explorer's script answers 0
  past its list and records each decision, with the fault and order
  budgets left. The chooser, its script and the `Digester` are
  `ultrastate_sim`'s, which its simulated disk shares.
- **Depth first over one world, copied only where a decision has answers
  left.** A decision with answers left waits on the nearest copy below
  it; when the walk first comes back to it, that copy is put back and the
  steps between run again, copying its quiet point on the way. To try the
  next answer, the quiet point before the step is put back and the step
  run again with the answers it gave before.
- **The world in an arena.** `Arena` is a global allocator: while a
  thread explores, its world's allocations come from the thread's own
  mapped region, bumped and never freed there, so a copy of the region's
  bytes in use is the whole world, put back in place with every pointer
  valid. What a step allocates while a panic unwinds, a caught panic's
  message among it, is the world's too; the panic hook runs with the
  arena off (the first world built wraps it), and a panic that leaves the
  world is raised again with its message copied out of the arena.
  `KeptInArena` (an `unsafe` trait) is the promise that a world lies
  wholly there. Every `unsafe` block is in `types/arena` and
  `types/arena_world`; the rest of the crate denies `unsafe_code`.
  `explore_cloned` copies by `Clone` where the arena cannot be used.
  `explore_replayed` serves a world that can be neither, such as one
  holding memory its C code allocates: a copy is the answers and steps
  that lead to it, put back by building a fresh world, running those
  steps again, and checking that it reaches the copy's digest.
- **States merged by a digest, each first merge audited.** A state is
  the `Digester` digest (two 64-bit FNV lanes over each word mixed by
  murmur3's fmix64 and by splitmix64's finalizer) of the last quiet
  point (`Scenario::digest`, leaving out what only records history), the
  answers given since, the decision asked next and what was seen. The
  first time a second list reaches a digest, the first list is replayed
  on a fresh world, which must reach the same digest
  (`ExploreError::Nondeterministic` otherwise) and be the same compared
  whole (`Scenario::same`; `ExploreError::Collision` otherwise). Worlds
  that cannot be compared whole, such as those holding objects with no
  equality, are compared by what they do: `same` gives `None`, and both
  lists are followed on alike in `Bounds::audit` runs (by default four
  of 32 quiet points; the first answers 0, the others from seeds), which
  must reach the same digests and see the same
  (`ExploreError::Diverged` otherwise). Such a merge is audited where
  the walk goes on from a quiet point some state was visited from, and
  the list that merged is first followed on from a copy of the walk's
  world: it passes, with no world built again, when each state it
  reaches is the one the walk recorded for the same answer
  (`ExploreReport::recorded` counts these).
- **Bounds stated, exhaustive by construction.** `Bounds` bound the
  space (faults, departures from the first order, kinds taken as usual)
  and the run (depth, states, time). A run ends when every answer is
  tried, or fails naming what ended it: `ExploreError::Bounded` with the
  bound (for depth, only where states are left unexplored), `Broken`
  with the property and the shortest list of answers, which `replay`
  replays as an ordinary test. `NO_CYCLE` breaks when a step that goes
  on leaves the world at the digest of a quiet point the run passed,
  unless `Bounds::repeats_allowed`; a step that ends the run is never a
  repeat. `ExploreReport` counts states, events (answers offered),
  answers tried, steps, steps run again, copies and audits, and says
  where the world was kept (`Kept`).

## Tested

The tests hold each engine to models small enough to count by hand: their
state, event and step counts, their shortest paths, and their discoveries.
Their models carry deliberate bugs that the tests switch on, such as a
ledger that credits twice; the checker must find each, on the shortest path
where it reports one, and must pass the model without it.
`scripts/mutants.sh --crate ultrastate_sweep` mutates both engines: the
pool of work, the fingerprints, the merge audit, the bounds, the counts,
and the arena and its copies; `--crate ultrastate_sim` the chooser and the
digest.

## The model checker

- **Search.** Breadth first on several threads searches level by level: a
  level is shared once every state of the one before is visited, so each
  state is generated from a parent one step nearer the initial states. The
  depth reported, the depth bound and the first discovery's path are those
  of a shortest path, on any number of threads. Depth first follows the last
  action offered first. Each thread takes blocks of states from a shared
  pool and gives part of its frontier to threads that wait.
- **States.** A state is merged on a 64-bit fingerprint of its
  representative, under symmetry (`CheckerBuilder::symmetry`), or of itself.
  The path to a state is a chain of action indices shared with its parent,
  replayed from the model when a discovery is recorded, and checked to end
  at the state's fingerprint. Initial states are indexed before the
  boundary filters them.
- **Discoveries.** The first discovery of each property is recorded and the
  run goes on: a run ends only when every state within its bounds is
  visited, or at a bound.
- **Observer.** `CheckerBuilder::observer` takes an `ExpansionObserver`,
  called once for each state expanded with the actions it offers, before
  they are applied. The conformance checks of a generated cluster hold each
  expanded state and its actions to a specification through it.
- **Histories.** A `LinearizabilityTester` records the operations threads
  invoke and what they return, and searches for an order of them that a
  `SequentialSpec` accepts and that keeps real time; an operation still in
  flight takes effect with the return the specification gives, or not at
  all.

### Liveness

An `eventually` property's counterexample is a path from an initial state,
on which the property never holds, that ends in a terminal state (one
whose actions lead to no next state within the boundary) or returns to a
state of the path and so loops forever. A path through a state another
path reached first counts as well. The check follows stateright PRs #88 and
#89: once the search has ended,
one more thread searches depth first through the states the search
generated where the property does not hold; a cycle among them shows as
an action back to a state on the current path.

- A loop's path ends with the action back into it, and `Path::loop_start`
  names the state it returns to; with symmetry, a state equivalent to it.
- Only generated states are searched, so under a bound the check covers
  what the search reached; a state at the depth bound whose next states
  were cut is not terminal.
- Without fairness, a loop in which an action stays enabled and is never
  taken is a counterexample.
- A `Receipt` counts distinct states; the check visits no state the search
  did not.

### Fairness

`Model::fairness` declares classes of actions weakly or strongly fair
(`Fairness::weak`, `Fairness::strong`); by default it declares none, and
the check above runs unchanged. A class is a predicate over the model's
action, given the class's index, so one function can define a class per
process; such classes are not symmetric, so a run with symmetry is not
checked under fairness: its outcome is `SweepError::FairnessUnderSymmetry`. A class is enabled in a state when one of its actions leads to a
next state, inside the boundary or not; a step takes it when its action
belongs to it.

Fair means what TLA+'s `WF` and `SF` mean. A behavior is a loop that
repeats forever, or a path that stops at a state and stutters there
forever, which it may wherever no class is enabled. A loop is weakly fair
to a class if it takes a step of the class or passes a state where the
class is not enabled; strongly fair if it takes a step of the class or no
state of the loop enables it. With no class declared, the check above
assumes the model always takes a step it can, as TLA+'s `WF_vars(Next)`;
one weak class over every action gives the same verdicts on a model whose
steps stay within its boundary. To carry a TLA+
spec's liveness verdicts over, the classes name the actions of its `WF`
and `SF` clauses.

With fairness declared, the check follows stateright PRs #90 and #94. It
builds the graph of the states the search generated and, for each
`eventually` property:

- reports a path to the nearest state where the property does not hold
  and no class is enabled, to stutter there;
- else splits the states where the property does not hold into strongly
  connected components (Tarjan's algorithm). A component with a step
  inside it is fair unless a weak class is enabled in each of its states
  and taken by none of its steps. A strong class enabled in some of its
  states and taken by none removes the states that enable it, and the rest
  is split again. A class counts as enabled over all of a state's next
  states, not only those inside the component.
- The counterexample is a lasso into the first fair part, nearest the
  initial states. Its loop takes a step of each class the part takes, and
  passes a state where each weak class it does not take is not enabled;
  `Path::loop_start` names the state the loop returns to.

The check builds the graph of every generated state in memory, with the
classes each state enables and each step takes, and runs on one thread:
it needs several times the memory of the search's visited set.

The check is bounded like the one without fairness: it covers only
generated states, and a time bound or a dropped run stops it. Whether a
behavior may stop at a state depends only on the classes the model enables
there, so a bound that cut a state's next states changes nothing about it.

When no property has a fair counterexample, no bound ended the run, and
not one behavior is fair, the outcome is `SweepError::NoFairBehavior`
rather than a vacuous pass. On a graph explored whole this happens only
where the boundary cuts off every step of a fair class that stays enabled,
since a component no step leaves takes every class it enables.
`assert_discovery` checks that an `eventually` counterexample ends fairly.

## Acknowledgements

UltraState's model checker is built on
[stateright](https://github.com/stateright/stateright) 0.31, by Jonathan
Nadal and the Stateright contributors. UltraState took from it the model
checker's design and API (`Model`, `Property`, `Checker`, `CheckerBuilder`,
`Path`), its properties (`always`, `sometimes`, `eventually`), breadth- and
depth-first search on several threads, symmetry reduction
(`Representative`), the `eventually` and fairness checks of its PRs #88,
#89, #90 and #94, the linearizability and sequential-consistency testers
(`ConsistencyTester`, `LinearizabilityTester`, `SequentialSpec`), and the
actor framework, which was ported and later removed as unused. The code
here is UltraState's own implementation of that design; stateright's MIT
licence is in [`LICENSE-stateright`](LICENSE-stateright).

The world explorer follows Longshore's explorer (`longshore_explore`,
Apache-2.0, by the same author).
