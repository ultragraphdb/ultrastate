## ADDED Requirements

### Requirement: Back-to-back testing of generated cores
Each generated core SHALL be tested back to back against its Lean
semantics: every step its generated exploration takes, and every step of a
stress simulator where it has one, SHALL be written by its generated codec
with the leaf and state before, the event, the outcome's label, the
outputs, and the leaf and state after; and the compiled Lean semantics
SHALL replay every line, failing on any step for which it does not reach
the same label, state and outputs, or does not handle exactly what Rust
handled. A run SHALL fail unless it replayed as many steps as its states
offered events, and unless every outcome of the core's chart was taken.
Step agreement SHALL also be checked from every state the core's record
predicates admit, reachable or not, offered every event within the
declared domains one step each: exhaustively while their number fits the
core's budget, and above it over the domains' edges and values drawn from
a recorded seed. A paper's scenario that needs more than the bounds SHALL
run as a scripted list of the chooser's answers. What a passing run
establishes SHALL be stated as it is: since a step is deterministic, every
step within the declared bounds is shown by exhaustion to agree with the
model in the build that ran them, independently of the printer and the
compiler; the run SHALL therefore be made with the release profile and the
target that ship. A machine declared in Rust MAY
be replayed the same way through an abstraction its application writes,
with a deliberate bug for every abstract field caught, and its receipt
SHALL say its code is hand-written.

#### Scenario: A generated core agrees with its model
- **WHEN** a generated core's exploration is replayed against its Lean semantics
- **THEN** every step matches, the count of steps equals the count of events offered, and every outcome was taken

#### Scenario: A step from a state no run reaches

- **WHEN** a state admitted by the core's record predicates is unreachable within the exploration's bounds
- **THEN** step agreement still offers it every event within the domains, and the Rust and the Lean step agree on each

#### Scenario: A printer error
- **WHEN** the emitter is changed to print `%` as `/` for one construct and a core using it is generated again
- **THEN** the back-to-back run fails at the first step that evaluates it, naming the step and both results

#### Scenario: An exploration that stopped early
- **WHEN** an exploration stops before every event its states offered was taken
- **THEN** the run fails, since fewer steps were replayed than events offered

### Requirement: An exhaustive explorer of the workspace's own
The crate `ultrastate_sweep` SHALL be the explorer of every generated
exploration and every cluster exploration, ported from stateright 0.31 (the
fork `marvin-hansen/stateright`) with stateright's MIT license notice kept,
and SHALL NOT promise compatibility with stateright's API. A run SHALL end
only when no state within its bounds is left unvisited, or fail naming the
bound that ended it; it SHALL NOT stop because each `sometimes` property has
an example. It SHALL report the states visited, the events offered and the
steps taken. It SHALL walk one world kept in an arena, going back by a copy
put in place only where a decision has answers left; merge states by a
digest that leaves out what only records history, auditing each first
merge; ask every random decision of a chooser, seeded or scripted, so that a
failing list of answers replays as an ordinary test; and merge states equal
up to a renaming of nodes only where a Lean theorem shows the model's step
commutes with that renaming. On the spike's machine and on Paxos's Synod
protocol it SHALL count the same states as stateright 0.31 and be no slower at
the median of five runs, recorded in `bench/results/`.

#### Scenario: A run that would have stopped early
- **WHEN** a model has only `sometimes` properties and each has an example before the frontier is empty
- **THEN** the run continues until every state within the bounds is visited, and reports its counts

#### Scenario: A bound ends the run
- **WHEN** a run reaches its limit of states before the frontier is empty
- **THEN** it fails, naming the bound, rather than passing on a partial exploration

#### Scenario: Symmetry without its theorem
- **WHEN** a model declares its nodes interchangeable but no theorem shows its step commutes with renaming them
- **THEN** no states are merged by symmetry

### Requirement: Clusters explored and replayed
A protocol's cluster SHALL be explored by `ultrastate_sweep` as the
generated cores of its nodes and its generated network, composed as the
Lean cluster step composes them, within bounds declared in Lean (the number
of nodes, the messages in flight, the faults of each kind, crashes, the
largest view or term, the depth), and every cluster step SHALL be written by
the generated codec and replayed by the Lean cluster semantics, failing on
any step where the two differ, as for a single core. The receipt SHALL name
the cluster's bounds.

#### Scenario: A cluster agrees with its model

- **WHEN** Paxos's Synod protocol among three priests is explored with message loss, duplication and one crash
- **THEN** every cluster step is replayed with no mismatch, and the count of steps equals the count of events offered

#### Scenario: A node that keeps too much across a crash
- **WHEN** a generated node is changed to keep a field across a crash that its core does not declare durable
- **THEN** the replay fails at the first restart, naming the step and the field
