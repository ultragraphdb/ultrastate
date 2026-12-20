## Why

Longshore's cache explorations ran 13 to 20 times slower on `ultrastate_sweep` than on Longshore's old explorer, and
three reached their time bound in CI (Longshore PR 104). For worlds compared by behaviour, the explorer audited every
merge at every quiet point a second list reached, and audited each by building nine fresh worlds and replaying the
whole list on each. Longshore's explorer audited only where a merge can happen, and checked the list that merged
against the walk's own record. Commit `263fceb` (on `main` as `f2df10e`) brings that back; the spec describes only the
audit compared whole.

## What Changes

- The requirement "A world of real code explored in place" names both audits: compared whole, as before, and by
  behaviour, first against the walk's record, then on fresh worlds where the record does not settle it.
- Worlds compared by behaviour are audited only where the walk goes on from a quiet point some state was visited from.
- `ExploreReport::recorded` counts the audits that passed against the record.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ultrastate_sweep`: the audit of a merge by behaviour.

## Impact

- `crates/ultrastate_sweep`: the walk (`utils/walk/walk_record.rs`, `walk_visit.rs`), `utils/seeded.rs`, the report.
- Longshore: no source change; `cargo update -p ultrastate_sweep -p ultrastate_sim` takes it.
