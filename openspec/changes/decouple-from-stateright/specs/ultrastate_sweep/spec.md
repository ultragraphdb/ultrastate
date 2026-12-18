## ADDED Requirements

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
