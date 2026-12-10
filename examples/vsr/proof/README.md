# Viewstamped Replication: the proof

A Lake package, `Vsr`, on the toolchain `UltrastateGraph` pins, and
depending on `UltrastateGraph` (`crates/ultrastate_graph/lean/`) alone.
It holds:

- the protocol's node written in `Core`, each definition naming the paper
  section it implements (`@[ref "…"]`);
- the cluster of nodes over the library's network model;
- the claims of [`../paper/README.md`](../paper/README.md), proved over
  every reachable cluster, each depending on Lean's standard axioms only;
- the obligations of every function, discharged;
- the bounds the cluster is explored within.

`lake build` checks the proofs. `lake exe emit` writes
[`../code/`](../code).

Status: not yet written; tasks 9.4 of `add-core-generation`.
