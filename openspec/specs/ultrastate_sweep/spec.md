# ultrastate_sweep Specification

## Purpose
`ultrastate_sweep` explores the states of a model, or of a world of real code, to the end or to a named bound,
and checks safety and liveness on the way.
## Requirements
### Requirement: A run is exhaustive or names its bound
The crate `ultrastate_sweep` SHALL be the explorer of every generated exploration. A run of a model
SHALL be complete only when every state reachable within the model's boundary has been visited.
Otherwise its outcome SHALL fail and name the bound that ended it: the number of states, the depth
or the time. A run SHALL NOT end because each property has a discovery. Its receipt SHALL count the
distinct states visited, the events offered, the steps taken and the greatest depth.

States are merged by a 64-bit fingerprint, and of two states with one fingerprint only the first is
visited. The run does not detect such a collision, so the documentation SHALL say so.

#### Scenario: Every property has an example early
- **WHEN** a model has only `sometimes` properties and each has an example before the frontier is empty
- **THEN** the run continues until every state within the boundary is visited, and reports its counts

#### Scenario: A bound ends the run
- **WHEN** a run reaches its limit of states, depth or time with states left unvisited
- **THEN** its outcome fails and names that bound, with the counts so far

#### Scenario: A bound that cuts nothing off
- **WHEN** the limit of states equals the number of reachable states, or the limit of depth equals the greatest depth
- **THEN** the run is complete

### Requirement: A world of real code explored in place
The crate SHALL also explore a world of real code that is stepped in place and asks every random
decision of a chooser. The walk SHALL try every answer to every decision within the declared
bounds, or fail and name the bound that ended it. It SHALL merge states by a digest that leaves out
what only records history, and audit the first merge at each digest. A world that can be compared
whole SHALL be audited by replaying the earlier list of answers on a fresh world, which must reach
the same digest and be the same compared whole. A world compared by behaviour SHALL be audited
where the walk goes on from a quiet point some state was visited from: the list that merged is
first followed on from a copy of the walk's world and passes when each state it reaches is the one
the walk recorded for the same answer; anything the record does not settle is audited on fresh
worlds, which must reach the same digests and see the same. A broken property SHALL be reported
with the shortest list of answers found, which replays as an ordinary test.

#### Scenario: A failure replays
- **WHEN** the walk finds a broken property
- **THEN** replaying the reported answers on a fresh world breaks the same property

#### Scenario: A field missing from the digest
- **WHEN** two different states reach one digest because the digest leaves out a field that matters
- **THEN** the audit fails the run, rather than merging them

#### Scenario: A world that is not deterministic
- **WHEN** a step depends on something outside the world, so that a replayed list of answers does not run as before
- **THEN** the audit fails the run as nondeterministic

#### Scenario: A merge by behaviour that the record settles
- **WHEN** a world compared by behaviour merges at a digest, and the list that merged reaches, answer by answer, the
  states the walk recorded
- **THEN** the audit passes without building a world, and the report counts it as recorded

#### Scenario: A merge by behaviour that the record does not settle
- **WHEN** the list that merged reaches a state the walk did not record for its answer, among them a list cut off at
  the bound on depth or brought back to a quiet point it passed, which the walk records only where it stops
- **THEN** the merge is audited on fresh worlds, and only that audit can fail the run

### Requirement: Eventually is checked on cycles
After a search ends, a violation of an `eventually P` property SHALL be reported when either:
- a reachable cycle runs through states where `P` is false;
- a reachable terminal state has `P` false.

The counterexample SHALL be a lasso whose `Path::loop_start` names the state the last action
returns to. A state cut off by the depth bound SHALL NOT count as terminal. A receipt SHALL count
distinct states.

#### Scenario: The three-state oracle
- **WHEN** every directed graph on three states, every nonempty set of initial states and every target set (28,672 cases) is checked with BFS, DFS and three threads
- **THEN** the checker reports every one of the 15,440 violations and no false alarm, compared with a least fixed point that uses neither search order nor components

#### Scenario: A self-loop
- **WHEN** a state where `P` is false has an action back to itself
- **THEN** the checker reports a lasso whose loop starts at that state

### Requirement: BFS depth is deterministic
With several threads, breadth-first search SHALL process one level at a time, so that the reported
depth, the depth bound and the first counterexample path are those of a shortest path, the same on
every run.

