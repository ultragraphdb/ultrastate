## ADDED Requirements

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
A model SHALL be able to declare actions as weakly or strongly fair. Under fairness, a violation
of `eventually P` SHALL be a strongly connected component of the states where `P` is false, found
by Tarjan's algorithm, that is fair:
- **weak fairness:** no weakly fair action is enabled in every state of the component and never
  taken inside it;
- **strong fairness:** where a strongly fair action is enabled somewhere in the component and
  never taken inside it, the states that enable it are removed and the rest is decomposed again.

An action SHALL count as enabled in a state when any successor of the state takes it.
Declaring fairness SHALL be additive: a model that declares none SHALL keep its current results.

#### Scenario: A livelock under fair scheduling
- **WHEN** a model loops in states where `P` is false while a weakly fair action that leads to `P` stays enabled
- **THEN** the checker does not report that loop under weak fairness, and does report it without fairness

#### Scenario: The fairness oracle
- **WHEN** the three-state oracle is extended with every weak and strong fairness assignment over its actions
- **THEN** the checker's verdicts equal a reference computed by enumerating the fair lassos

### Requirement: No fair behaviour is reported
When the fairness assumptions leave no infinite execution, the run SHALL report that as an outcome
of its own instead of passing vacuously.

#### Scenario: Contradictory fairness
- **WHEN** every infinite execution of a model leaves a weakly fair action enabled and untaken
- **THEN** the run reports that no fair behaviour exists
