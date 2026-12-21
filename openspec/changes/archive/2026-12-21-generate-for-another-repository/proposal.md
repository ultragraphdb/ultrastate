## Why

UltraState generates Rust from a TLA+ specification only inside its own tree: the check crate accepts only a cluster,
the generated manifests inherit settings from UltraState's workspace, the code is sized for the checked model rather
than
for production, and the scripts for receipts, proofs and regeneration look only in `examples/`. Longshore's change
`generate-tcp-deadlines` generates one component, the TCP deadline table, and replaces the hand-written one with it.
This
change gives the generator and the scripts what that pilot needs, and nothing beyond it; Longshore's further components
(group A) follow in a later pair of changes.

## What Changes

- **A single state machine:** a root module with `Node`, `Event`, `Step` and `InitNode` but no cluster gets a check
  crate.
  Its model is the machine itself: from `InitNode`, any event of `Event` applies `Step`. The modes `plain`, `steps`,
  `edges`, `obligation_steps` and `alpha` work as for a cluster, and so does `receipt`.
- **Production sizes:** one specification, two configurations. The checked configuration is small; the production
  configuration sets the integer constants the program needs. tla-rs cannot hold those, so with `--sizes` the generator
  checks the small model and prints the core with the production constants. The script `same-but-constants` shows that
  the cores of both sizes differ only in what the constants size.
- **Wide and unsigned integers:** with `--unsigned`, values within `0..2^63-1` are stored in the narrowest unsigned type
  that holds them all, so a time in nanoseconds is a `u64`, and expressions compute in `i64` in place of `i32`.
- **A step in place:** besides `step(Node, Event) -> NodeOut`, with `--in_place` the core offers
  `step_in_place(&mut Node, Event) -> Out`, which changes the node where it lies; the two give the same result. A table
  of
  thousands of slots is then not copied on each event.
- **A manifest that stands alone:** with `--manifest=standalone` the generated manifests name the edition, the Rust
  version, the version, the licence and whether the crate is published, and name UltraState's crates by git, instead of
  inheriting them from the host's workspace.
- **Scripts for another repository:** `check-generated.py` and `proof-gate.py` take `--root`, as `check-receipts.sh`
  does, and find specifications by their `config.path` below it. The root holds copies of the lists of refused errors
  and states the pinned tools in `conformance/pins`; the scripts refuse a root whose lists or pins differ from theirs.
- Code the generator writes for UltraState's examples stays byte for byte the same.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `tla_generator`: a check crate for a single state machine; the core for production sizes; unsigned storage; the step in
  place; the standalone manifest.
- `tla_conformance`: the regeneration check runs on another repository's root.
- `tla_proofs`: the proof gate runs on another repository's root.
- `ultrastate_receipts`: a root states its pins in `conformance/pins`.

## Impact

- `crates/ultrastate_tla`: integer domains as intervals.
- `crates/ultrastate_codegen`: the check crate's model, the generation options, the integer types, the manifest
  templates.
- `crates/ultrastate_receipts`: the pins of a root.
- `scripts/check-generated.py`, `scripts/proof-gate.py`, a new `scripts/same-but-constants.py`.
- No example is regenerated and no receipt changes; CI's regeneration check shows that the output is unchanged.