#### Scenario: Ten runs on eight threads
- **WHEN** the diagonal grid model is explored ten times on eight threads
- **THEN** every run reports the same depth and the same number of states

### Requirement: Fairness for eventually
A model SHALL be able to declare classes of actions weakly or strongly fair. Fairness SHALL follow
TLA+'s `WF` and `SF`, so that a liveness verdict of the explorer means what the same verdict of
`tla-rs` means:
- **behaviour:** a lasso, a path into a loop that repeats forever, or a path that stops at a state
  and stutters there forever;
- **enabled:** a class is enabled in a state when the model offers an action of the class there
  that has a next state, whether that next state lies inside the boundary or not. The boundary
  limits what is explored, not what the model can do;
- **weak fairness:** a loop is weakly fair to a class if it takes a step of the class or passes a
  state where the class is not enabled;
- **strong fairness:** a loop is strongly fair to a class if it takes a step of the class or no
  state of the loop enables it;
- **stuttering:** a behaviour may stop at any state where no fair class is enabled, as a TLA+
  behaviour may stutter. With no class declared, the check instead assumes the model always takes
  a step it can, as TLA+'s `WF_vars(Next)` does, so a behaviour stops only at a terminal state;
- **violation:** `eventually P` fails exactly when some fair behaviour never reaches a state where
  `P` holds.

The check SHALL find fair loops among the strongly connected components of the states where `P`
is false, by Tarjan's algorithm: a weak class enabled in every state of a component and taken by
none of its steps rules the component out; a strong class enabled in some of its states and taken
by none removes the states that enable it, and the rest is decomposed again.

A run of a model that declares fairness SHALL NOT use symmetry: its outcome SHALL refuse the run
and the fairness check SHALL NOT run, because a class per process is not symmetric and a check over
symmetry classes could miss a fair loop that passes from one process to another. To carry a spec's
liveness verdicts over to generated code, the cluster's classes SHALL name the actions of the
spec's `WF` and `SF` clauses.
Declaring fairness SHALL be additive: a model that declares none SHALL keep its current results.

#### Scenario: A livelock under fair scheduling
- **WHEN** a model loops in states where `P` is false while a weakly fair action that leads to `P` stays enabled
- **THEN** the checker does not report that loop under weak fairness, and does report it without fairness

#### Scenario: A behaviour stutters where no fair class is enabled
- **WHEN** a model's only step to `P` is unfair and its one fair class is never enabled
- **THEN** the checker reports a counterexample that stops at the initial state, as TLA+ does for `Init /\ [][Next]_v /\ WF_v(A)`

#### Scenario: Fairness under symmetry
- **WHEN** a model declares fairness and the run uses symmetry
- **THEN** the outcome refuses the run, and no `eventually` counterexample is reported

#### Scenario: Weak and strong fairness differ
- **WHEN** a loop where `P` is false, each of whose states enables a fair class, disables a fair action in one of its states and never takes it
- **THEN** the checker reports the loop under weak fairness of that action and not under strong fairness

#### Scenario: The fairness oracle
- **WHEN** the three-state oracle is extended with every assignment of no, weak or strong fairness to its three actions (774,144 cases)
- **THEN** the checker's verdicts equal a reference computed by enumerating the fair lassos, with BFS, DFS and three threads

### Requirement: No fair behaviour is reported
A run SHALL report an outcome of its own, instead of passing vacuously, when it is complete, its
model declares fairness and an `eventually` property, and it finds no fair behaviour. With
enabledness decided by the model, a graph explored whole always holds a fair behaviour, because a
component no step leaves takes every class it enables; so this outcome means the boundary cut off
every way a fair class could continue. A run ended by a bound SHALL report the bound instead.

#### Scenario: A fair exit outside the boundary
- **WHEN** a state loops on itself and its only weakly fair exit leads outside the boundary
- **THEN** the run reports that no fair behaviour exists

### Requirement: An observer of expansions
A checker SHALL accept an observer that it shows each state it expands, once, with the actions
the model offers there, before it applies them. A state at the depth bound is not expanded and
not shown. The observer SHALL be statically dispatched, keep no global state and see no paths,
so that a run with an observer explores and keeps what a run without one does.

