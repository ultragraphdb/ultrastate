## ADDED Requirements

### Requirement: UltraState's own explorer
The crate `ultrastate_sweep` SHALL contain no code derived from stateright and SHALL be licensed under Apache-2.0
alone. Its API used by generated check crates, by `ultrastate_codegen`'s templates and by Longshore SHALL keep its
names, signatures and results.

#### Scenario: No notice left
- **WHEN** the repository is searched for stateright's name and its MIT notice, outside archived changes and notes
- **THEN** nothing is found, and the crate's manifest names the licence `Apache-2.0`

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
