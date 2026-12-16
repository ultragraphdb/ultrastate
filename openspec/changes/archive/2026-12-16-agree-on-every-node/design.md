## Context

`docs/PROOF_TRANSFER.md` holds the argument. This file holds the decisions behind the code.

## Goals / Non-Goals

**Goals:** decide agreement of `step` and `Step` on every typed node and event, at sizes no exploration
reaches, without trusting the generator.

**Non-Goals:** a proof of the generator; a proof that a program around the core keeps its rules; safety
proofs of Multi-Paxos, Viewstamped Replication or Raft.

## Decisions

- **D1. Analyse the compiled source, not the generator's own tree.** The generator is what the check
  must not trust. `include_str!` takes each file at the path Cargo compiles it from.
- **D2. Whatever is not recognized reads the whole node.** The analysis follows the forms the generator
  writes. A new form fails the check until someone teaches the analysis about it.
- **D3. One function may write an item without reading the array,** and its text is fixed. A rule that
  describes such functions would have to exclude every way to move an item: a first version admitted one
  that reverses the array.
- **D4. Two fillings, not random ones.** Values that differ in every part decide between keeping and
  writing. Random nodes only make it likely. They stay, as a test of both analyses.
- **D5. Abstracted arms: run the Rust on everything, and save only evaluations of `Step`.** `tla-rs`
  evaluates each called operator on every value, and the arm once for each class of equal results.
  Nothing is assumed about the Rust.
- **D6. The crate is separate from `ultrastate_codegen`,** so that the check crates do not depend on the
  generator, and the analysis shares no code with it.
- **D7. Find the errors of a generator, not deceit.** The check refuses the forms that a slip could introduce
  and that the analysis would misread. Rust written to deceive it is out of scope: no such list is ever
  complete, and `scripts/check-generated.py` already shows that the source is what `gen` writes.
- **D8. Results are compared as Rust values.** α may leave something out, such as the unused places of a
  sequence. `step` must give what `decode` gives for `Step`'s result, under the derived `==`.

## Risks / Trade-offs

- An error in either analysis could hide a disagreement. Both err towards reading more, the random nodes
  test both, and the receipt names them as trusted.
- A specification whose core uses a form the analysis does not know gets a check that fails.
  The failure names it.
- The check does not read the core's `Cargo.toml`. `docs/PROOF_TRANSFER.md` names it as trusted.
