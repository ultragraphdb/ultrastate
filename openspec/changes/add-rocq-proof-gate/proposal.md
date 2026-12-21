## Why

Every proof UltraState runs, of its own examples and of Longshore's and UltraGraphDB's crates, will be a Rocq proof. Two
things are missing for that.

**Nothing shows that the Rocq text is the TLA+ specification.** A proof about a wrong translation says nothing about the
protocol. The experiment (`experiments/rocq/` on `explore-rocq-from-tla`) compared only `Step` on sampled nodes and
events. `Init`, `Next`, the network, the history variables and the invariants were never compared, so an invariant
translated as `True` would have been proved and believed. Nor does a folder of accepted lemmas amount to a theorem about
the protocol.

**Nothing runs the proofs outside the experiment.** One lemma takes from under a second to the five-minute cap, and a
specification has hundreds. A Python driver and `capped.sh` run them today. Neither skips a lemma that was already
proved, and neither exists in another repository.

## What Changes

- **The translation is checked against the specification.** A command of the generator, `rocq_cases`, evaluates the
  specification with `tla-rs` at small sizes and writes what it finds as a Rocq file: results of `Step`, initial states,
  the successors of whole cluster states, and the truth of each invariant, on states that satisfy it and on states that do
  not. Rocq then computes the same from the translation and must agree on every case.
- **A specification counts as proved only by its theorem.** The gate itself writes the statement, that every reachable
  state satisfies the property, and has Rocq check that the folder's theorem proves exactly it, under no assumption that
  is not listed.
- **A command `gate`** of the binary `ultrastate_receipts` that checks the pinned Rocq version, skips each lemma the record
  holds as proved, runs the rest in parallel under memory and time caps that cover every process a lemma starts, and
  records a lemma only when Rocq accepted it without an unlisted axiom.
- **Planted errors**, in the translation and in the proofs, that the gate must refuse, listed in
  `conformance/refused/rocq.txt`.
- **The shared Rocq library** gets its place in the repository, `rocq/lib/`.
- `--root DIR` runs all of it on another repository.

Not in this change:

- **Writing the translation and the lemma files.** Today they are written by hand and by the experiment's `hybrid.py`. A
  generator that writes them from the TLA+ specification follows in a change of its own; the check here is what will test
  it, as `tla-rs` tests the generated Rust.
- **The TLAPS proofs**, which `scripts/proof-gate.py` keeps until they are retired.

## Capabilities

### New Capabilities

- `rocq_translation`: the comparison of a Rocq translation with its TLA+ specification.
- `rocq_proof_gate`: planning, skipping, capped parallel runs, the theorem, the version check and the recording of Rocq
  proofs, in this repository and in others.

### Modified Capabilities

- `ultrastate_receipts`: adds the Rocq proof record.

## Impact

- `crates/ultrastate_codegen`: the command `rocq_cases`, which uses the types and the oracle of `ultrastate_tla`.
- `crates/ultrastate_receipts`: the record and the gate. No new dependency.
- `rocq/lib/`, `rocq-version`, `rocq-axioms.txt`, `conformance/refused/rocq.txt`, `conformance/fixtures/rocq/`.
- `scripts/rocq-gate.sh`, a make target and a CI workflow.
- `examples/raft/raft_transfer/proof/rocq/`: the first specification proved this way.
- No TLAPS record and no receipt becomes stale: no list that they name changes.
