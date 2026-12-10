# Viewstamped Replication: the code

The Rust crate `ultrastate_example_vsr`. The emitter writes everything in it except
this file and its tests. It builds and runs its tests without Lean.

- `src/`: the generated core, which forbids `unsafe`, allocates nothing and
  has no panicking construct;
- `trace.md`: the traceability table, from each paper section to its `Core`
  definitions, their generated items and the theorems that prove the
  section's claims;
- `receipt.md`: the theorems and their axioms, the obligations, the bounds
  explored, the steps replayed, the outcomes covered, and the toolchains;
- `tests/`: the exploration of the cluster within its bounds.

`scripts/test-lean.sh` holds `src/` to the emitter's output and replays
every explored step against the Lean semantics in
[`../proof/`](../proof). `ULTRASTATE_REDRAW=1` rewrites `src/`.

Status: not yet written; tasks 9.4 of `add-core-generation`.
