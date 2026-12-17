## Why

The [trial](../../notes/2026-12-17-one-node-on-a-simulated-disk.md) has shown that a program around a generated core can
be explored completely on a simulated disk. That disk lives in Longshore, on which no crate of UltraState may depend,
and UltraGraphDB is about to extend a simulated disk of its own.

In Longshore, a Cargo feature named `sim` mixes what does not belong together: the simulator, the digest of a state, and
a field that only explorations read. Any crate that turns the feature on turns it on for the whole program, and
published crates carry a tool that only tests use.

This change gives the simulated disk one home and leaves nothing of it in a published crate.

## What Changes

**In UltraState:**

- **A new crate, `ultrastate_sim`:** the simulated disk, and the chooser that answers every random decision. It has no
  dependencies, knows no I/O interface, and is not published.
- **`ultrastate_sweep` takes its chooser and digest from there.** Its public names stay the same.
- **The trial of one Synod node runs on the new crate.** It checks the same rules and has to find the same bugs.
- **A `NOTICE`,** which keeps the credits that Longshore's simulator carries.

**In Longshore,** as a change of its own in that repository:

- **BREAKING: the feature `sim` goes,** from all nine crates that have it, and `longshore::sim` with it.
- **The digest becomes ordinary code,** always compiled, like an implementation of `Debug`.
- **The simulator moves into `longshore_sim`,** a crate that is not published and that only tests name. It keeps the
  simulated sockets and rests on `ultrastate_sim` for the disk and the chooser.

**In UltraGraphDB,** also in its own repository: stage 6.5 no longer extends `SimStorage`, and takes the faults of the
grid from `ultrastate_sim`.

## Capabilities

### New Capabilities
- `ultrastate_sim`: a simulated disk and the chooser of every random decision, for tests of any program.

### Modified Capabilities
None. `ultrastate_sweep` and `node_program` keep their requirements.

## Impact

- **Moved:** 4,070 lines of disk and 540 of chooser and random numbers from Longshore. The packet link and the sockets
  stay in `longshore_sim` until the step that simulates several machines.
- **New, estimated:** 800 lines of code and 3,000 of tests. The
  [plan](../../notes/2026-12-17-simulated-disk-and-network.md) said 500 to 1,000 for both. The disk's tests in Longshore
  go through Longshore's I/O interface, so UltraState needs its own.
- **Longshore's releases** do not depend on UltraState. Cargo leaves a development dependency without a version out of
  the published manifest. A small example has confirmed this, and Longshore already relies on it for its model checker.
- **Longshore's tests:** 267 files import the simulator and get another import line. 137 tests exist only with the
  feature; each is kept without that condition or deleted on purpose.
- **Unchanged:** specifications, proofs, committed crates, receipts and the generator. Nothing is generated again.
- **Long runs:** Longshore's explorations with their 17 planted bugs, once before and once after each of its two steps;
  the trial's levels and bugs, about a quarter of an hour, twice.
