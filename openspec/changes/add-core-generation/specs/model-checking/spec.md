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
States generated from the model's invariants, their values drawn at their
domains' edges, SHALL add steps no run reaches. What a passing run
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

#### Scenario: A printer error
- **WHEN** the emitter is changed to print `%` as `/` for one construct and a core using it is generated again
- **THEN** the back-to-back run fails at the first step that evaluates it, naming the step and both results

#### Scenario: An exploration that stopped early
- **WHEN** a stateright model stops once each `sometimes` property has an example
- **THEN** the run fails, since fewer steps were replayed than events offered