#### Scenario: Each state shown once
- **WHEN** a model of 25 states is explored with an observer on one thread and on three
- **THEN** the observer is shown each of the 25 states once, with the actions the model offers there, and as many actions in all as the run has events

### Requirement: UltraState's own explorer, stateright credited
The crate `ultrastate_sweep` SHALL neither depend on stateright nor contain code ported from it. It SHALL credit
stateright, on whose design its model checker rests: it SHALL keep stateright's licence in `LICENSE-stateright`, the
licence `Apache-2.0 AND MIT`, and an acknowledgement in its README and its crate documentation, and each module written
anew after a stateright design SHALL name that design. Its API used by generated check crates, by
`ultrastate_codegen`'s templates and by Longshore SHALL keep its names, signatures and results.

#### Scenario: No ported code left
- **WHEN** the crate's files are searched for stateright's MIT notice
- **THEN** none carries it, and the crate depends on no stateright crate

#### Scenario: Stateright credited
- **WHEN** the crate is read
- **THEN** `LICENSE-stateright` holds stateright's licence, the manifest names `Apache-2.0 AND MIT`, the README and the
  crate documentation acknowledge stateright 0.31 and its authors, and each rewritten module names the design it follows

#### Scenario: The generated clusters explored again
- **WHEN** the plain check of each generated cluster explores it
- **THEN** it reaches the states, events, steps and depth it reached before the rewrite, and the receipts stay current

### Requirement: Linearizability of a recorded history
`LinearizabilityTester` SHALL record, per thread, the operations invoked and the values they returned, and SHALL find a
history consistent exactly when some total order of its operations is valid for the `SequentialSpec` and keeps real
time: an operation that returned before another was invoked comes first. Every completed operation SHALL take part with
the value it returned; an operation still in flight MAY take effect with the value the specification gives, or not at
all. A thread that invokes while it has an operation in flight, or returns without one, SHALL make the history invalid
and its calls fail from then on.

#### Scenario: A stale read
- **WHEN** one thread's write of 1 returns before another thread invokes a read, and the read returns the initial value
- **THEN** the history is not consistent

#### Scenario: Overlapping calls in either order
- **WHEN** a write and a read overlap in time and the read returns either the old or the new value
- **THEN** the history is consistent

#### Scenario: A write in flight
- **WHEN** a write has not returned and a later read returns its value
- **THEN** the history is consistent, the write taking effect before the read

#### Scenario: Two calls in flight on one thread
- **WHEN** a thread invokes an operation while one of its own is in flight
- **THEN** the call fails, the history is invalid and not consistent, and every later call fails

### Requirement: A covering search
The crate SHALL offer a search that keeps, of the states with equal *control*, only those that no other kept state
*covers*. The model SHALL give the control of a state, whether one state covers another of equal control, and for each
property whether it is *preserved*: when it holds in a state, it holds in each state that one covers. The documentation
SHALL state what a model must satisfy for the result to be sound, and that the search does not check it.

The search SHALL compare controls whole, not by fingerprint. It SHALL report a violation of any property in a kept state,
with a path to it. When it completes without one, it SHALL report the preserved properties as covered and SHALL name every
other property as not covered. It SHALL count the states kept and expanded, and SHALL NOT call them the reachable states.
A run ended by a bound SHALL fail and name the bound. A model with an `eventually` or a `sometimes` property, or with
fairness, SHALL be refused.

#### Scenario: Every reachable state is covered
- **WHEN** a model that satisfies the conditions is explored in full and by the covering search
- **THEN** each reachable state is covered by a kept state, and each kept state is reachable

#### Scenario: A kept state is overtaken
- **WHEN** the search reaches a state that covers one it kept and has not expanded
- **THEN** it drops the earlier state without expanding it

#### Scenario: A property that is not preserved
- **WHEN** the search completes on a model with a property declared as not preserved, and no kept state violates it
- **THEN** the report names the property as not covered, and does not say that it holds

#### Scenario: A violation
- **WHEN** a kept state violates a property, preserved or not
- **THEN** the report names the property and gives a path that leads from an initial state to that state

#### Scenario: A property about behaviours
- **WHEN** the model has an `eventually` property
- **THEN** the search is refused before it starts, and the error names the property

#### Scenario: A model that breaks the conditions
- **WHEN** a model's step depends on the part of the state that the order compares
- **THEN** the comparison with the full exploration, which the tests of the search make, fails

