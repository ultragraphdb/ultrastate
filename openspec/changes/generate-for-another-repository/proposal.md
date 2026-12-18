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
  configuration sets the constants the program needs. The generator writes the core from either, and a check shows that
  the two cores differ only in their constants and in the integer types those constants size.
- **Wide and unsigned integers:** a domain within `0..2^64-1` is stored in the narrowest unsigned type, so a time in
  nanoseconds is a `u64` and not an `i128`.
- **A step in place:** besides `step(Node, Event) -> NodeOut`, with `--in_place` the core offers
  `step_in_place(&mut Node, Event) -> Out`, which changes the node where it lies; the two give the same result. A table
  of
  thousands of slots is then not copied on each event.
- **A manifest that stands alone:** with `--manifest=standalone` the generated manifests name the edition, the Rust
  version, the version, the licence and whether the crate is published, and name UltraState's crates by git, instead of
  inheriting them from the host's workspace.
- **Scripts for another repository:** `check-generated.py`, `check-receipts.py` and `proof-gate.py` take `--root`, find
  specifications by their `config.path` below it, and read the receipt list and the refused-errors list from that root.
- Code the generator writes for UltraState's examples stays byte for byte the same.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `tla_generator`: a check crate for a single state machine; generation from a production configuration; unsigned
  integers; the step in place; the standalone manifest.
- `tla_conformance`: the scripts for regeneration and receipts run on another repository's root.
- `tla_proofs`: the proof gate runs on another repository's root.

## Impact

- `crates/ultrastate_codegen`: the check crate's model, the generation options, the integer sizing, the manifest
  templates.
- `scripts/check-generated.py`, `scripts/check-receipts.py`, `scripts/receipts.py`, `scripts/proof-gate.py`.
- No example is regenerated and no receipt changes; CI's regeneration check shows that the output is unchanged.
