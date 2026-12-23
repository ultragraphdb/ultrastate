## Why

Every proof UltraState runs, of its own examples and of Longshore's and UltraGraphDB's crates, will be a Rocq proof. The
experiment (`experiments/rocq/` on `explore-rocq-from-tla`) showed that such a proof can be derived from a TLA+
specification and its inductive invariant. Three things are missing to use that.

**Nothing generates the Rocq text.** Six translations were written by hand, by twenty rules. The tactic, the lemma
statements and the final theorem were adapted by hand for each, and each adaptation cost a failure. A gate without a
generator would have nothing to run but hand-written text, and another repository would have no way to start.

**Nothing shows that the Rocq text is the specification.** A proof about a wrong translation says nothing about the
protocol. The experiment compared only `Step`, never `Init`, `Next`, the history variables or the properties, so a
property translated as `True` would have been proved and believed.

**Nothing runs the proofs outside the experiment.** One lemma takes from under a second to the five-minute cap, and a
specification has hundreds. A Python driver runs them and skips none that was proved before.

**Where this leads.** Rocq becomes the centre of UltraState. A complex protocol is written in TLA+, or its existing TLA+ is
kept, an invariant is added, and the Rocq text is generated and proved, without TLAPS. A simpler component is written in
Rocq by hand or by an agent and proved. In both cases the Rust is then generated from the proved Rocq, and shown to be
equivalent to it. This change builds the way into proved Rocq; the way from Rocq to Rust is the next change.

## What Changes

- **A generator, `rocq_gen`**, in a crate of its own, `ultrastate_rocq`. From a TLA+ specification and its inductive
  invariant it writes the translation, its executable form, the tactic for this specification, one lemma per conjunct and
  kind of event, and the theorem. Constants stay symbolic, so the proof holds for every size.
- **The translation is checked against the specification.** `tla-rs` evaluates the specification on small models; Rocq must
  compute the same from the translation: `Step`, the initial states, all successors of whole cluster states, the assumptions
  and each property, also on states that violate it.
- **A gate**, a command of the binary `ultrastate_receipts`: it skips what the record holds as proved, runs the rest in
  parallel under memory and time caps, and records only what Rocq accepted without an unlisted axiom. A specification counts
  as proved by its theorem, which the gate states itself.
- **A specification written in Rocq**, without TLA+, is proved by the same gate and gets the same record, which says so.
- **What a person writes** for a TLA+ specification is the inductive invariant in TLA+ and, where the tactic does not suffice, single lemmas in Rocq
  that take the place of generated ones.
- **Planted errors**, in translations and in proofs, that must be refused, listed in `conformance/refused/rocq.txt`.
- **The shared Rocq library** gets its place in the repository, `rocq/lib/`.
- `--root DIR` runs all of it on another repository.

`raft_transfer` is proved this way from end to end. The other five specifications of the experiment are generated and
compared, not proved.

Not in this change:

- generating Rust from Rocq, and the equivalence of the two; until then the Rust is generated from the TLA+ as today;
- finding the inductive invariant: from the third specification on, the experiment's search found nothing useful;
- proving Paxos, Multi-Paxos and VSR, and the lemmas of the experiment that are still open;
- retiring the TLAPS proofs, which `scripts/proof-gate.py` keeps until then.

## Capabilities

### New Capabilities

- `rocq_generation`: Rocq text from a TLA+ specification and its inductive invariant.
- `rocq_translation`: the comparison of the translation with the specification.
- `rocq_proof_gate`: planning, skipping, capped parallel runs, the theorem and the recording of Rocq proofs, in this
  repository and in others.

### Modified Capabilities

- `ultrastate_receipts`: adds the Rocq proof record.

## Impact

- `crates/ultrastate_rocq`: new, with the binary `rocq_gen`; it reads TLA+ through `ultrastate_tla`.
- `crates/ultrastate_receipts`: the record and the gate. No new dependency.
- `rocq/`, `rocq-version`, `rocq-axioms.txt`, `conformance/refused/rocq.txt`, `conformance/fixtures/rocq/`.
- `scripts/rocq-gate.sh`, a make target and a CI workflow.
- `rocq/` beside the specifications of the examples.
- `ultrastate_codegen`, the generated Rust, every receipt and every TLAPS record stay as they are.
