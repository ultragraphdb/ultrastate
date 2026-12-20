## MODIFIED Requirements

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
